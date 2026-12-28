import Foundation

// Only opaque UI identifiers and presentation states can reach the lock screen.
enum ChatStatus: String, Codable, Hashable {
  case thinking, approval, question, reply, interrupted

  var label: String {
    switch self {
    case .thinking: "Réflexion en cours…"
    case .approval: "Ton accord est demandé"
    case .question: "Pénélope a une question"
    case .reply: "Réponse disponible"
    case .interrupted: "Envoi à vérifier"
    }
  }

  var icon: String {
    switch self {
    case .thinking: "ellipsis.bubble"
    case .approval: "hand.raised.fill"
    case .question: "questionmark.bubble.fill"
    case .reply: "checkmark.bubble.fill"
    case .interrupted: "exclamationmark.circle"
    }
  }

  init?(result: [String: Any]) {
    switch result["state"] as? String {
    case "answered":
      if result["host"] as? String == "mac", result["approval_id"] is String {
        self = .approval
      } else {
        let end = (result["text"] as? String)?.trimmingCharacters(in: .whitespacesAndNewlines).last
        self = end == "?" || end == "？" ? .question : .reply
      }
    case "expired", "uncertain": self = .interrupted
    default: return nil
    }
  }

  static func validID(_ value: String) -> Bool {
    value.hasPrefix("ui-") && UUID(uuidString: String(value.dropFirst(3))) != nil
  }

  static func validThread(_ value: String) -> Bool { value == "ui-main" || validID(value) }
}

#if canImport(ActivityKit) && os(iOS)
  import ActivityKit
  struct ChatAttributes: ActivityAttributes {
    typealias ContentState = ChatStatus
    let id: String
    let thread: String
  }
#endif

struct ChatWatch: Codable {
  struct Entry: Codable {
    let thread: String
    let sent: Date
    var finished = false
  }
  private(set) var entries: [String: Entry] = [:]

  mutating func prune(now: Date = Date()) {
    entries = entries.filter { now.timeIntervalSince($0.value.sent) < 3600 }
  }

  mutating func start(_ action: [String: Any]) -> String? {
    guard action["op"] as? String == "ask",
      let id = action["id"] as? String, ChatStatus.validID(id), entries[id] == nil,
      let thread = action["session"] as? String, ChatStatus.validThread(thread)
    else { return nil }
    if entries.count >= 64, let oldest = entries.min(by: { $0.value.sent < $1.value.sent }) {
      entries.removeValue(forKey: oldest.key)
    }
    entries[id] = Entry(thread: thread, sent: Date())
    return id
  }

  mutating func finish(_ turn: [String: Any]) -> (String, String, ChatStatus)? {
    guard let id = turn["id"] as? String, let entry = entries[id], !entry.finished,
      turn["session"] as? String == entry.thread,
      let result = turn["result"] as? [String: Any], let status = ChatStatus(result: result)
    else { return nil }
    entries[id]?.finished = true
    return (id, entry.thread, status)
  }
}
