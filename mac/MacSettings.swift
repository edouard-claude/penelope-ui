import Foundation

// Une seule demande à la fois sur le canal dédié de l’iPhone appairé.
final class MacSettings {
  private weak var link: RemoteLink?
  private var buffer = Data()
  private var busy = false
  private var blocked = false
  private var gate: DecisionGate

  init(_ link: RemoteLink) {
    self.link = link
    let pair = link.decisionPair
    gate = DecisionGate(legacy: pair.macPublic == nil, pin: pair.decisionPin)
  }
  func receive(_ data: Data, allowed: Bool, reads: Bool = false, deposits: Bool = false, decisions: Bool = false, mcp: Bool = false) {
    guard !blocked else { return }
    guard !busy, buffer.count + data.count <= 262145 else {
      blocked = true
      return
    }
    buffer.append(data)
    guard buffer.last == 10 else { return }
    let raw = buffer
    buffer = Data()
    // Ces droits viennent uniquement des commandes locales de Pénélope Voix.
    let grants=["settings":allowed,"reads":reads,"deposits":deposits,"decisions":decisions,"mcp":mcp]
    guard let incoming = try? JSONSerialization.jsonObject(with: raw) as? [String: Any] else {
      link?.send(Data("{\"error\":\"refused\"}\n".utf8))
      return
    }
    let packet: [String: Any]
    switch gate.receive(incoming, granted: decisions) {
    case .reply(let response):
      if let bytes = try? JSONSerialization.data(withJSONObject: response) {
        link?.send(bytes + Data([10]))
      }
      return
    case .forward(let verified):
      packet = verified
    }
    guard let request = try? JSONSerialization.data(withJSONObject:["packet":packet,"grants":grants]) else {
      link?.send(Data("{\"error\":\"refused\"}\n".utf8))
      return
    }
    busy = true
    DispatchQueue.global(qos: .userInitiated).async { [weak self] in
      let response = Self.run(request)
      DispatchQueue.main.async { [weak self] in
        guard let self else { return }
        self.busy = false
        self.link?.send(response + Data([10]))
      }
    }
  }
  private static func run(_ request: Data) -> Data {
    let failure = Data("{\"error\":\"timeout\"}".utf8)
    let proc = Process()
    proc.executableURL = Bundle.main.bundleURL.appending(path: "Contents/MacOS/penelope-companion")
    let input = Pipe(), output = Pipe()
    proc.standardInput = input
    proc.standardOutput = output
    proc.standardError = FileHandle.nullDevice
    do {
      try proc.run()
      try input.fileHandleForWriting.write(contentsOf: request)
      try input.fileHandleForWriting.close()
      let reply = output.fileHandleForReading.readDataToEndOfFile()
      proc.waitUntilExit()
      guard proc.terminationStatus == 0, !reply.isEmpty, reply.count <= 2097152 else {return failure}
      return reply
    } catch {
      if proc.isRunning {proc.terminate()}
      return failure
    }
  }
}
