import CryptoKit
import Foundation
import Security

struct Pair: Codable {
  #if os(macOS)
    // Local to the paired Keychain item. Never part of the invitation or the wire protocol.
    struct Access: Codable, Equatable {
      var reads = false
      var decisions = false
      var deposits = false
      var mcp = false
      var voice = false
    }
    var access: Access?
  #endif
  let host: String
  let secret: Data
  var owner: String?
  var identity: Data?
  var phone: Data?
  var macPublic: Data?
  var macIdentity: Data?
  var decisionPin: Data?
  var decisionBlob: Data?
  static let account =
    [
      kSecClass as String: kSecClassGenericPassword,
      kSecAttrService as String: "app.penelope.remote.v1", kSecAttrAccount as String: "pair",
    ] as [String: Any]
  static func read() -> Pair? {
    #if DEBUG && targetEnvironment(simulator)
      if ProcessInfo.processInfo.arguments.contains("-LinkTest") {
        let path = URL.documentsDirectory.appending(path:"test-pair.json")
        guard let data = try? Data(contentsOf:path) else {return nil}
        return try? JSONDecoder().decode(Pair.self,from:data)
      }
    #endif
    var query = account
    query[kSecReturnData as String] = true
    var value: CFTypeRef?
    guard SecItemCopyMatching(query as CFDictionary, &value) == errSecSuccess,
      let data = value as? Data
    else { return nil }
    return try? JSONDecoder().decode(Pair.self, from: data)
  }
  func save() throws {
    let attributes =
      [
        kSecValueData as String: try JSONEncoder().encode(self),
        kSecAttrAccessible as String: kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly,
      ] as [String: Any]
    var result = SecItemUpdate(Self.account as CFDictionary, attributes as CFDictionary)
    if result == errSecItemNotFound {
      result = SecItemAdd(Self.account.merging(attributes) { _, b in b } as CFDictionary, nil)
    }
    guard result == errSecSuccess else { throw URLError(.cannotWriteToFile) }
  }
  static func forget() -> Bool {
    let result = SecItemDelete(account as CFDictionary)
    return result == errSecSuccess || result == errSecItemNotFound
  }
  static func valid(_ host: String) -> Bool {
    host.count <= 253 && host.contains(".")
      && host.split(separator: ".", omittingEmptySubsequences: false).allSatisfy {
        !$0.isEmpty && $0.count <= 63 && !$0.hasPrefix("-") && !$0.hasSuffix("-")
          && $0.allSatisfy { $0.isASCII && ($0.isLetter || $0.isNumber || $0 == "-") }
      }
  }
  static func create(_ host: String, _ token: String) throws -> Pair {
    guard valid(host), token.count == 64, token.allSatisfy({ $0.isHexDigit }) else {
      throw URLError(.badURL)
    }
    let mac = Curve25519.Signing.PrivateKey()
    return Pair(
      host: host, secret: SymmetricKey(size: .bits256).withUnsafeBytes { Data($0) }, owner: token,
      macPublic: mac.publicKey.rawRepresentation, macIdentity: mac.rawRepresentation)
  }
  var code: String {
    guard let macPublic, macIdentity != nil, phone == nil else { return "" }
    return ["penelope-v2", host, secret.base64EncodedString(), macPublic.base64EncodedString()].joined(separator: "|")
  }
  static func scan(_ code: String) throws -> Pair {
    let parts = code.split(separator: "|", omittingEmptySubsequences: false)
    guard parts.count == 4, parts[0] == "penelope-v2", valid(String(parts[1])),
      let key = Data(base64Encoded: String(parts[2])), key.count == 32,
      let mac = Data(base64Encoded: String(parts[3])), mac.count == 32
    else { throw URLError(.badURL) }
    var pair = Pair(
      host: String(parts[1]), secret: key,
      identity: Curve25519.Signing.PrivateKey().rawRepresentation, macPublic: mac)
    #if os(iOS)
      if let key = try? DecisionProof.preparePin() {
        pair.decisionPin = key.pin
        pair.decisionBlob = key.blob
      }
    #endif
    return pair
  }
  private func key(_ purpose: String) -> SymmetricKey {
    HKDF<SHA256>.deriveKey(
      inputKeyMaterial: SymmetricKey(data: secret), info: Data(((macPublic == nil ? "penelope-v1/" : "penelope-v2/") + purpose).utf8),
      outputByteCount: 32)
  }
  var token: String {
    key("broker").withUnsafeBytes { $0.map { String(format: "%02x", $0) }.joined() }
  }
  func seal(_ msg: Envelope) throws -> String {
    var msg = msg
    if macPublic != nil {
      guard let signer = owner == nil ? identity : macIdentity, msg.phase != nil else {
        throw URLError(.userAuthenticationRequired)
      }
      if msg.proof == nil {
        try msg.sign(signer)
      } else {
        let key = try Curve25519.Signing.PrivateKey(rawRepresentation: signer)
        _ = try msg.verified(key.publicKey.rawRepresentation)
      }
    }
    let encoded = try JSONEncoder().encode(msg)
    let box = try AES.GCM.seal(encoded, using: key(owner == nil ? "phone" : "mac"))
    guard let data = box.combined else { throw URLError(.cannotDecodeContentData) }
    return "v1." + data.base64EncodedString()
  }
  func open(_ input: String) throws -> Envelope {
    guard input.hasPrefix("v1."), let data = Data(base64Encoded: String(input.dropFirst(3))) else {
      throw URLError(.badServerResponse)
    }
    let encoded = try AES.GCM.open(
      AES.GCM.SealedBox(combined: data), using: key(owner == nil ? "mac" : "phone"))
    let msg = try JSONDecoder().decode(Envelope.self, from: encoded)
    if let macPublic {
      guard msg.phase != nil else { throw URLError(.userAuthenticationRequired) }
      _ = try msg.verified(owner == nil ? macPublic : phone)
    } else if msg.phase != nil || (owner != nil && phone == nil) {
      // Seules les associations v1 déjà épinglées sont autorisées.
      throw URLError(.userAuthenticationRequired)
    }
    return msg
  }
}
struct Envelope: Codable {
  let challenge: UUID
  var call: UUID?
  var sdp: String?
  var signer: Data?
  var proof: Data?
  enum Phase: String, Codable { case pair, request, compare, accepted, challenge, offer, answer }
  var phase: Phase?
  var decisionPin: Data?
  var receipt: Data?
  private var payload: Data {
    if let phase {
      let fields = ["penelope.webrtc.v2", phase.rawValue, challenge.uuidString,
        call?.uuidString ?? "", decisionPin?.base64EncodedString() ?? "", receipt?.base64EncodedString() ?? "", sdp ?? ""]
      return Data(fields.joined(separator: "\n").utf8)
    }
    return Data((challenge.uuidString + (call?.uuidString ?? "") + (sdp ?? "")).utf8)
  }
  func comparisonCode() throws -> String {
    guard phase == .compare, let proof, receipt != nil else { throw URLError(.userAuthenticationRequired) }
    let hash = SHA256.hash(data: proof)
    let value = hash.prefix(4).reduce(UInt32(0)) { ($0 << 8) | UInt32($1) }
    return String(format: "%06u", value % 1_000_000)
  }
  mutating func sign(_ identity: Data) throws {
    let sk = try Curve25519.Signing.PrivateKey(rawRepresentation: identity)
    signer = sk.publicKey.rawRepresentation
    proof = try sk.signature(for: payload)
  }
  func verified(_ pin: Data?) throws -> Data {
    guard let signer, let proof, pin == nil || pin == signer,
      try Curve25519.Signing.PublicKey(rawRepresentation: signer).isValidSignature(
        proof, for: payload)
    else { throw URLError(.userAuthenticationRequired) }
    return signer
  }
}

