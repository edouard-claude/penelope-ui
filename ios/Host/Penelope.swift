import ActivityKit
import AppIntents
import BackgroundTasks
import SwiftUI
import UserNotifications
import WebKit

final class AppDelegate: NSObject, UIApplicationDelegate, UNUserNotificationCenterDelegate {
  func application(
    _ application: UIApplication,
    didFinishLaunchingWithOptions options: [UIApplication.LaunchOptionsKey: Any]? = nil
  ) -> Bool {
    let center = UNUserNotificationCenter.current()
    center.delegate = self
    let review = UNNotificationAction(
      identifier: "REVIEW", title: "Examiner", options: [.foreground, .authenticationRequired])
    center.setNotificationCategories([
      UNNotificationCategory(identifier: "MISSION", actions: [review], intentIdentifiers: [])
    ])
    #if !targetEnvironment(simulator)
      if UserDefaults.standard.bool(forKey: "alerts") {
        application.registerForRemoteNotifications()
      }
    #endif
    return true
  }
  func application(
    _ application: UIApplication, didRegisterForRemoteNotificationsWithDeviceToken token: Data
  ) {
    // Le jeton ne quitte pas le téléphone tant que le Mac n’est pas appairé.
    Companion.shared.push = "Alertes locales · Push distant non configuré"
  }
  func application(
    _ application: UIApplication, didFailToRegisterForRemoteNotificationsWithError error: Error
  ) {
    Companion.shared.push = "APNs indisponible"
  }
  func application(
    _ application: UIApplication, didReceiveRemoteNotification userInfo: [AnyHashable: Any],
    fetchCompletionHandler completionHandler: @escaping (UIBackgroundFetchResult) -> Void
  ) {
    // Un push est un signal. Le serveur authentifié doit fournir le nouvel état.
    completionHandler(.noData)
  }
  func userNotificationCenter(
    _ center: UNUserNotificationCenter, willPresent notification: UNNotification
  ) async -> UNNotificationPresentationOptions {
    [.banner, .list, .sound]
  }
  func userNotificationCenter(
    _ center: UNUserNotificationCenter, didReceive response: UNNotificationResponse
  ) async {
    if response.notification.request.identifier == "local-test" {
      await MainActor.run { Companion.shared.navigate("missions") }
      return
    }
    if let thread = response.notification.request.content.userInfo["thread"] as? String,
       ChatStatus.validThread(thread) {
      await MainActor.run { Companion.shared.navigate("thread:\(thread)") }
      return
    }
    let id = response.notification.request.content.userInfo["run"] as? Int
    await MainActor.run { Companion.shared.navigate(id.map { "run:\($0)" } ?? "inbox") }
  }
}
struct OpenMissions: AppIntent {
  static var title: LocalizedStringResource = "Ouvrir les missions"
  static var openAppWhenRun: Bool = true
  @MainActor func perform() async throws -> some IntentResult {
    Companion.shared.navigate("missions")
    return .result()
  }
}
struct OpenInbox: AppIntent {
  static var title: LocalizedStringResource = "Voir les validations"
  static var openAppWhenRun: Bool = true
  @MainActor func perform() async throws -> some IntentResult {
    Companion.shared.navigate("inbox")
    return .result()
  }
}
struct Shortcuts: AppShortcutsProvider {
  static var appShortcuts: [AppShortcut] {
    AppShortcut(
      intent: OpenMissions(), phrases: ["Ouvre les missions de \(.applicationName)"],
      shortTitle: "Missions", systemImageName: "square.stack.3d.up")
    AppShortcut(
      intent: OpenInbox(), phrases: ["Voir les validations de \(.applicationName)"],
      shortTitle: "Validations", systemImageName: "tray")
  }
}
struct LocalUI: UIViewRepresentable {
  let host: Companion
  func makeUIView(context: Context) -> UIView {
    let container = UIView()
    let web = host.web
    web.translatesAutoresizingMaskIntoConstraints = false
    container.addSubview(web)
    container.keyboardLayoutGuide.usesBottomSafeArea = false
    NSLayoutConstraint.activate([
      web.leadingAnchor.constraint(equalTo: container.leadingAnchor),
      web.trailingAnchor.constraint(equalTo: container.trailingAnchor),
      web.topAnchor.constraint(equalTo: container.topAnchor),
      web.bottomAnchor.constraint(equalTo: container.keyboardLayoutGuide.topAnchor)
    ])
    return container
  }
  func updateUIView(_ view: UIView, context: Context) {}
}

