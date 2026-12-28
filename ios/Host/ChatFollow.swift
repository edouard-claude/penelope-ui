import ActivityKit
import UIKit
import UserNotifications

@MainActor
final class ChatFollow {
  private static let key = "chat-follow-v1"
  private var watch =
    UserDefaults.standard.data(forKey: key)
    .flatMap { try? JSONDecoder().decode(ChatWatch.self, from: $0) } ?? ChatWatch()
  private var task: Task<Void, Never>?
  private var ticket = UIBackgroundTaskIdentifier.invalid

  private func save() {
    UserDefaults.standard.set(try? JSONEncoder().encode(watch), forKey: Self.key)
  }

  private var pending: Bool { watch.entries.values.contains { !$0.finished } }

  func reset() {
    stop()
    watch = ChatWatch()
    UserDefaults.standard.removeObject(forKey: Self.key)
    let center = UNUserNotificationCenter.current()
    Task {
      let notices = await center.deliveredNotifications()
      center.removeDeliveredNotifications(
        withIdentifiers: notices.map(\.request.identifier).filter { $0.hasPrefix("chat.") })
    }
    closeObsolete(track: false)
  }

  private func closeObsolete(track: Bool) {
    for activity in Activity<ChatAttributes>.activities
    where !track || watch.entries[activity.attributes.id]?.finished != false {
      Task { await activity.end(nil, dismissalPolicy: .immediate) }
    }
  }

  func reconcile(track: Bool, alerts: Bool) {
    if !track && !alerts {
      reset()
      return
    }
    watch.prune()
    save()
    closeObsolete(track: track)
  }

  func receive(_ body: Any, action: [String: Any], track: Bool, alerts: Bool, visible: String?) {
    guard track || alerts, let response = body as? [String: Any],
      let turns = response["turns"] as? [[String: Any]]
    else { return }
    watch.prune()
    let started = watch.start(action)
    let updates = turns.compactMap { watch.finish($0) }
    if started != nil || !updates.isEmpty { save() }
    for (id, thread, status) in updates {
      for activity in Activity<ChatAttributes>.activities where activity.attributes.id == id {
        let policy: ActivityUIDismissalPolicy =
          visible == thread ? .immediate : .after(Date().addingTimeInterval(30))
        Task {
          await activity.end(
            ActivityContent(state: status, staleDate: nil), dismissalPolicy: policy)
        }
      }
      guard alerts, visible != thread else { continue }
      let content = UNMutableNotificationContent()
      content.title = "Pénélope"
      content.body = status.label
      content.threadIdentifier = thread
      content.userInfo = ["thread": thread]
      if status == .approval || status == .question { content.sound = .default }
      UNUserNotificationCenter.current().add(
        UNNotificationRequest(identifier: "chat." + id, content: content, trigger: nil))
    }
    guard track, let id = started, let entry = watch.entries[id], !entry.finished,
      ActivityAuthorizationInfo().areActivitiesEnabled,
      UIApplication.shared.applicationState == .active
    else { return }
    let old = Activity<ChatAttributes>.activities
    let content = ActivityContent(
      state: ChatStatus.thinking, staleDate: Date().addingTimeInterval(120))
    if (try? Activity.request(
      attributes: ChatAttributes(id: id, thread: entry.thread), content: content, pushType: nil))
      != nil
    {
      for activity in old { Task { await activity.end(nil, dismissalPolicy: .immediate) } }
    }
  }

  func stop() {
    task?.cancel()
    task = nil
    if ticket != .invalid {
      UIApplication.shared.endBackgroundTask(ticket)
      ticket = .invalid
    }
  }

  // Finish only an existing turn within the short grace period granted by iOS.
  func background(refresh: @escaping @MainActor () async -> Void) {
    stop()
    guard pending, UIApplication.shared.applicationState != .active else { return }
    ticket = UIApplication.shared.beginBackgroundTask(withName: "Pénélope Chat") { [weak self] in
      self?.stop()
    }
    guard ticket != .invalid else { return }
    task = Task {
      let deadline = ContinuousClock.now.advanced(by: .seconds(20))
      while !Task.isCancelled && pending && ContinuousClock.now < deadline {
        try? await Task.sleep(for: .seconds(3))
        guard !Task.isCancelled, pending else { break }
        await refresh()
      }
      if !Task.isCancelled { stop() }
    }
  }

  func needsRefresh() -> Bool {
    watch.prune()
    return pending
  }
}