extension Pair {
  // Seul le relais explicitement configuré peut recevoir le jeton de synchronisation.
  static let domain: String = {
    guard let file = Bundle.main.url(forResource: "RelayHost", withExtension: "txt"),
          let value = try? String(contentsOf: file, encoding: .utf8)
    else { return "" }
    let name = value.trimmingCharacters(in: .whitespacesAndNewlines)
    return valid(name) ? name : ""
  }()
  static let transport = URLSession(configuration: .ephemeral, delegate: DirectOnly(), delegateQueue: nil)
  var syncToken: String? {
    guard !Self.domain.isEmpty, host == Self.domain else { return nil }
    var pin = phone
    if let identity { pin = try? Curve25519.Signing.PrivateKey(rawRepresentation: identity).publicKey.rawRepresentation }
    guard let pin else { return nil }
    return key("sync/" + pin.base64EncodedString()).withUnsafeBytes {
      $0.map { String(format: "%02x", $0) }.joined()
    }
  }
  #if os(macOS)
  func registerSync() async throws {
    guard !Self.domain.isEmpty, host == Self.domain, owner != nil else { return }
    guard let token = syncToken else { throw URLError(.userAuthenticationRequired) }
    try await Self.updateDevice(token)
  }
  static func updateDevice(_ token: String) async throws {
    guard !domain.isEmpty else { throw URLError(.badURL) }
    let file = URL.applicationSupportDirectory.appending(path:"PenelopeSync/relay/mobile")
    let auth = try String(contentsOf:file,encoding:.utf8).trimmingCharacters(in:.whitespacesAndNewlines)
    var req=URLRequest(url:URL(string:"https://" + Self.domain + ":8443/v1/device")!)
    req.httpMethod="POST"
    req.httpBody=Data(token.utf8)
    req.timeoutInterval=12
    req.setValue("Bearer " + auth, forHTTPHeaderField:"Authorization")
    try await confirmDevice {
      let (_, response) = try await Self.transport.data(for: req)
      return (response as? HTTPURLResponse)?.statusCode ?? 0
    }
  }

  // Réessayer exactement le même corps. Un 409 exige une décision du propriétaire.
  static func confirmDevice(
    pause: (UInt64) async throws -> Void = { try await Task.sleep(nanoseconds: $0) },
    send: () async throws -> Int
  ) async throws {
    for attempt in 0...3 {
      try Task.checkCancellation()
      switch try await send() {
      case 204: return
      case 503 where attempt < 3: try await pause(1_000_000_000 << attempt)
      default: throw URLError(.badServerResponse)
      }
    }
  }
  #endif
}
