import Foundation
import Network

let bridge = MacBridge()
var client: Stream?
let frames = Packets()
var position = 0
let fragments = Packets()
precondition(fragments.feed(chunk: Data([0, 0]))?.isEmpty == true)
guard let batch = fragments.feed(chunk: Data([0, 2, 87, 1, 0, 0, 0, 2, 87, 2])),
      batch.count == 1, case .play(let wav) = batch[0], wav == Data([1])
else { fatalError("Trame fragmentée invalide") }
precondition(fragments.finished() == Data([2]))
precondition(fragments.finished() == nil)
precondition(Packets().feed(chunk: Data([0, 0, 0, 0])) == nil)
precondition(Packets().feed(chunk: Data([0, 0, 0, 1, 0])) == nil)
func connect(_ key: Data, valid: Bool) {
  let stream = Stream(NWConnection(host: "127.0.0.1", port: Wire.port, using: Wire.parameters(key)))
  client = stream
  stream.input = { data in
    guard let events = frames.feed(chunk: data) else { fatalError("Trame invalide") }
    for event in events {
      precondition(valid)
      switch event {
      case .select: client?.send(Wire.packet(85, Data("ui-main".utf8))); continue
      case .session(let id): precondition(id == "s_test"); continue
      case .transcript(let text): precondition(text == "test"); continue
      case .answer(let text): precondition(text == "ok"); continue
      case .generation, .rate, .generating, .token: continue
      default: break
      }
      position += 1
      switch (position, event) {
      case (1, .ready):
        client?.send(Wire.packet(80, Data(repeating: 8, count: 640 * 5)) + Wire.packet(80, Data(repeating: 0, count: 640 * 25)))
      case (2, .speech), (3, .thinking): break
      case (4, .play(let wav)): precondition(wav.starts(with: Data("RIFF".utf8)))
      case (5, .done): client?.send(Wire.packet(80, Data(repeating: 8, count: 640 * 4)))
      case (6, .speech):
        bridge.stop()
        print("Dialogue et interruption OK")
        exit(0)
      default: fatalError("Séquence vocale inattendue")
      }
    }
  }
  stream.start { precondition(valid) }
}
bridge.failure = {
  print($0)
  exit(1)
}
bridge.update = { _, code in
  if code.isEmpty { return }
  let key = Data(base64Encoded: String(code.split(separator: "|")[1]))!
  connect(Data(repeating: 0, count: 32), valid: false)
  client?.closed = {
    print("Clé incorrecte refusée")
    connect(key, valid: true)
  }
}
bridge.listen(interface: .loopback)
DispatchQueue.main.asyncAfter(deadline: .now() + 20) {
  print("Délai dépassé")
  exit(2)
}
dispatchMain()
