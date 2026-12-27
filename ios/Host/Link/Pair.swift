import CryptoKit
import Foundation
import Security

struct Pair: Codable {
  let host: String
  let secret: Data
  var owner: String?
  var identity: Data?
  var phone: Data?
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
    return Pair(
      host: host, secret: SymmetricKey(size: .bits256).withUnsafeBytes { Data($0) }, owner: token)
  }
  var code: String { "penelope-v1|" + host + "|" + secret.base64EncodedString() }
  static func scan(_ code: String) throws -> Pair {
    let parts = code.split(separator: "|")
    guard parts.count == 3, parts[0] == "penelope-v1", valid(String(parts[1])),
      let key = Data(base64Encoded: String(parts[2])), key.count == 32
    else { throw URLError(.badURL) }
    return Pair(
      host: String(parts[1]), secret: key,
      identity: Curve25519.Signing.PrivateKey().rawRepresentation)
  }
  private func key(_ purpose: String) -> SymmetricKey {
    HKDF<SHA256>.deriveKey(
      inputKeyMaterial: SymmetricKey(data: secret), info: Data(("penelope-v1/" + purpose).utf8),
      outputByteCount: 32)
  }
  var token: String {
    key("broker").withUnsafeBytes { $0.map { String(format: "%02x", $0) }.joined() }
  }
  func seal(_ msg: Envelope) throws -> String {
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
    return try JSONDecoder().decode(Envelope.self, from: encoded)
  }
}
struct Envelope: Codable {
  let challenge: UUID
  var call: UUID?
  var sdp: String?
  var signer: Data?
  var proof: Data?
  private var payload: Data {
    Data((challenge.uuidString + (call?.uuidString ?? "") + (sdp ?? "")).utf8)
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
    let (_,response)=try await Self.transport.data(for:req)
    guard (response as? HTTPURLResponse)?.statusCode==204 else {throw URLError(.badServerResponse)}
  }
  #endif
}
