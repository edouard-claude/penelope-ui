import CryptoKit
import Foundation

@main
enum TrustChecks {
  static func main() async throws {
    let dir = FileManager.default.temporaryDirectory.appending(path: UUID().uuidString)
    defer { try? FileManager.default.removeItem(at: dir) }
    let trust = LocalTrust(folder: dir)
    let pair = try Pair.scan(Pair.create("voice.example", String(repeating: "0", count: 64)).code)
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
