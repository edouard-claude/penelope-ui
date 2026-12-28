import ActivityKit
import BackgroundTasks
import OSLog
import SwiftUI
import UserNotifications
import WebKit

// Une seule origine, uniquement des ressources incluses dans l’application.
final class BundleFiles: NSObject, WKURLSchemeHandler {
  func webView(_ webView: WKWebView, start task: WKURLSchemeTask) {
    let root = Bundle.main.bundleURL.appendingPathComponent("Web").standardizedFileURL
    guard let url = task.request.url, url.host == "app" else {
      task.didFailWithError(URLError(.badURL))
      return
    }
    let file = root.appendingPathComponent(url.path).standardizedFileURL
    let types = [
      "js": "text/javascript", "html": "text/html", "wasm": "application/wasm", "css": "text/css",
    ]
    guard file.path.hasPrefix(root.path + "/"), let mime = types[file.pathExtension],
      let body = try? Data(contentsOf: file, options: .mappedIfSafe)
    else {
      task.didFailWithError(URLError(.fileDoesNotExist))
      return
    }
    let response = HTTPURLResponse(
      url: url, statusCode: 200, httpVersion: nil,
      headerFields: [
        "Content-Type": mime, "Access-Control-Allow-Origin": "penui://app",
        "Content-Security-Policy":
          "default-src 'none'; script-src 'self' 'unsafe-eval' penui:; style-src 'self' 'unsafe-inline'; connect-src penui:; img-src data: https://tile.openstreetmap.org; font-src data:; base-uri 'none'; form-action 'none'",
      ])!
    task.didReceive(response)
    task.didReceive(body)
    task.didFinish()
  }
  func webView(_ webView: WKWebView, stop task: WKURLSchemeTask) {}
}

private struct Cache: Decodable {
  struct Run: Decodable {
    struct Step: Decodable {}
    struct Definition: Decodable { let nodes: [Step] }
    struct Entry: Decodable { init(from decoder: Decoder) throws {} }
    let state: String
    let flow: Definition
    let history: [Entry]
  }
  let runs: [Run]
}

private struct ViewState: Decodable {
  let snapshot: String
  let runs: [Mission]
  let current: Int
  let tracking: Bool
  let thread: String?
  let tab: String
}

enum HostRoute:Equatable{
  case checking, unpaired, offline, vps, catchingUp, mac, control
  init(_ body:Any){
    guard let result=body as? [String:Any] else{self = .offline;return}
    if result["unpaired"] as? Bool == true{self = .unpaired;return}
    let info=result["presence"] as? [String:Any]
    switch info?["state"] as? String {
    case "mac": self=info?["control"] as? Bool == true ? .control : .mac
    case "catchup":self = .catchingUp
    case "vps":self = .vps
    default:self = .offline
    }
  }
  var caption:String{
    switch self {
    case .checking:return "Vérification de la connexion…"
    case .unpaired:return "Associe le Mac depuis Chat → Voix."
    case .offline:return "Connexion indisponible."
    case .vps:return "VPS actif · Mac indisponible. Chat et notes partagées restent disponibles."
    case .catchingUp:return "Le Mac rattrape le journal du VPS."
    case .mac:return "Mac en ligne. Gère les autorisations sur le Mac dans Pénélope → Accès iPhone."
    case .control:return "Mac en ligne · contrôle autorisé"
    }
  }
}

