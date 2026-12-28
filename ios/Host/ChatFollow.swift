import ActivityKit
import UIKit
import UserNotifications

@MainActor
final class ChatFollow {
  private static let key = "chat-follow-v1"
  private var snapshot = UserDefaults.standard.data(forKey: key) ?? Data()
  private var pending = Set<String>()
  private var task: Task<Void, Never>?
  private var ticket = UIBackgroundTaskIdentifier.invalid

  init() {
    apply(chatStep(snapshot))
  }

  private func apply(_ step: ChatStep) {
    pending = Set(step.pending)
    guard snapshot != step.snapshot else { return }
    snapshot = step.snapshot
    UserDefaults.standard.set(snapshot, forKey: Self.key)
  }

  func reset() {
    stop()
    snapshot = Data()
    pending.removeAll()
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
    where !track || !pending.contains(activity.attributes.id) {
      Task { await activity.end(nil, dismissalPolicy: .immediate) }
    }
  }

  func reconcile(track: Bool, alerts: Bool) {
    if !track && !alerts {
      reset()
      return
    }
    apply(chatStep(snapshot))
    closeObsolete(track: track)
  }

  func receive(_ body: Any, action: [String: Any], track: Bool, alerts: Bool, visible: String?) {
    guard track || alerts, let response = body as? [String: Any],
      let turns = response["turns"] as? [[String: Any]]
    else { return }
    let step = chatStep(snapshot, action: action, turns: turns, visible: visible, alerts: alerts)
    apply(step)
    for update in step.notices {
      guard let status = ChatStatus(rawValue: update.status) else { continue }
      let id = update.id
      let thread = update.thread
      for activity in Activity<ChatAttributes>.activities where activity.attributes.id == id {
        let policy: ActivityUIDismissalPolicy =
          update.immediate ? .immediate : .after(Date().addingTimeInterval(30))
        Task {
          await activity.end(
            ActivityContent(state: status, staleDate: nil), dismissalPolicy: policy)
        }
      }
      guard update.alert else { continue }
      let content = UNMutableNotificationContent()
      content.title = "Pénélope"
      content.body = status.label
      content.threadIdentifier = thread
      content.userInfo = ["thread": thread]
      if update.sound { content.sound = .default }
      UNUserNotificationCenter.current().add(
        UNNotificationRequest(identifier: "chat." + id, content: content, trigger: nil))
    }
    guard track, let entry = step.started,
      ActivityAuthorizationInfo().areActivitiesEnabled,
      UIApplication.shared.applicationState == .active
    else { return }
    let old = Activity<ChatAttributes>.activities
    let content = ActivityContent(
      state: ChatStatus.thinking, staleDate: Date().addingTimeInterval(120))
    if (try? Activity.request(
      attributes: ChatAttributes(id: entry.id, thread: entry.thread), content: content, pushType: nil))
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

  // iOS accorde un court délai pour terminer un tour déjà en cours.
  func background(refresh: @escaping @MainActor () async -> Void) {
    stop()
    guard !pending.isEmpty, UIApplication.shared.applicationState != .active else { return }
    ticket = UIApplication.shared.beginBackgroundTask(withName: "Pénélope Chat") { [weak self] in
      self?.stop()
    }
    guard ticket != .invalid else { return }
    task = Task {
      let deadline = ContinuousClock.now.advanced(by: .seconds(20))
      while !Task.isCancelled && !pending.isEmpty && ContinuousClock.now < deadline {
        try? await Task.sleep(for: .seconds(3))
        guard !Task.isCancelled, !pending.isEmpty else { break }
        await refresh()
      }
      if !Task.isCancelled { stop() }
    }
  }

  func needsRefresh() -> Bool {
    apply(chatStep(snapshot))
    return !pending.isEmpty
  }
}
