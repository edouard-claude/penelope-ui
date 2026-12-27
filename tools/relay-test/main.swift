import CoreImage
import Foundation

setbuf(stdout, nil)
let mac = try Pair.create(
  ProcessInfo.processInfo.environment["PUBLIC_IPV4"]!,
  ProcessInfo.processInfo.environment["PENELOPE_ADMIN"]!)
let picture = qrImage(mac.code)!
let detector = CIDetector(
  ofType: CIDetectorTypeQRCode, context: nil, options: [CIDetectorAccuracy: CIDetectorAccuracyHigh])!
let image = CIImage(data: picture.tiffRepresentation!)!
let decoded = detector.features(in: image).compactMap { ($0 as? CIQRCodeFeature)?.messageString }
  .first
precondition(decoded == mac.code)
let phone = try Pair.scan(decoded!)
print("QR macOS décodé")

let relay = CommandLine.arguments.contains("--relay")
var started = false
var n = 0
var pinned: Data?
var engine: MacBridge?
var packets = Packets()
var sequence = ""
let other = try Pair.scan(mac.code)
var proof = Envelope(challenge: UUID(), call: UUID(), sdp: "test")
try proof.sign(phone.identity!)
let pin = try proof.verified(nil)
try proof.sign(other.identity!)
precondition((try? proof.verified(pin)) == nil)
precondition(!mac.code.contains(mac.owner!))
let legacy = ProcessInfo.processInfo.environment["LEGACY_PAIR"] == "1"
let h = RemoteLink(legacy ? Pair(host: mac.host, secret: mac.secret, owner: mac.owner, phone: pin) : mac)
let p = RemoteLink(legacy ? Pair(host: phone.host, secret: phone.secret, identity: phone.identity) : phone)
if legacy { pinned = pin }
var comparisons = 0
var comparison = ""
h.verification = { comparison = $0 }
p.verification = { code in
  guard !code.isEmpty else { return }
  precondition(!legacy && code.count == 6 && comparison == code && pinned == nil)
  comparisons += 1
  h.confirmPairing("erroné")
  precondition(pinned == nil)
  h.confirmPairing(code)
}
h.status = { msg in
  print(msg)
  if !started {
    started = true
    p.testStart(relay: relay)
  }
}
p.status = { print($0) }
h.trusted = { pinned = $0.phone }
p.trusted = { _ in }
h.error = {
  print($0)
  exit(1)
}
p.error = h.error
h.up = {
  let cli = MacBridge()
  engine = cli
  cli.response = { h.send($0) }
  cli.failure = h.error
  cli.run()
}
h.down = {
  engine?.stop()
  engine = nil
}
h.input = { engine?.write($0) }
p.input = { data in
  try! packets.read(data) { kind, body in
    sequence.append(Character(UnicodeScalar(kind)))
    precondition("RSTWDS".hasPrefix(sequence))
    switch sequence {
    case "R": p.send(Data(repeating: 8, count: 640 * 5) + Data(repeating: 0, count: 640 * 25))
    case "RSTW": precondition(body.starts(with: Data("RIFF".utf8)))
    case "RSTWD": p.send(Data(repeating: 8, count: 640 * 4))
    case "RSTWDS":
      precondition(pinned == pin && comparisons == (legacy ? 0 : 1))
      print("Dialogue, WAV et interruption OK")
      n += 1
      sequence = ""
      if n == 1 {
        p.sendMalformedTestFrame()
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.6) {
          precondition(h.droppedSignals == 1 && h.heartbeatStarts == 1)
          p.simulateHandover()
        }
      } else {
        precondition(h.heartbeatStarts == 1)
        engine?.stop()
        print("OK aller-retour, reconnexion, TURN forcé = \(relay)")
        exit(0)
      }
    default: break
    }
  }
}
h.testStart(relay: relay)
DispatchQueue.main.asyncAfter(deadline: .now() + 80) {
  print("Délai dépassé")
  exit(2)
}
dispatchMain()