@MainActor
final class Companion: NSObject, ObservableObject, WKScriptMessageHandler, WKNavigationDelegate {
  static let shared = Companion()
  static let refreshID = "app.penelope.companion.refresh"
  @Published var tab = "chat"
  @Published var preferences = false
  @Published var showVoice = false
  @Published var controlling = false
  var inCall = false
  private var consulting = false
  private(set) var commanding = false
  let settings = PhoneSettings()
  @Published var route:HostRoute = .checking
  private var expiry:Task<Void,Never>?
  private func transition(_ next:HostRoute){
    expiry?.cancel()
    if route != next{ route=next }
    if next != .control && (controlling || (commanding && !(consulting && next == .mac))){
      endSettings()
      error=next.caption
    }
    guard next != .offline && next != .unpaired else{return}
    expiry=Task { @MainActor [weak self] in
      try? await Task.sleep(for:.seconds(15))
      if !Task.isCancelled {self?.transition(.offline)}
    }
  }
  func endSettings() {
    settings.close()
    commanding=false
    controlling=false
    web.evaluateJavaScript("window.penelopeSettings?.(false)")
  }
  @Published var waiting = 0
  @Published var alerts = UserDefaults.standard.bool(forKey: "alerts")
  @Published var track = UserDefaults.standard.bool(forKey: "track")
  @Published var ready = false
  @Published var error: String?
  @Published var push = "Non connecté"
  @Published var sharing: URL?
  private var pending: String?
  let chatFollow = ChatFollow()
  private var last: ViewState?
  private var writing: Task<Void, Never>?
  private let center = UNUserNotificationCenter.current()
  private let store = URL.applicationSupportDirectory.appendingPathComponent(
    ProcessInfo.processInfo.arguments.contains("-DemoTest") ? "test-v1.json" : "demo-v1.json"
  )
  private let log = Logger(subsystem: "app.penelope.companion", category: "host")
  private(set) lazy var web: WKWebView = {
    let config = WKWebViewConfiguration()
    config.setURLSchemeHandler(BundleFiles(), forURLScheme: "penui")
    config.applicationNameForUserAgent = "PenelopeUI/1.0 (+https://github.com/edouard-claude/penelope-ui)"
    config.websiteDataStore = .nonPersistent()
    config.userContentController.add(self, name: "penelope")
    let view = WKWebView(frame: .zero, configuration: config)
    view.navigationDelegate = self
    view.scrollView.contentInsetAdjustmentBehavior = .never
    view.scrollView.bounces = false
    view.underPageBackgroundColor = .clear
    view.isOpaque = false
    view.allowsLinkPreview = false
    view.load(URLRequest(url: URL(string: "penui://app/index.html")!))
    return view
  }()

  func webViewWebContentProcessDidTerminate(_ webView: WKWebView) {
    settings.close()
    commanding=false
    controlling=false
    save()
    ready = false
    webView.reload()
  }
  func webView(_ webView: WKWebView, didFail navigation: WKNavigation!, withError e: Error) {
    error = e.localizedDescription
  }
  func webView(
    _ webView: WKWebView, decidePolicyFor action: WKNavigationAction,
    decisionHandler: @escaping (WKNavigationActionPolicy) -> Void
  ) {
    let url = action.request.url
    decisionHandler(url?.absoluteString == "penui://app/index.html" ? .allow : .cancel)
  }

