import ActivityKit
import Foundation

struct Mission: Codable, Hashable {
  let id: Int
  let status: String
  let count: Int
  let total: Int

  var finished: Bool { status == "Done" || status == "Stopped" }
  var title: String {
    switch status {
    case "Waiting": return "Validation requise"
    case "Running": return "Mission en cours"
    case "Paused": return "Mission en pause"
    case "Done": return "Mission terminée"
    case "Stopped": return "Mission arrêtée"
    default: return "Ouvrir Pénélope"
    }
  }
  var icon: String {
    switch status {
    case "Waiting": return "person.crop.circle.badge.clock"
    case "Running": return "bolt.fill"
    case "Paused": return "pause.circle"
    case "Done": return "checkmark.circle.fill"
    default: return "stop.circle"
    }
  }
  var url: URL { URL(string: "penelope://run/\(id)")! }
}

struct RunAttributes: ActivityAttributes {
  typealias ContentState = Mission
  let run: Int
}
