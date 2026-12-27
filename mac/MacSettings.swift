import Foundation

// Une seule demande à la fois sur le canal dédié de l’iPhone appairé.
final class MacSettings {
  private weak var link: RemoteLink?
  private var buffer = Data()
  private var busy = false
  private var blocked = false
  init(_ link: RemoteLink) { self.link = link }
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
    let request: Data
    guard let packet = try? JSONSerialization.jsonObject(with: raw) as? [String:Any],
          let method = packet["method"] as? String else {return}
    let permitted:Bool
    switch method {
    case "ui.approvals","ui.decide": permitted=decisions
    case "ui.mcp.lookup","ui.mcp.url": permitted=mcp
    case "ui.deposit": permitted=deposits
    default: permitted=allowed || (reads && method == "ui.read")
    }
    if permitted,
      let safe = try? JSONSerialization.data(withJSONObject: packet) {
      request = safe
    } else {
      link?.send(Data("{\"error\":\"denied\"}\n".utf8))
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
    proc.executableURL = Bundle.main.bundleURL.deletingLastPathComponent()
      .deletingLastPathComponent().appending(path: "MacOS/penelope-ui")
    proc.arguments = ["--settings-request"]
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