  func userContentController(
    _ userContentController: WKUserContentController, didReceive message: WKScriptMessage
  ) {
    guard message.frameInfo.isMainFrame, message.frameInfo.request.url?.host == "app" else {
      return
    }
    if message.body as? String == "settingsStart" {
      if !inCall && route == .control {controlling=true}
      else {endSettings();error = inCall ? "Termine la conversation vocale." : route.caption}
      return
    }
    if message.body as? String == "commandEnd" {
      guard !settings.inFlight else{return}
      commanding=false
      if !controlling {settings.close()}
      return
    }
    if message.body as? String == "settingsEnd" {
      settings.close()
      controlling=false
      return
    }
    if message.body as? String == "voice" {
      if !controlling {showVoice = true}
      return
    }
    if message.body as? String == "preferences" {
      preferences = true
      return
    }
    if let signal = message.body as? String, signal == "ready" {
      let saved =
        ProcessInfo.processInfo.arguments.contains("-FreshSession")
        ? "" : ((try? String(contentsOf: store, encoding: .utf8)) ?? "")
      deliver(saved)
      return
    }
    guard let map = message.body as? [String: Any] else { return }
    if let request = map["catalog"] as? [String: Any],
       let id = request["id"] as? String, let op = request["op"] as? String,
       let data = request["data"] as? String {
      Task { [weak self] in
        let value = try? await ModelCatalog.perform(op, data: data)
        self?.web.callAsyncJavaScript("window.penelopeCatalog?.(id,value)",
          arguments: ["id": id, "value": (value as Any?) ?? NSNull()],
          in: nil, in: .page, completionHandler: nil)
      }
      return
    }
    if let packet=map["admin"] as? [String:Any],let id=packet["id"] as? String {
      guard let method = DeviceMethod(rawValue: packet["method"] as? String ?? "") else {
        web.callAsyncJavaScript("window.penelopeAdmin?.(id,{error:'refused'})",arguments:["id":id],in:nil,in:.page,completionHandler:nil)
        return
      }
      let limited = method.limited
      let command = limited || method == .command
      guard (controlling || command) && (route == .control || (limited && route == .mac)) && !inCall else{
        let reason: String
        switch route {
        case .unpaired: reason = "pair"
        case .checking: reason = "checking"
        case .catchingUp: reason = "catchup"
        case .mac, .control: reason = "denied"
        case .vps, .offline: reason = "offline"
        }
        web.callAsyncJavaScript("window.penelopeAdmin?.(id,{error:reason})",arguments:["id":id,"reason":inCall ? "voice":reason],in:nil,in:.page,completionHandler:nil)
        return
      }
      guard !settings.inFlight else {
        web.callAsyncJavaScript("window.penelopeAdmin?.(id,{error:'busy'})",arguments:["id":id],in:nil,in:.page,completionHandler:nil)
        return
      }
      if command {commanding=true;consulting=limited}
      settings.request(packet, timeoutMs: map["timeout"] as? Int) { [weak self] response in
        self?.web.callAsyncJavaScript("window.penelopeAdmin?.(id,response)",arguments:["id":id,"response":response],in:nil,in:.page,completionHandler:nil)
      }
      return
    }
    if let action = map["sync"] as? [String:Any], let key = map["key"] as? String {
      Task { @MainActor in
        let body = await syncRequest(action)
        observeChat(body, action: action)
        transition(HostRoute(body))
        web.callAsyncJavaScript("window.penelopeResponse?.(key,body)",arguments:["key":key,"body":body],in:nil,in:.page,completionHandler:nil)
      }
      return
    }
    if let file = map["export"] as? String, let name = map["name"] as? String,
      name.range(of: "^[a-z0-9-]{1,64}$", options: .regularExpression) != nil
    {
      let url = URL.temporaryDirectory.appendingPathComponent(name + ".workflow.json")
      do {
        try Data(file.utf8).write(to: url, options: [.atomic, .completeFileProtection])
        sharing = url
      } catch { self.error = error.localizedDescription }
      return
    }
    guard let data = try? JSONSerialization.data(withJSONObject: map),
      let state = try? JSONDecoder().decode(ViewState.self, from: data)
    else { return }
    let before = last
    last = state
    if !ready {
      ready = true
      if let route = pending {
        pending = nil
        deliver(route)
      }
    }
    if state.tab != tab { tab = state.tab }
    let count = state.runs.filter { $0.status == "Waiting" }.count
    if count != waiting { waiting = count }
    writing?.cancel()
    writing = Task {
      try? await Task.sleep(for: .milliseconds(220))
      if !Task.isCancelled { save() }
    }
    if before?.runs != state.runs || before?.tracking != state.tracking
      || before?.current != state.current
    {
      if let before, alerts {
        for run in state.runs where run.status == "Waiting" || run.finished {
          if before.runs.first(where: { $0.id == run.id })?.status != run.status { notify(run) }
        }
      }
      Task { await reconcile() }
    }
  }
  private func syncRequest(_ action: [String: Any]) async -> Any {
    var body: Any = ["unpaired":true]
    if let pair = Pair.read(), let token = pair.syncToken {
      do {
        var req = URLRequest(url:URL(string:"https://" + Pair.domain + ":8443/v1/sync")!)
        req.httpMethod = "POST"
        req.httpBody = try pair.signedRequest(action)
        req.timeoutInterval = 9
        req.setValue("application/json", forHTTPHeaderField:"Content-Type")
        req.setValue("Bearer " + token, forHTTPHeaderField:"Authorization")
        let (data,response) = try await Pair.transport.data(for:req)
        if (response as? HTTPURLResponse)?.statusCode == 200 {
          body = try JSONSerialization.jsonObject(with:data)
        } else if (response as? HTTPURLResponse)?.statusCode != 401 { body = NSNull() }
      } catch { body = NSNull() }
    }
    return body
  }

  private func observeChat(_ body: Any, action: [String: Any]) {
    let reading = UIApplication.shared.applicationState == .active && last?.tab == "chat"
    chatFollow.receive(body, action: action, track: track, alerts: alerts, visible: reading ? last?.thread : nil)
  }

  func refreshChat() async {
    guard (track || alerts), chatFollow.needsRefresh() else { return }
    let action = ["op": "poll"]
    let body = await syncRequest(action)
    guard !Task.isCancelled else { return }
    observeChat(body, action: action)
  }

  func save() {
    guard let last else { return }
    do {
      try FileManager.default.createDirectory(
        at: store.deletingLastPathComponent(), withIntermediateDirectories: true)
      try Data(last.snapshot.utf8).write(to: store, options: [.atomic, .completeFileProtection])
      var resource = URLResourceValues()
      resource.isExcludedFromBackup = true
      var file = store
      try file.setResourceValues(resource)
    } catch { self.error = "Impossible de sauvegarder la session." }
  }
  private func deliver(_ value: String) {
    web.callAsyncJavaScript(
      "window.penelopeRoute(value)", arguments: ["value": value], in: nil, in: .page
    ) { result in
      if case .failure(let e) = result { self.error = e.localizedDescription }
    }
  }
  func navigate(_ value: String) {
    if ready { deliver(value) } else { pending = value }
  }
  func open(_ url: URL) {
    guard url.scheme == "penelope" else { return }
    switch url.host {
    case "run": if let id = Int(url.lastPathComponent), id >= 0 { navigate("run:\(id)") }
    case "chat":
      let thread = url.lastPathComponent
      navigate(ChatStatus.validThread(thread) ? "thread:\(thread)" : "chat")
    case "new", "missions", "workflows", "memory", "rules", "inbox": navigate(url.host!)
    default: break
    }
  }

