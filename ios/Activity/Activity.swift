import ActivityKit
import SwiftUI
import WidgetKit

@main
struct PenelopeActivity: Widget {
  var body: some WidgetConfiguration {
    ActivityConfiguration(for: RunAttributes.self) { context in
      let mission = context.state
      HStack(spacing: 14) {
        Image(systemName: mission.icon).font(.title).foregroundStyle(.purple)
        VStack(alignment: .leading, spacing: 5) {
          Text("Pénélope · Démo").font(.caption).foregroundStyle(.secondary)
          Text(context.isStale ? "Actualisation requise" : mission.title).font(.headline)
          Text("Mission \(mission.id + 1) · Étapes exécutées : \(mission.count)").font(.caption)
        }
        Spacer()
        Image(systemName: "chevron.right").accessibilityHidden(true)
      }.padding().widgetURL(mission.url)
    } dynamicIsland: { context in
      let mission = context.state
      return DynamicIsland {
        DynamicIslandExpandedRegion(.leading) { Label("Pénélope", systemImage: mission.icon) }
        DynamicIslandExpandedRegion(.trailing) { Text("Démo · #\(mission.id + 1)") }
        DynamicIslandExpandedRegion(.bottom) {
          Text(context.isStale ? "Actualisation requise" : mission.title).font(.headline)
        }
      } compactLeading: {
        Image(systemName: mission.icon).foregroundStyle(.purple)
      } compactTrailing: {
        Text(mission.status == "Waiting" ? "?" : "\(mission.count)")
      } minimal: {
        Image(systemName: mission.icon)
      }
      .widgetURL(mission.url)
    }
  }
}
