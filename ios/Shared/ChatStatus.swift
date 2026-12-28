import Foundation

// Seuls les identifiants opaques et les états de présentation atteignent l’écran verrouillé.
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

  #if !ACTIVITY_EXTENSION
    static func validThread(_ value: String) -> Bool { validChatThread(value: value) }
  #endif
}

#if canImport(ActivityKit) && os(iOS)
  import ActivityKit
  struct ChatAttributes: ActivityAttributes {
    typealias ContentState = ChatStatus
    let id: String
    let thread: String
  }
#endif

#if !ACTIVITY_EXTENSION
  // Adaptation à la réponse de la WebView. Les champs libres restent éphémères.
  func chatStep(
    _ snapshot: Data, action: [String: Any] = [:], turns: [[String: Any]] = [],
    visible: String? = nil, alerts: Bool = false, now: Date = Date()
  ) -> ChatStep {
    let request = ChatAction(
      op: action["op"] as? String ?? "", id: action["id"] as? String ?? "",
      thread: action["session"] as? String ?? "")
    let results = turns.compactMap { turn -> ChatResult? in
      guard let id = turn["id"] as? String, let thread = turn["session"] as? String,
        let result = turn["result"] as? [String: Any], let state = result["state"] as? String
      else { return nil }
      return ChatResult(
        id: id, thread: thread, state: state, host: result["host"] as? String,
        hasApproval: result["approval_id"] is String, text: result["text"] as? String ?? "")
    }
    return advanceChat(
      snapshot: snapshot, now: now.timeIntervalSinceReferenceDate, action: request, turns: results,
      visible: visible, alerts: alerts)
  }
#endif
