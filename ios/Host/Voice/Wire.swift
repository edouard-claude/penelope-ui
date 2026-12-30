import Foundation
import Network
import Security

enum Wire {
  static func packet(_ kind: UInt8, _ body: Data = Data()) -> Data {
    var length = UInt32(body.count + 1).bigEndian
    var frame = withUnsafeBytes(of: &length) { Data($0) }
    frame.append(kind)
    frame.append(body)
    return frame
  }
  static let port: NWEndpoint.Port = 48727
  static func parameters(_ key: Data) -> NWParameters {
    let tls = NWProtocolTLS.Options()
    let options = tls.securityProtocolOptions
    sec_protocol_options_set_min_tls_protocol_version(options, .TLSv12)
    sec_protocol_options_set_max_tls_protocol_version(options, .TLSv12)
    sec_protocol_options_append_tls_ciphersuite(options, tls_ciphersuite_t(rawValue: 0x00A8)!)
    let identity = Data("penelope-voice-local-v2".utf8)
    key.withUnsafeBytes { raw in
      identity.withUnsafeBytes { label in
        sec_protocol_options_add_pre_shared_key(
          options, DispatchData(bytes: raw) as __DispatchData,
          DispatchData(bytes: label) as __DispatchData)
      }
    }
    let tcp = NWProtocolTCP.Options()
    tcp.noDelay = true
    tcp.enableKeepalive = true
    tcp.keepaliveIdle = 8
    tcp.keepaliveCount = 3
    tcp.keepaliveInterval = 3
    let params = NWParameters(tls: tls, tcp: tcp)
    params.prohibitedInterfaceTypes = [.cellular]
    return params
  }
}

// Chaque changement de route crée un nouveau décodeur et abandonne la file précédente.
typealias Packets = VoicePackets

final class Stream {
  let link: NWConnection
  var closed: () -> Void = {}
  var input: (Data) -> Void = { _ in }
  private var backlog = 0
  init(_ connection: NWConnection) { link = connection }
  func start(ready: @escaping () -> Void) {
    link.stateUpdateHandler = { [weak self] state in
      guard let self else { return }
      switch state {
      case .ready:
        guard
          let meta = self.link.metadata(definition: NWProtocolTLS.definition)
            as? NWProtocolTLS.Metadata,
          sec_protocol_metadata_get_negotiated_tls_ciphersuite(meta.securityProtocolMetadata)
            .rawValue == 0x00A8
        else {
          self.close()
          return
        }
        ready()
        self.read()
      case .failed, .cancelled: self.close()
      default: break
      }
    }
    link.start(queue: .main)
    DispatchQueue.main.asyncAfter(deadline: .now() + 12) { [weak self] in
      guard let self, self.link.state != .ready else { return }
      self.close()
    }
  }
  private func read() {
    link.receive(minimumIncompleteLength: 1, maximumLength: 65536) {
      [weak self] data, _, end, error in
      guard let self else { return }
      if let data { self.input(data) }
      if end || error != nil { self.close() } else if self.link.state == .ready { self.read() }
    }
  }
  func send(_ data: Data, limit: Int = 16_777_221) {
    backlog += data.count
    guard backlog <= limit else {
      close()
      return
    }
    link.send(
      content: data,
      completion: .contentProcessed { [weak self] error in
        guard let self else { return }
        self.backlog -= data.count
        if error != nil { self.close() }
      })
  }
  func close() {
    let done = closed
    closed = {}
    link.stateUpdateHandler = nil
    link.cancel()
    done()
  }
  deinit { link.cancel() }
}
