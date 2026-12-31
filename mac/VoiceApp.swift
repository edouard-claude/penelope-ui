import SwiftUI

// La liaison appartient au processus, indépendamment de la durée de vie du menu.
@main
@MainActor
private final class AccessDelegate: NSObject, NSApplicationDelegate, NSPopoverDelegate {
  private let voice = Duplex()
  private let panel = NSPopover()
  private var item: NSStatusItem?

  static func main() {
    let app = NSApplication.shared
    let delegate = AccessDelegate()
    app.delegate = delegate
    withExtendedLifetime(delegate) { app.run() }
  }

  func applicationDidFinishLaunching(_ notification: Notification) {
    let item = NSStatusBar.system.statusItem(withLength: NSStatusItem.squareLength)
    self.item = item
    if let url = Bundle.main.url(forResource: "ruban", withExtension: "svg"),
      let logo = NSImage(contentsOf: url)
    {
      logo.size = NSSize(width: 19, height: 19)
      logo.accessibilityDescription = "Pénélope V2 · Accès iPhone"
      item.button?.image = logo
    } else {
      item.button?.title = "P"
    }
    item.button?.toolTip = "Pénélope V2 · Accès iPhone"
    item.button?.target = self
    item.button?.action = #selector(toggleMenu)
    panel.behavior = .transient
    panel.delegate = self
    panel.animates = false
    let host = NSHostingController(rootView: AccessMenu(voice: voice))
    // Un redimensionnement après ouverture recentrait le menu sur la barre.
    host.sizingOptions = []
    panel.contentViewController = host
    voice.restoreAccess()
    if voice.paired && !voice.revoking
      && FileManager.default.fileExists(atPath: AccessMenu.resumeFile.path)
    {
      voice.resumeLink()
    }
    if CommandLine.arguments.contains("--show") { showMenu() }
  }

  // La relance silencieuse ne peut ni activer un droit ni modifier l’appairage.
  func application(_ sender: NSApplication, openFiles filenames: [String]) {
    sender.reply(toOpenOrPrint: filenames == [AccessMenu.resumeFile.path] ? .success : .failure)
  }

  func applicationShouldHandleReopen(_ sender: NSApplication, hasVisibleWindows flag: Bool) -> Bool
  {
    showMenu()
    return false
  }

  @objc private func toggleMenu() {
    if panel.isShown { panel.performClose(nil) } else { showMenu() }
  }

  private func showMenu() {
    guard let button = item?.button, !panel.isShown else { return }
    guard let screen = button.window?.screen ?? NSScreen.main else { return }
    if !voice.active, let home = ProcessInfo.processInfo.environment["PENELOPE_V2_HOME"],
      let thread = try? String(contentsOfFile: home + "/state/voice-thread", encoding: .utf8),
      thread.hasPrefix("ui-"), thread.count <= 39 {
      voice.thread = thread
    }
    let height: CGFloat = voice.active || !voice.paired ? 560 : 350
    panel.contentSize = NSSize(width: 350, height: min(height, screen.visibleFrame.height - 48))
    NSApp.activate(ignoringOtherApps: true)
    panel.show(relativeTo: button.bounds, of: button, preferredEdge: .minY)
    panel.contentViewController?.view.window?.makeKey()
  }

  func popoverDidShow(_ notification: Notification) {
    guard let button = item?.button, let bar = button.window,
      let screen = bar.screen, let window = panel.contentViewController?.view.window
    else { return }
    let anchor = bar.convertToScreen(button.convert(button.bounds, to: nil))
    let visible = screen.visibleFrame
    let x = min(
      max(visible.minX + 4, anchor.midX - window.frame.width / 2),
      visible.maxX - window.frame.width - 4)
    let top = min(anchor.minY, visible.maxY)
    window.setFrameTopLeftPoint(NSPoint(x: x.rounded(), y: top))
  }
}

