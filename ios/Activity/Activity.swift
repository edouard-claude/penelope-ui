import ActivityKit
import SwiftUI
import WidgetKit

@main
struct PenelopeActivity: WidgetBundle {
  var body: some Widget {
    MissionWidget()
    ChatWidget()
  }
}
struct MissionWidget: Widget {
  var body: some WidgetConfiguration {
    ActivityConfiguration(for: RunAttributes.self) { context in
      let mission = context.state
      HStack(spacing: 14) {
        Image(systemName: mission.icon).font(.title).foregroundStyle(.purple)
        VStack(alignment: .leading, spacing: 5) {
          Text("Pénélope").font(.caption).foregroundStyle(.secondary)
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
        DynamicIslandExpandedRegion(.trailing) { Text("#\(mission.id + 1)") }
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

struct ChatWidget: Widget {
  var body: some WidgetConfiguration {
    ActivityConfiguration(for: ChatAttributes.self) { context in
      HStack(spacing: 14) {
        Image(systemName: context.isStale ? "clock" : context.state.icon)
          .font(.title2).foregroundStyle(.purple)
        VStack(alignment: .leading, spacing: 4) {
          Text("Pénélope").font(.caption).foregroundStyle(.secondary)
          Text(context.isStale ? "Ouvrir pour actualiser" : context.state.label).font(.headline)
        }
        Spacer()
        Image(systemName: "chevron.right").foregroundStyle(.secondary)
      }.padding().widgetURL(URL(string: "penelope://chat/\(context.attributes.thread)"))
    } dynamicIsland: { context in
      let icon = context.isStale ? "clock" : context.state.icon
      let label = context.isStale ? "Ouvrir pour actualiser" : context.state.label
      return DynamicIsland {
        DynamicIslandExpandedRegion(.leading) { Label("Pénélope", systemImage: icon) }
        DynamicIslandExpandedRegion(.bottom) { Text(label).font(.headline) }
      } compactLeading: {
        Image(systemName: icon).foregroundStyle(.purple).accessibilityLabel(label)
      } compactTrailing: {
        if !context.isStale && context.state == .thinking { ProgressView().controlSize(.mini) }
      } minimal: {
        Image(systemName: icon).accessibilityLabel(label)
      }.widgetURL(URL(string: "penelope://chat/\(context.attributes.thread)"))
    }
  }
}
