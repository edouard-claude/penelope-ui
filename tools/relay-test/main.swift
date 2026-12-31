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
var position = 0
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
// Chaque reconnexion lance un nouveau moteur et recommence le protocole vocal.
// Comme Duplex.stop, abandonner les fragments et la génération de l’ancien flux.
p.down = { packets = Packets() }
p.input = { data in
  guard let events = packets.feed(chunk: data) else { fatalError("Trame invalide") }
  for event in events {
    switch event {
    case .select: p.send(Wire.packet(85, Data("ui-main".utf8))); continue
    case .session(let id): precondition(id == "s_test"); continue
    case .transcript(let text): precondition(text == "test"); continue
    case .answer(let text): precondition(text == "ok"); continue
    case .generation, .rate, .generating, .token: continue
    default: break
    }
    position += 1
    switch (position, event) {
    case (1, .ready): p.send(Wire.packet(80, Data(repeating: 8, count: 640 * 5)) + Wire.packet(80, Data(repeating: 0, count: 640 * 25)))
    case (2, .speech), (3, .thinking): break
    case (4, .play(let wav)): precondition(wav.starts(with: Data("RIFF".utf8)))
    case (5, .done): p.send(Wire.packet(80, Data(repeating: 8, count: 640 * 4)))
    case (6, .speech):
      precondition(pinned == pin && comparisons == (legacy ? 0 : 1))
      print("Dialogue, WAV et interruption OK")
      n += 1
      position = 0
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
    default: fatalError("Séquence vocale inattendue")
    }
  }
}
h.testStart(relay: relay)
DispatchQueue.main.asyncAfter(deadline: .now() + 80) {
  print("Délai dépassé")
  exit(2)
}
dispatchMain()
