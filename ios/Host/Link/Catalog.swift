import Foundation

enum ModelCatalog {
  private static let file = URL.cachesDirectory.appending(path: "openrouter-v1.json")
  private static let limit = 8 * 1024 * 1024

  static func perform(_ op: String, data: String) async throws -> String {
    switch op {
    case "read":
      guard let size = try file.resourceValues(forKeys: [.fileSizeKey]).fileSize,
            size <= limit else { throw URLError(.dataLengthExceedsMaximum) }
      return try String(contentsOf: file, encoding: .utf8)
    case "save":
      guard data.utf8.count <= limit else { throw URLError(.dataLengthExceedsMaximum) }
      try Data(data.utf8).write(to: file, options: .atomic)
      return ""
    case "fetch":
      let url = URL(string: "https://openrouter.ai/api/v1/models")!
      var request = URLRequest(url: url, cachePolicy: .reloadIgnoringLocalCacheData, timeoutInterval: 15)
      request.httpShouldHandleCookies = false
      let (tmp, response) = try await Pair.transport.download(for: request)
      defer { try? FileManager.default.removeItem(at: tmp) }
      guard (response as? HTTPURLResponse)?.statusCode == 200, response.url == url,
            let size = try tmp.resourceValues(forKeys: [.fileSizeKey]).fileSize,
            size <= limit else { throw URLError(.badServerResponse) }
      return try String(contentsOf: tmp, encoding: .utf8)
    default: throw URLError(.unsupportedURL)
    }
  }
}
