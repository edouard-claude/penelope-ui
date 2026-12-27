import CryptoKit
import Foundation

// Test the Mac verifier offline. No pairing, keychain or RPC calls.
let key = P256.Signing.PrivateKey()
let now = ContinuousClock.now
let plain: [String: Any] = [
  "method": "ui.decide",
  "params": ["id": "a_test", "thread": "ui-test", "action": "once", "confirmed": true],
]
var gate = DecisionGate(legacy: false, pin: key.publicKey.rawRepresentation)
let ask = ["method": DecisionProof.challenge]
func assertDenied(_ result: DecisionGate.Result) {
  guard case .reply(let value) = result, value["error"] != nil else {
    fatalError("Unexpected decision access")
  }
}
func assertDecision(_ result: DecisionGate.Result) {
  guard case .forward(let rpc) = result, NSDictionary(dictionary: rpc).isEqual(to: plain)
  else { fatalError("Expected the original RPC only") }
}
func response(
  signer: P256.Signing.PrivateKey = key, rpc: [String: Any] = plain
) throws -> [String: String] {
  guard case .reply(let value) = gate.receive(ask, granted: true, now: now),
    let text = value["challenge"], let nonce = Data(base64Encoded: text), nonce.count == 32
  else { fatalError("Missing challenge") }
  let bytes = try JSONSerialization.data(withJSONObject: rpc)
  let signature = try signer.signature(for: DecisionProof.message(nonce: nonce, rpc: bytes))
  return [
    "method": DecisionProof.submit, "payload": bytes.base64EncodedString(),
    "signature": signature.rawRepresentation.base64EncodedString(),
  ]
}

assertDenied(gate.receive(plain, granted: true))
assertDenied(gate.receive(ask, granted: false))
let valid = try response()
assertDecision(gate.receive(valid, granted: true, now: now))
assertDenied(gate.receive(valid, granted: true))
let revoked = try response()
assertDenied(gate.receive(revoked, granted: false))
assertDenied(gate.receive(revoked, granted: true))
let expired = try response()
assertDenied(gate.receive(expired, granted: true, now: now + .seconds(20)))
let different = try response(signer: P256.Signing.PrivateKey())
assertDenied(gate.receive(different, granted: true))
let otherMethod = try response(rpc: ["method": "config.set"])
assertDenied(gate.receive(otherMethod, granted: true))
for field in ["thread", "id", "action", "reason"] {
  let original = try response()
  var changed = original
  var params = plain["params"] as! [String: Any]
  params[field] = "changed"
  changed["payload"] = try JSONSerialization.data(withJSONObject: [
    "method": "ui.decide", "params": params,
  ]).base64EncodedString()
  assertDenied(gate.receive(changed, granted: true))
  assertDenied(gate.receive(original, granted: true))
}
let previous = try response()
_ = try response()
assertDenied(gate.receive(previous, granted: true))
var noKey = DecisionGate(legacy: false, pin: nil)
assertDenied(noKey.receive(plain, granted: true))
assertDenied(noKey.receive(ask, granted: true))
var invalid = DecisionGate(legacy: false, pin: Data([1]))
assertDenied(invalid.receive(plain, granted: true))
assertDenied(invalid.receive(ask, granted: true))
var legacy = DecisionGate(legacy: true, pin: nil)
assertDenied(legacy.receive(plain, granted: false))
assertDecision(legacy.receive(plain, granted: true))
print("Decision gate tests passed")
