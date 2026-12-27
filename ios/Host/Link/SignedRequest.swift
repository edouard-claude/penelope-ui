import CryptoKit
import Foundation

extension Pair {
  /// La passerelle relaie les octets signés, sans réencoder le JSON intérieur.
  func signedRequest(_ action: [String: Any], now: Date = Date()) throws -> Data {
    guard let op = action["op"] as? String, owner == nil, let identity else {
      throw URLError(.userAuthenticationRequired)
    }
    let raw = try JSONSerialization.data(withJSONObject: action, options: [.sortedKeys])
    if op == "poll" { return raw }
    guard op != "signed" else { throw URLError(.badURL) }
    let payload = raw.base64EncodedString()
    let at = Int64(now.timeIntervalSince1970)
    let key = try Curve25519.Signing.PrivateKey(rawRepresentation: identity)
    let bytes = Data("penelope.sync.v1\n\(at)\n\(payload)".utf8)
    let signature = try key.signature(for: bytes)
    return try JSONSerialization.data(withJSONObject: [
      "op": "signed", "at": at, "payload": payload,
      "key": key.publicKey.rawRepresentation.base64EncodedString(),
      "signature": signature.base64EncodedString(),
    ])
  }
}
