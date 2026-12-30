import Foundation

/// Le worker lit uniquement la clé publique et le marqueur d'interdiction.
/// Aucun secret du trousseau ne transite par les fichiers d'état.
struct LocalTrust {
  let folder: URL
  static let shared = LocalTrust(
    folder: URL.applicationSupportDirectory.appending(path: "PenelopeV2Sync"))
  var marker: URL { folder.appending(path: "revoke.pending") }
  var pin: URL { folder.appending(path: "phone.pub") }
  var pending: Bool { FileManager.default.fileExists(atPath: marker.path) }

  private func write(_ data: Data, to path: URL) throws {
    try FileManager.default.createDirectory(
      at: folder, withIntermediateDirectories: true, attributes: [.posixPermissions: 0o700])
    let scratch = folder.appending(path: ".access-" + UUID().uuidString)
    guard
      FileManager.default.createFile(
        atPath: scratch.path, contents: data, attributes: [.posixPermissions: 0o600])
    else { throw URLError(.cannotWriteToFile) }
    defer { try? FileManager.default.removeItem(at: scratch) }
    guard rename(scratch.path, path.path) == 0 else { throw URLError(.cannotWriteToFile) }
  }

  func publish(_ key: Data) throws {
    guard !pending, key.count == 32 else { throw URLError(.userAuthenticationRequired) }
    try write(key.base64EncodedData(), to: pin)
  }

  func revoke(domain: String) throws {
    try write(Data(domain.utf8), to: marker)
    try removePin()
  }

  func removePin() throws {
    if unlink(pin.path) != 0 && errno != ENOENT { throw URLError(.cannotRemoveFile) }
  }

  func complete(domain: String, send: () async throws -> Void) async throws {
    let target = try String(contentsOf: marker, encoding: .utf8)
    if !target.isEmpty {
      guard target == domain else { throw URLError(.badURL) }
      try await send()
    }
    try FileManager.default.removeItem(at: marker)
  }
}