private struct AccessMenu: View {
  @ObservedObject var voice: Duplex
  @State private var config = false
  @State private var host = ""
  @State private var token = ""
  @State private var confirm = false
  static var resumeFile: URL {
    URL.applicationSupportDirectory.appending(path: "PenelopeV2UI/resume-voice")
  }
  private func resume(_ enabled: Bool) {
    if enabled {
      do {
        try FileManager.default.createDirectory(
          at: Self.resumeFile.deletingLastPathComponent(), withIntermediateDirectories: true)
        try Data().write(to: Self.resumeFile, options: .atomic)
      } catch { voice.status = "Relance automatique indisponible" }
    } else {
      try? FileManager.default.removeItem(at: Self.resumeFile)
    }
  }
  private func grant(_ key: WritableKeyPath<Pair.Access, Bool>) -> Binding<Bool> {
    Binding(get: { voice.access[keyPath: key] }, set: { voice.setAccess(key, enabled: $0) })
  }
  var body: some View {
    ScrollView {
      VStack(alignment: .leading, spacing: 12) {
        HStack {
          Label("Accès iPhone", systemImage: "iphone").font(.headline)
          Spacer()
          Text("Pénélope").foregroundStyle(.secondary)
        }
        Text(voice.status).font(.callout).foregroundStyle(.secondary)
        if voice.listening || voice.muted { VoiceControls(voice: voice) }
        Divider()
        let verification = voice.verification
        if !verification.isEmpty {
          Text(verification).font(.largeTitle.monospacedDigit())
          Text(
            "Compare les six chiffres avec l’iPhone. Si les codes diffèrent, clique sur Arrêter."
          )
          .multilineTextAlignment(.center)
          Button("Les codes correspondent") {
            voice.remote?.confirmPairing(verification)
          }.buttonStyle(.borderedProminent)
        } else if !voice.qr.isEmpty, let image = qrImage(voice.qr) {
          Image(nsImage: image).interpolation(.none).resizable().frame(width: 220, height: 220)
            .padding(18).background(.white, in: RoundedRectangle(cornerRadius: 12))
          Text("Sur ton iPhone, ouvre Chat → Voix et scanne ce code privé dans les deux minutes.")
            .multilineTextAlignment(.center)
        }
        if !voice.invitation.isEmpty {
          Button("Copier le code Wi-Fi temporaire") {
            let paste = NSPasteboard.general
            paste.clearContents()
            paste.setString(voice.invitation, forType: .string)
            let version = paste.changeCount
            DispatchQueue.main.asyncAfter(deadline: .now() + 120) {
              if paste.changeCount == version { paste.clearContents() }
            }
          }
        }
        if voice.active {
          if voice.paired && voice.remote != nil {
            VStack(alignment: .leading, spacing: 10) {
              Text("Autorisations de cet iPhone").font(.headline)
              Toggle("Approbations avec Face ID", isOn: grant(\.decisions))
              Text(
                "Valider ou refuser les demandes des conversations associées. Chaque décision exige Face ID."
              )
              .font(.caption).foregroundStyle(.secondary)
              Toggle("Autoriser les consultations", isOn: grant(\.reads))
              Text("Contexte, statut, consommation, budget et serveurs MCP en lecture seule.")
                .font(.caption).foregroundStyle(.secondary)
              Toggle("Autoriser le dépôt de fichiers", isOn: grant(\.deposits))
              Toggle("Ajouter des MCP depuis l’iPhone", isOn: grant(\.mcp))
              Toggle("Autoriser la voix", isOn: grant(\.voice))
              if let error = voice.accessError {
                Text(error).foregroundStyle(.red).font(.caption)
              } else {
                Text(
                  "Enregistrement automatique dans le trousseau du Mac. Révoquer l’iPhone efface ces choix."
                )
                .font(.caption).foregroundStyle(.secondary)
              }
              Divider()
              Toggle("Réglages temporaires", isOn: $voice.adminEnabled)
              Text(
                "Accès aux secrets, aux modèles et aux serveurs MCP locaux jusqu’à l’arrêt de la liaison. Inutile pour les approbations."
              )
              .font(.caption).foregroundStyle(.secondary)
            }.frame(maxWidth: .infinity, alignment: .leading)
          }
          Button(voice.remote != nil ? "Suspendre l’accès iPhone" : "Arrêter", role: .destructive) {
            resume(false)
            voice.stop()
          }
        } else if config {
          Text("Serveur Pénélope").font(.headline)
          TextField("voix.exemple.fr", text: $host)
          SecureField("Jeton d’administration du relais", text: $token)
          HStack {
            Button("Annuler") {
              token = ""
              config = false
            }
            Button("Afficher le QR code") {
              do {
                let pair = try Pair.create(
                  host.trimmingCharacters(in: .whitespacesAndNewlines),
                  token.trimmingCharacters(in: .whitespacesAndNewlines))
                token = ""
                config = false
                voice.connect(pair)
              } catch { voice.status = "Vérifie le domaine et le jeton" }
            }.buttonStyle(.borderedProminent)
          }
        } else {
          Text(
            "Active la liaison pour gérer les autorisations de ton iPhone. Le dialogue vocal est facultatif."
          ).foregroundStyle(.secondary).multilineTextAlignment(.center)
          HStack {
            Text("Fil · " + voice.thread).font(.caption)
            Button("Parler sur ce Mac") { voice.begin() }.buttonStyle(.borderedProminent)
            if voice.revoking {
              Button("Réessayer la révocation") { voice.revoke() }
            } else if voice.paired {
              Button("Activer l’accès iPhone") {
                resume(true)
                voice.resumeLink()
              }
            } else {
              Button("Accès distant") {
                let file = URL.applicationSupportDirectory.appending(
                  path: "PenelopeV2Sync/relay/admin")
                if let key = try? String(contentsOf: file, encoding: .utf8),
                  let pair = try? Pair.create(
                    Pair.domain, key.trimmingCharacters(in: .whitespacesAndNewlines))
                {
                  voice.connect(pair)
                } else {
                  config = true
                }
              }
            }
          }
          Button("Autoriser un appel Wi-Fi sans serveur") { voice.begin(phone: true) }.buttonStyle(
            .link
          ).disabled(voice.revoking)
        }
        if voice.paired {
          Button("Révoquer l’iPhone", role: .destructive) { confirm = true }
            .confirmationDialog(
              "Déconnecter cet iPhone et oublier son identité ?", isPresented: $confirm
            ) {
              Button("Révoquer", role: .destructive) { voice.revoke() }
            }
        }
        Divider()
        Button("Quitter le module d’accès") { NSApp.terminate(nil) }
          .buttonStyle(.link).font(.caption)
      }.padding(18).frame(width: 350, alignment: .leading)
    }
    .scrollBounceBehavior(.basedOnSize)
    .frame(width: 350).frame(maxHeight: .infinity, alignment: .top)
    .onChange(of: voice.paired) { _, on in resume(on) }
    .onDisappear {
      token = ""
      config = false
      confirm = false
      if !voice.paired || voice.remote == nil { voice.stop() }
    }
  }
}
