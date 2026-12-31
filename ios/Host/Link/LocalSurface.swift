#if os(iOS)
import Foundation
import Network
import LocalAuthentication

// Le QR local est distinct du relais et n'ouvre jamais le microphone.
extension Pair {
  var localSurface: Bool { owner == nil && macPublic == nil && identity == nil }
  static func localCode(_ text: String) -> Pair? {
    let fields = text.split(separator: "|")
    guard fields.count == 3, fields[0] == "penelope-wifi-v2",
      IPv4Address(String(fields[1])) != nil,
      let secret = Data(base64Encoded: String(fields[2])), secret.count == 32 else { return nil }
    return Pair(host: String(fields[1]), secret: secret)
  }

  @MainActor func localRequest(_ packet: [String: Any]) async -> Any {
    guard localSurface, let bytes = try? JSONSerialization.data(withJSONObject: packet),
      bytes.count < 98304 else { return NSNull() }
    if let admin = packet["admin"] as? [String: Any],
      let method = admin["method"] as? String, method == "ui.decide" || method == "ui.approvals" {
      guard (try? await LAContext().evaluatePolicy(.deviceOwnerAuthenticationWithBiometrics,
        localizedReason: "Accéder aux approbations de Pénélope V2")) == true
      else { return ["error": "denied"] }
    }
    return await withCheckedContinuation { continuation in
      let stream = Stream(NWConnection(host: NWEndpoint.Host(host), port: 48728,
        using: Wire.parameters(secret)))
      var data = Data()
      var finished = false
      func finish(_ result: Any) {
        guard !finished else { return }
        finished = true
        stream.input = { _ in }
        stream.close()
        continuation.resume(returning: result)
      }
      stream.closed = { finish(NSNull()) }
      stream.input = { chunk in
        data.append(chunk)
        guard data.count >= 4 else { return }
        let count = data.prefix(4).reduce(0) { $0 * 256 + Int($1) }
        guard count <= 8_388_608 else { finish(NSNull()); return }
        if data.count >= count + 4 {
          finish((try? JSONSerialization.jsonObject(with: data.dropFirst(4))) ?? NSNull())
        }
      }
      stream.start { stream.send(Wire.packet(1, bytes)) }
      DispatchQueue.main.asyncAfter(deadline: .now() + 15) { finish(NSNull()) }
    }
  }
}
#endif
