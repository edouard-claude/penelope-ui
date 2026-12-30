import ActivityKit
import Foundation

struct Mission: Codable, Hashable {
  let id: String
  let status: String
  let count: Int


  var active: Bool { ["Running", "Waiting", "Paused"].contains(status) }
  var finished: Bool { ["Done", "Stopped", "Budget", "Failed", "Blocked", "Reported"].contains(status) }
  var title: String {
    switch status {
    case "Waiting": return "Validation requise"
    case "Running": return "Mission en cours"
    case "Paused": return "Mission en pause"
    case "Done": return "Mission terminée"
    case "Blocked": return "Mission bloquée"
    case "Failed": return "Mission en échec"
    case "Budget": return "Limite atteinte"
    case "Reported": return "Résultat à vérifier"
    case "Stopped": return "Mission arrêtée"
    default: return "État inconnu"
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
  var url: URL? { URL(string: "penelope-v2://mission/\(id)") }
}

struct MissionAttributes: ActivityAttributes {
  typealias ContentState = Mission
  let id: String
}
