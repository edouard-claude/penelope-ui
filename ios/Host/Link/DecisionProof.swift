import CryptoKit
import Foundation
import LocalAuthentication
import Security

// The blob is an enclave-wrapped key, kept only in the iPhone keychain with this pairing.
enum DecisionProof {
  static let challenge = decisionChallenge()
  static let submit = decisionSubmit()

  static func preparePin() throws -> (pin: Data, blob: Data) {
    #if os(iOS) && !targetEnvironment(simulator)
      guard SecureEnclave.isAvailable,
        LAContext().canEvaluatePolicy(.deviceOwnerAuthenticationWithBiometrics, error: nil),
        let acl = SecAccessControlCreateWithFlags(
          nil, kSecAttrAccessibleWhenUnlockedThisDeviceOnly,
          [.privateKeyUsage, .biometryCurrentSet], nil)
      else { throw URLError(.userAuthenticationRequired) }
      let key = try SecureEnclave.P256.Signing.PrivateKey(accessControl: acl)
      return (key.publicKey.rawRepresentation, key.dataRepresentation)
    #else
      throw URLError(.unsupportedURL)
    #endif
  }

  // Fixed-size nonce followed by the exact RPC bytes, including thread, id, action and reason.
  static func message(nonce: Data, rpc: Data) -> Data {
    Data("penelope.decision.v1\0".utf8) + nonce + rpc
  }

  static func sign(rpc: Data, challenge: String, blob: Data, context: LAContext) throws -> Data {
    guard let nonce = Data(base64Encoded: challenge), nonce.count == 32 else {
      throw URLError(.badServerResponse)
    }
    let key = try SecureEnclave.P256.Signing.PrivateKey(
      dataRepresentation: blob, authenticationContext: context)
    let signature = try key.signature(for: message(nonce: nonce, rpc: rpc))
    return try JSONSerialization.data(withJSONObject: [
      "method": submit, "payload": rpc.base64EncodedString(),
      "signature": signature.rawRepresentation.base64EncodedString(),
    ]) + Data([10])
  }
}

// Owned by one authenticated settings channel. No state survives a disconnection.
struct DecisionGate {
  enum Result {
    case forward([String: Any])
    case reply([String: String])
  }

  private let legacy: Bool
  private let key: P256.Signing.PublicKey?
  private var outstanding: (nonce: Data, deadline: ContinuousClock.Instant)?

  init(legacy: Bool, pin: Data?) {
    self.legacy = legacy && pin == nil
    key = pin.flatMap { try? P256.Signing.PublicKey(rawRepresentation: $0) }
  }

  mutating func receive(
    _ packet: [String: Any], granted: Bool, now: ContinuousClock.Instant = .now
  ) -> Result {
    let previous = outstanding
    outstanding = nil
    let refused = Result.reply(["error": "refused"])
    let step = decisionStep(
      name: packet["method"] as? String ?? "", granted: granted, legacy: legacy,
      hasKey: key != nil, fresh: previous.map { now < $0.deadline } ?? false)
    switch step {
    case .denied: return .reply(["error": "denied"])
    case .refused: return refused
    case .forward: return .forward(packet)
    case .issue(let seconds):
      let nonce = SymmetricKey(size: .bits256).withUnsafeBytes { Data($0) }
      outstanding = (nonce, now + .seconds(Int(seconds)))
      return .reply(["challenge": nonce.base64EncodedString()])
    case .verify:
      guard let key, let previous,
        let payload = packet["payload"] as? String, let rpc = Data(base64Encoded: payload),
        let encoded = packet["signature"] as? String, let data = Data(base64Encoded: encoded),
        let signature = try? P256.Signing.ECDSASignature(rawRepresentation: data),
        key.isValidSignature(
          signature, for: DecisionProof.message(nonce: previous.nonce, rpc: rpc)),
        let signed = try? JSONSerialization.jsonObject(with: rpc) as? [String: Any],
        isDecision(name: signed["method"] as? String ?? "")
      else { return refused }
      return .forward(signed)
    }
  }
}
