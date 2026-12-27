import Foundation
import WebRTC

// Un seul canal ordonné transporte le protocole du CLI dans DTLS.
// Les SDP complets incluent les candidats ICE et les empreintes des certificats.
final class Peer: NSObject, RTCPeerConnectionDelegate, RTCDataChannelDelegate {
  static let factory: RTCPeerConnectionFactory = {
    RTCInitializeSSL()
    #if RELAY_TEST
      if ProcessInfo.processInfo.environment["DEBUG_ICE"] != nil { RTCSetMinDebugLogLevel(.info) }
    #endif
    let factory = RTCPeerConnectionFactory()
    #if RELAY_TEST
      let opts = RTCPeerConnectionFactoryOptions()
      opts.ignoreLoopbackNetworkAdapter = false
      factory.setOptions(opts)
    #endif
    return factory
  }()
  private var pc: RTCPeerConnection?
  private var channel: RTCDataChannel?
  var settings = false
  private var sent = false
  private var opened = false
  var local: (String) -> Void = { _ in }
  var ready: () -> Void = {}
  var bytes: (Data) -> Void = { _ in }
  var failed: () -> Void = {}
  private let constraints = RTCMediaConstraints(mandatoryConstraints: nil, optionalConstraints: nil)
  func start(host: String, user: String, password: String, offer: String?, forceRelay: Bool = false)
  {
    let config = RTCConfiguration()
    config.iceServers = [
      RTCIceServer(urlStrings: ["stun:\(host):3478"]),
      RTCIceServer(
        urlStrings: ["turn:\(host):3478?transport=udp"], username: user, credential: password),
    ]
    if forceRelay { config.iceTransportPolicy = .relay }
    guard
      let pc = Self.factory.peerConnection(with: config, constraints: constraints, delegate: self)
    else {
      failed()
      return
    }
    self.pc = pc
    if let offer {
      remote(offer, type: .offer)
    } else {
      let spec = RTCDataChannelConfiguration()
      spec.isOrdered = true
      guard let c = pc.dataChannel(forLabel: settings ? "settings-v1" : "voice-v1", configuration: spec) else {
        failed()
        return
      }
      register(c)
      pc.offer(for: constraints, completionHandler: descriptionReady)
    }
    DispatchQueue.main.asyncAfter(deadline: .now() + 18) { [weak self] in
      if let self, self.pc != nil, !self.opened { self.failed() }
    }
  }
  func remote(_ sdp: String, type: RTCSdpType = .answer) {
    pc?.setRemoteDescription(RTCSessionDescription(type: type, sdp: sdp)) { [weak self] error in
      DispatchQueue.main.async {
        guard let self, let pc = self.pc else { return }
        if error != nil {
          self.failed()
          return
        }
        if type == .offer {
          pc.answer(for: self.constraints, completionHandler: self.descriptionReady)
        }
      }
    }
  }
  private func descriptionReady(_ desc: RTCSessionDescription?, _ error: Error?) {
    DispatchQueue.main.async { [weak self] in
      guard let self, let pc = self.pc else { return }
      guard let desc, error == nil else {
        self.failed()
        return
      }
      pc.setLocalDescription(desc) { [weak self] error in
        DispatchQueue.main.async {
          guard let self, self.pc != nil else { return }
          if error != nil {
            self.failed()
            return
          }
          if self.pc?.iceGatheringState == .complete { self.publish() }
          DispatchQueue.main.asyncAfter(deadline: .now() + 3) { [weak self] in self?.publish() }
        }
      }
    }
  }
  private func publish() {
    guard !sent, let sdp = pc?.localDescription?.sdp else { return }
    #if RELAY_TEST
      print(
        "ICE", sdp.components(separatedBy: "a=candidate:").count - 1, "relay",
        sdp.contains("typ relay"))
    #endif
    sent = true
    local(sdp)
  }
  func send(_ data: Data) {
    guard let c = channel, c.readyState == .open else { return }
    for i in stride(from: 0, to: data.count, by: 12288) {
      let part = data.subdata(in: i..<min(i + 12288, data.count))
      if c.bufferedAmount > 8 * 1024 * 1024
        || !c.sendData(RTCDataBuffer(data: part, isBinary: true))
      {
        failed()
        return
      }
    }
  }
  func close() {
    channel?.delegate = nil
    pc?.delegate = nil
    channel?.close()
    channel = nil
    pc?.close()
    pc = nil
  }
  private func register(_ c: RTCDataChannel) {
    guard pc != nil, channel == nil, ["voice-v1","settings-v1"].contains(c.label) else {
      c.close()
      return
    }
    #if RELAY_TEST
      print("channel", c.label, c.readyState.rawValue)
    #endif
    settings = c.label == "settings-v1"
    channel = c
    c.delegate = self
    dataChannelDidChangeState(c)
  }
  func dataChannelDidChangeState(_ c: RTCDataChannel) {
    DispatchQueue.main.async { [weak self] in
      guard let self, self.channel === c else { return }
      if c.readyState == .open && !self.opened {
        self.opened = true
        self.ready()
      } else if c.readyState == .closed {
        self.failed()
      }
    }
  }
  func dataChannel(_ c: RTCDataChannel, didReceiveMessageWith buffer: RTCDataBuffer) {
    DispatchQueue.main.async { [weak self] in
      guard let self, self.channel === c, buffer.isBinary else { return }
      self.bytes(buffer.data)
    }
  }
  func peerConnection(_ pc: RTCPeerConnection, didOpen c: RTCDataChannel) {
    DispatchQueue.main.async { [weak self] in self?.register(c) }
  }
  func peerConnection(_ pc: RTCPeerConnection, didChange state: RTCIceGatheringState) {
    if state == .complete { DispatchQueue.main.async { [weak self] in self?.publish() } }
  }
  func peerConnection(_ pc: RTCPeerConnection, didChange state: RTCIceConnectionState) {
    #if RELAY_TEST
      print("ICE state", state.rawValue)
    #endif
    if state == .failed || state == .disconnected {
      DispatchQueue.main.asyncAfter(deadline: .now() + 2) { [weak self] in
        guard let self, self.pc === pc else { return }
        if pc.iceConnectionState == .failed || pc.iceConnectionState == .disconnected {
          self.failed()
        }
      }
    }
  }
  func peerConnection(_ pc: RTCPeerConnection, didChange state: RTCSignalingState) {}
  func peerConnection(_ pc: RTCPeerConnection, didAdd stream: RTCMediaStream) {}
  func peerConnection(_ pc: RTCPeerConnection, didRemove stream: RTCMediaStream) {}
  func peerConnectionShouldNegotiate(_ pc: RTCPeerConnection) {}
  func peerConnection(_ pc: RTCPeerConnection, didGenerate candidate: RTCIceCandidate) {}
  func peerConnection(_ pc: RTCPeerConnection, didRemove candidates: [RTCIceCandidate]) {}
}