  func authorize(_ enabled: Bool) async {
    let accepted: Bool
    if enabled {
      accepted =
        (try? await center.requestAuthorization(options: [.alert, .badge, .sound])) == true
      if !accepted { error = "Autorise les notifications dans Réglages pour recevoir les alertes." }
    } else {
      accepted = false
    }
    alerts = accepted
    if !ProcessInfo.processInfo.arguments.contains("-DemoTest") {
      UserDefaults.standard.set(accepted, forKey: "alerts")
    }
    if accepted {
      #if !targetEnvironment(simulator)
        UIApplication.shared.registerForRemoteNotifications()
      #else
        push = "Simulateur · alertes locales"
      #endif
    } else {
      center.removeAllPendingNotificationRequests()
      center.removeAllDeliveredNotifications()
      try? await center.setBadgeCount(0)
    }
    await reconcile()
  }
  func testNotification() {
    let content = UNMutableNotificationContent()
    content.title = "Pénélope"
    content.body = "Test de notification"
    content.sound = .default
    // La feuille des réglages doit être fermée avant la présentation de la bannière.
    let trigger = UNTimeIntervalNotificationTrigger(timeInterval: 2, repeats: false)
    let request = UNNotificationRequest(identifier: "local-test", content: content, trigger: trigger)
    Task {
      do { try await center.add(request) }
      catch { self.error = error.localizedDescription }
    }
  }
  func notify(_ run: Mission) {
    let content = UNMutableNotificationContent()
    content.title = "Pénélope"
    content.body = run.title
    content.categoryIdentifier = "MISSION"
    content.sound = .default
    content.threadIdentifier = "mission-\(run.id)"
    content.userInfo = ["run": run.id]
    center.add(
      UNNotificationRequest(identifier: "mission-\(run.id)", content: content, trigger: nil)
    ) { _ in }
  }
  func setTracking(_ value: Bool) {
    track = value
    UserDefaults.standard.set(value, forKey: "track")
    Task { await reconcile() }
  }
  func reconcile() async {
    chatFollow.reconcile(track: track, alerts: alerts)
    let runs: [Mission]
    if let last {
      runs = last.runs
    } else {
      guard let file = try? Data(contentsOf: store),
        let cached = try? JSONDecoder().decode(Cache.self, from: file)
      else { return }
      runs = cached.runs.enumerated().map { item in
        Mission(
          id: item.offset, status: item.element.state, count: item.element.history.count,
          total: item.element.flow.nodes.count - 1)
      }
    }
    if alerts { try? await center.setBadgeCount(runs.filter { $0.status == "Waiting" }.count) }
    for activity in Activity<RunAttributes>.activities {
      guard !Task.isCancelled else { return }
      let found = runs.first(where: { $0.id == activity.attributes.run })
      if !track || found == nil || found!.finished {
        await activity.end(
          found.map { ActivityContent(state: $0, staleDate: nil) }, dismissalPolicy: .immediate)
      } else if let found, found != activity.content.state {
        await activity.update(
          ActivityContent(state: found, staleDate: Date().addingTimeInterval(900)))
      }
    }
    guard let last, track, last.tracking, UIApplication.shared.applicationState == .active,
      let run = last.runs.first(where: { $0.id == last.current }), !run.finished,
      !Activity<RunAttributes>.activities.contains(where: { $0.attributes.run == run.id })
    else { return }
    do {
      _ = try Activity.request(
        attributes: RunAttributes(run: run.id),
        content: ActivityContent(state: run, staleDate: Date().addingTimeInterval(900)),
        pushType: nil)
    } catch { self.error = "Activité en direct indisponible. Vérifie les réglages iOS." }
  }
  func background() async {
    save()
    guard track || alerts else { return }
    chatFollow.background { [weak self] in await self?.refreshChat() }
    let request = BGAppRefreshTaskRequest(identifier: Self.refreshID)
    request.earliestBeginDate = Date().addingTimeInterval(900)
    do {
      #if compiler(>=6.4)
      try await BGTaskScheduler.shared.submitTaskRequest(request)
      #else
      try BGTaskScheduler.shared.submit(request)
      #endif
    } catch {
      log.info("Actualisation non programmée : \(error.localizedDescription, privacy:.public)")
    }
  }
}