private struct Welcome: View {
  @Environment(\.accessibilityReduceMotion) var reduceMotion
  @State private var pulse = false
  var body: some View {
    ZStack {
      Color("Launch").ignoresSafeArea()
      Image("Ruban").resizable().frame(width:64,height:64)
        .scaleEffect(pulse && !reduceMotion ? 1.055 : 1)
        .opacity(pulse && !reduceMotion ? 0.82 : 1)
        .accessibilityLabel("Pénélope")
        .onAppear {
          if !reduceMotion {
            withAnimation(.easeInOut(duration:0.85).repeatForever(autoreverses:true)) { pulse = true }
          }
        }
    }
  }
}
struct Share: UIViewControllerRepresentable {
  let file: URL
  func makeUIViewController(context: Context) -> UIActivityViewController {
    UIActivityViewController(activityItems: [file], applicationActivities: nil)
  }
  func updateUIViewController(_ view: UIActivityViewController, context: Context) {}
}
struct Preferences: View {
  @ObservedObject var host: Companion
  let voiceActive: Bool
  @Environment(\.dismiss) var dismiss
  var body: some View {
    NavigationStack {
      Form {
        Section("Pénélope sur Mac") {
          Button {
            host.controlling=true
            host.web.evaluateJavaScript("window.penelopeSettings?.(true)")
            dismiss()
          } label: {Label("Piloter le Mac", systemImage:"slider.horizontal.3")}
          .disabled(voiceActive || host.route != .control)
          Text(host.route.caption).font(.callout).foregroundStyle(.secondary)
          if host.route == .vps || host.route == .catchingUp {
            Button("Modèle de secours du VPS"){host.navigate("fallback");dismiss()}
            Button("Notes partagées"){host.navigate("memory");dismiss()}
          }
          if voiceActive {Text("Termine la conversation vocale pour accéder aux réglages.").font(.caption)}
        }
        Section {
          Toggle(
            "Notifications",
            isOn: Binding(
              get: { host.alerts }, set: { value in Task { await host.authorize(value) } }))
          Toggle(
            "Activités en direct", isOn: Binding(get: { host.track }, set: { host.setTracking($0) })
          )
          .disabled(!ActivityAuthorizationInfo().areActivitiesEnabled)
          if host.track {
            Text("Activités en cours : \(Activity<RunAttributes>.activities.count + Activity<ChatAttributes>.activities.count)")
              .accessibilityIdentifier("live-count")
          }
          if host.alerts {
            Button("Tester une alerte locale") {
              host.testNotification()
              dismiss()
            }
          }
        } header: {
          Text("Suivi")
        } footer: {
          Text(
            "Suis les réponses et les missions sur la Dynamic Island et l’écran verrouillé. Le contenu reste privé. Les alertes locales peuvent attendre la réouverture de l’app."
          )
        }
        Section("Connexion") {
          LabeledContent("Mac", value: Pair.read() == nil ? "Non appairé":"Appairé")
          Text(host.push).font(.callout)

        }
        Section {
          Button("Voir les validations") {
            host.navigate("inbox")
            dismiss()
          }
          Button("Nouveau fil") {
            host.navigate("new")
            dismiss()
          }
          Button("Réglages iOS") {
            UIApplication.shared.open(URL(string: UIApplication.openSettingsURLString)!)
          }
        }
      }.navigationTitle("Pénélope")
        .toolbar { ToolbarItem(placement: .confirmationAction) { Button("Fermer") { dismiss() } } }
    }
  }
}
struct MobileRoot: View {
  @ObservedObject var host: Companion
  @Namespace private var activeTab
  @Environment(\.accessibilityReduceMotion) private var reduceMotion
  @StateObject private var voice = Duplex()

