import Foundation
import Network
import Security

enum Wire {
  static let port: NWEndpoint.Port = 48725
  static func parameters(_ key: Data) -> NWParameters {
    let tls = NWProtocolTLS.Options()
    let options = tls.securityProtocolOptions
    sec_protocol_options_set_min_tls_protocol_version(options, .TLSv12)
    sec_protocol_options_set_max_tls_protocol_version(options, .TLSv12)
    sec_protocol_options_append_tls_ciphersuite(options, tls_ciphersuite_t(rawValue: 0x00A8)!)
    let identity = Data("penelope-voice-1".utf8)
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

struct Packets {
  private var pending = Data()
  mutating func read(_ data: Data, emit: (UInt8, Data) throws -> Void) throws {
    pending.append(data)
    while pending.count >= 4 {
      let size = pending.prefix(4).reduce(0) { ($0 << 8) | Int($1) }
      guard (1...16_777_217).contains(size) else { throw URLError(.cannotParseResponse) }
      guard pending.count >= size + 4 else { return }
      let body = pending.dropFirst(4).prefix(size)
      pending.removeFirst(4 + size)
      try emit(body.first!, Data(body.dropFirst()))
    }
  }
}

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
