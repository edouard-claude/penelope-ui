import CryptoKit
import Foundation

@main
enum TrustChecks {
  static func main() async throws {
    let dir = FileManager.default.temporaryDirectory.appending(path: UUID().uuidString)
    defer { try? FileManager.default.removeItem(at: dir) }
    var replies = [503, 503, 204]
    try await Pair.confirmDevice(pause: { _ in }, send: { replies.removeFirst() })
    precondition(replies.isEmpty)
    for code in [409, 503] {
      var attempts = 0
      do {
        try await Pair.confirmDevice(
          pause: { _ in },
          send: {
            attempts += 1
            return code
          })
        fatalError("Association non confirmée")
      } catch {
        precondition(attempts == (code == 409 ? 1 : 4))
      }
    }
    let trust = LocalTrust(folder: dir)
    let host = try Pair.create("voice.example", String(repeating: "0", count: 64))
    let pair = try Pair.scan(host.code)
    precondition(
      pair.macIdentity == nil && pair.macPublic == host.macPublic && pair.macPublic != nil)
    precondition(!host.code.contains(host.macIdentity!.base64EncodedString()))
    let old = Pair(host: host.host, secret: host.secret, owner: host.owner)
    let v1 = "penelope-v1|" + old.host + "|" + old.secret.base64EncodedString()
    precondition((try? Pair.scan(v1)) == nil && old.code.isEmpty && old.token != pair.token)
    let restored = try JSONDecoder().decode(Pair.self, from: JSONEncoder().encode(old))
    precondition(restored.macPublic == nil && restored.token == old.token)
    precondition(restored.access == nil && host.access == nil)
    var configured = host
    configured.access = Pair.Access(reads: true, decisions: true)
    let saved = try JSONEncoder().encode(configured)
    let reopened = try JSONDecoder().decode(Pair.self, from: saved)
    precondition(reopened.access == Pair.Access(reads: true, decisions: true))
    precondition(reopened.code == host.code && pair.access == nil)
    let challenge = Envelope(challenge: UUID(), phase: .pair)
    let unsigned = Envelope(challenge: challenge.challenge)
    precondition((try? host.seal(unsigned)) == nil)
    let legacyFrame = try old.seal(unsigned)
    precondition((try? pair.open(legacyFrame)) == nil)
    let good = try pair.open(host.seal(challenge))
    precondition(good.phase == .pair)
    var impostor = host
    impostor.macIdentity = Curve25519.Signing.PrivateKey().rawRepresentation
    let wrong = try impostor.seal(challenge)
    precondition((try? pair.open(wrong)) == nil)
    let invitation = Envelope(
      challenge: challenge.challenge, call: UUID(), phase: .request,
      decisionPin: Data(repeating: 1, count: 64))
    var claim = try host.open(pair.seal(invitation))
    claim.decisionPin = nil
    precondition((try? claim.verified(nil)) == nil)
    var replay = good
    replay.phase = .challenge
    precondition((try? replay.verified(pair.macPublic)) == nil)
    let key = try Curve25519.Signing.PrivateKey(rawRepresentation: pair.identity!).publicKey
    try trust.publish(key.rawRepresentation)
    let encoded = try Data(contentsOf: trust.pin)
    precondition(Data(base64Encoded: encoded) == key.rawRepresentation)
    let attrs = try FileManager.default.attributesOfItem(atPath: trust.pin.path)
    precondition((attrs[.posixPermissions] as? NSNumber)?.intValue == 0o600)
    try trust.revoke(domain: "voice.example")
    precondition(trust.pending && !FileManager.default.fileExists(atPath: trust.pin.path))
    let restarted = LocalTrust(folder: dir)
    do {
      try restarted.publish(key.rawRepresentation)
      fatalError("Réassociation prématurée")
    } catch {}
    do {
      try await restarted.complete(domain: "wrong.example") { fatalError("Mauvais domaine") }
      fatalError("Mauvais domaine accepté")
    } catch {}
    do {
      try await restarted.complete(domain: "voice.example") {
        throw URLError(.notConnectedToInternet)
      }
      fatalError("Révocation non confirmée")
    } catch {}
    precondition(restarted.pending)
    try await restarted.complete(domain: "voice.example") {}
    precondition(!restarted.pending)
    try restarted.publish(key.rawRepresentation)
    let action = ["op": "ask", "id": "ui-test", "session": "ui-main", "text": "café\n你好"]
    let wire = try pair.signedRequest(action, now: Date(timeIntervalSince1970: 1234))
    let package = try JSONSerialization.jsonObject(with: wire) as! [String: Any]
    precondition(package["op"] as? String == "signed" && package["at"] as? Int == 1234)
    let payload = package["payload"] as! String
    let message = Data("penelope.sync.v1\n1234\n\(payload)".utf8)
    let signature = Data(base64Encoded: package["signature"] as! String)!
    precondition(package["key"] as? String == key.rawRepresentation.base64EncodedString())
    precondition(key.isValidSignature(signature, for: message))
    precondition(!key.isValidSignature(signature, for: message + Data([10])))
    let decoded =
      try JSONSerialization.jsonObject(with: Data(base64Encoded: payload)!) as? [String: String]
    precondition(decoded == action)
    let poll = try pair.signedRequest(["op": "poll", "since": 45])
    let request = try JSONSerialization.jsonObject(with: poll) as! [String: Any]
    precondition(request["op"] as? String == "poll" && request["since"] as? Int == 45)
    do {
      _ = try pair.signedRequest(package)
      fatalError("Double signature")
    } catch {}
    print("Révocation, reprise, isolation et signature de la synchronisation validées.")
  }
}