  @Environment(\.scenePhase) var phase
  @Environment(\.verticalSizeClass) var size
  private let items = [
    ("chat", "Chat", "bubble.left"), ("missions", "Missions", "square.stack.3d.up"),
    ("atelier", "Atelier", "square.grid.2x2"),
  ]
  var body: some View {
    VStack(spacing: 0) {
      if !host.controlling && voice.active {
        HStack {
          Button {
            host.showVoice = true
          } label: {
            Label(
              voice.active ? voice.status : "Voix", systemImage: voice.active ? "waveform" : "mic"
            )
            .font(.subheadline.weight(.medium)).lineLimit(1).frame(minHeight: 44)
          }.accessibilityIdentifier("voice")
          Spacer()
          if voice.active {
            Button("Arrêter", role: .destructive) { voice.stop() }.frame(minHeight: 44)
          }
        }.padding(.horizontal, 16).tint(.purple)
      }
      LocalUI(host: host).frame(maxWidth: .infinity, maxHeight: .infinity)

      if !host.controlling {
      HStack(spacing: 2) {
        ForEach(items, id: \.0) { key, name, symbol in
          let selected = host.tab == key || (key == "atelier" && !["chat","missions"].contains(host.tab))
          Button {
            host.navigate(key)
          } label: {
            VStack(spacing: 3) {
              Image(systemName: symbol).font(.system(size: 18, weight: .medium))
                .overlay(alignment: .topTrailing) {
                  if key == "missions" && host.waiting > 0 {
                    Text("\(host.waiting)").font(.system(size: 10, weight: .bold)).frame(
                      minWidth: 15, minHeight: 15
                    ).foregroundStyle(.white).background(.red, in: Capsule()).offset(x: 10, y: -6)
                  }
                }
              if size != .compact {
                Text(name).font(.caption.weight(.medium)).lineLimit(1).minimumScaleFactor(0.7)
              }
            }.frame(maxWidth: .infinity, minHeight: 46)
              .foregroundStyle(selected ? Color(red: 0.8, green: 0.73, blue: 1) : .secondary)
              .background {
                if selected {
                  Capsule().fill(Color.purple.opacity(0.20))
                    .matchedGeometryEffect(id: "selectedTab", in: activeTab)
                }
              }
          }.buttonStyle(.plain).accessibilityLabel(name).accessibilityAddTraits(
            selected ? .isSelected : []
          )
          .accessibilityIdentifier("tab-" + key)
        }
      }.animation(reduceMotion ? nil : .easeInOut(duration:0.19),value:host.tab).padding(4).frame(maxWidth: 334).glassEffect(.regular, in: Capsule())
        .padding(.horizontal, 16).padding(.bottom, 3)
      }
    }.background(Color(red: 0.098, green: 0.102, blue: 0.118).ignoresSafeArea())
      .ignoresSafeArea(.keyboard, edges: .bottom)
      .preferredColorScheme(.dark)
      .sheet(isPresented: $host.showVoice) { VoiceSheet(voice: voice) }
      .sheet(isPresented: $host.preferences) { Preferences(host: host,voiceActive:voice.active) }
      .sheet(
        isPresented: Binding(get: { host.sharing != nil }, set: { if !$0 { host.sharing = nil } })
      ) {
        if let url = host.sharing { Share(file: url) }
      }
      .alert(
        "Pénélope",
        isPresented: Binding(get: { host.error != nil }, set: { if !$0 { host.error = nil } })
      ) {
        Button("Fermer") { host.error = nil }
      } message: {
        Text(host.error ?? "")
      }
      .onOpenURL { host.open($0) }
      .onChange(of: voice.active) { _,on in host.inCall=on;if on && host.commanding {host.endSettings()} }
      .onReceive(NotificationCenter.default.publisher(for: UIApplication.protectedDataWillBecomeUnavailableNotification)) { _ in
        host.endSettings()
      }
      .onChange(of: phase) { _, p in
        if p == .background {
          host.endSettings()
          host.save()
          Task { await host.background() }
        }
        if p == .active { host.chatFollow.stop(); Task { await host.reconcile() } }
      }
      .overlay {
        if phase != .active || !host.ready {
          Welcome()
        }
      }
  }
}
@main
struct PenelopeApp: App {
  @UIApplicationDelegateAdaptor(AppDelegate.self) var delegate
  var body: some Scene {
    WindowGroup { MobileRoot(host: Companion.shared) }
      .backgroundTask(.appRefresh("app.penelope.companion.refresh")) {
        await Companion.shared.refreshChat()
        await Companion.shared.reconcile()
      }
  }
}
