import Foundation
@main struct PairFixture {
  static func main() async throws {
    let file = URL(fileURLWithPath:CommandLine.arguments[1])
    let owner = try String(contentsOf:URL.applicationSupportDirectory.appending(path:"PenelopeSync/relay/admin"),encoding:.utf8).trimmingCharacters(in:.whitespacesAndNewlines)
    var host = try Pair.create(Pair.domain,owner)
    if CommandLine.arguments.contains("--forget") {
      let phone = try JSONDecoder().decode(Pair.self,from:Data(contentsOf:file))
      var proof = Envelope(challenge:UUID())
      try proof.sign(phone.identity!)
      host.phone = try proof.verified(nil)
      try await host.registerSync(revoke:true)
      try FileManager.default.removeItem(at:file)
      return
    }
    let phone = try Pair.scan(host.code)
    var proof = Envelope(challenge:UUID())
    try proof.sign(phone.identity!)
    host.phone = try proof.verified(nil)
    precondition(host.syncToken == phone.syncToken)
    try await host.registerSync()
    try JSONEncoder().encode(phone).write(to:file,options:.atomic)
  }
}
