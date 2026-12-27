import Foundation
import Network

let bridge = MacBridge()
var client: Stream?
var frames = Packets()
var result = ""
func connect(_ key: Data, valid: Bool) {
  let stream = Stream(NWConnection(host: "127.0.0.1", port: Wire.port, using: Wire.parameters(key)))
  client = stream
  stream.input = { data in
    try! frames.read(data) { type, body in
      precondition(valid)
      result.append(Character(UnicodeScalar(type)))
      print(result)
      switch result {
      case "R":
        client?.send(Data(repeating: 8, count: 640 * 5) + Data(repeating: 0, count: 640 * 25))
      case "RSTW": precondition(body.starts(with: Data("RIFF".utf8)))
      case "RSTWD": client?.send(Data(repeating: 8, count: 640 * 4))
      case "RSTWDS":
        bridge.stop()
        print("Dialogue et interruption OK")
        exit(0)
      default: precondition("RSTWDS".hasPrefix(result))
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
