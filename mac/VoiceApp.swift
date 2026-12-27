import SwiftUI

@main
struct VoiceApp: App {
  @StateObject var voice = Duplex()
  @State private var config = false
  @State private var host = ""
  @State private var token = ""
  @State private var confirm = false
  private var resumeFile: URL {
    URL.applicationSupportDirectory.appending(path: "PenelopeUI/resume-voice")
  }
  private func resume(_ enabled: Bool) {
    if enabled {
      do {
        try FileManager.default.createDirectory(
          at: resumeFile.deletingLastPathComponent(), withIntermediateDirectories: true)
        try Data().write(to: resumeFile, options: .atomic)
      } catch { voice.status = "Relance automatique indisponible" }
    } else {
      try? FileManager.default.removeItem(at: resumeFile)
    }
  }
  var body: some Scene {
    Window("Pénélope · Voix", id: "voice") {
      VStack(spacing: 15) {
        Image(systemName: voice.active ? "waveform" : "mic").font(.system(size: 34))
          .foregroundStyle(.purple)
        Text(voice.status).font(.headline)
        let verification = voice.verification
        if !verification.isEmpty {
          Text(verification).font(.largeTitle.monospacedDigit())
          Text("Compare les six chiffres avec l’iPhone. Si les codes diffèrent, clique sur Arrêter.")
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
          if voice.paired {
            Toggle("Autoriser la voix", isOn: $voice.voiceEnabled)
            Text("Authentification biométrique à chaque nouvel appel.").font(.caption).foregroundStyle(.secondary)
            Toggle("Autoriser les consultations",isOn:$voice.readsEnabled)
            Text("Serveurs MCP connectés, contexte, statut, consommation, budget, mode et heures silencieuses. Lecture seule jusqu’à l’arrêt de l’accès.").font(.caption).foregroundStyle(.secondary)
            Toggle("Autoriser les décisions de l’iPhone",isOn:$voice.decisionsEnabled)
            Text("Uniquement les demandes des fils associés. Face ID à chaque décision.").font(.caption).foregroundStyle(.secondary)
            Toggle("Autoriser le dépôt de fichiers",isOn:$voice.depositsEnabled)
            Text("Pièces jointes du chat, 25 Mo par fichier. Aucun accès en lecture au disque.").font(.caption).foregroundStyle(.secondary)
            Toggle("Ajouter des MCP depuis l’iPhone",isOn:$voice.mcpEnabled)
            Text("URL HTTPS et nouveaux identifiants avec Face ID. Aucun processus local.").font(.caption).foregroundStyle(.secondary)
            Toggle("Autoriser les réglages de l’iPhone",isOn:$voice.adminEnabled)
            Text("Jusqu’à l’arrêt de l’accès. Autorise la gestion des secrets, des modèles et l’exécution de serveurs MCP sur ce Mac.").font(.caption).foregroundStyle(.secondary)
          }
          Button("Arrêter", role: .destructive) {
            resume(false)
            voice.stop()
          }.keyboardShortcut(.cancelAction)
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
            "La voix utilise la session réelle du daemon. Les actions déjà lancées peuvent continuer après une interruption."
          ).foregroundStyle(.secondary).multilineTextAlignment(.center)
          HStack {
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
                let file = URL.applicationSupportDirectory.appending(path:"PenelopeSync/relay/admin")
                if let key = try? String(contentsOf:file, encoding:.utf8),
                   let pair = try? Pair.create(Pair.domain, key.trimmingCharacters(in:.whitespacesAndNewlines)) {
                  voice.connect(pair)
                } else { config = true }
              }
            }
          }
          Button("Autoriser un appel Wi-Fi sans serveur") { voice.begin(phone: true) }.buttonStyle(.link).disabled(voice.revoking)
        }
        if voice.paired {
          Button("Révoquer l’iPhone", role: .destructive) { confirm = true }
            .confirmationDialog(
              "Déconnecter cet iPhone et oublier son identité ?", isPresented: $confirm
            ) {
              Button("Révoquer", role: .destructive) { voice.revoke() }
            }
        }
      }.frame(width: 350).padding(26)
        .onChange(of: voice.paired) { _, on in resume(on) }
        .onAppear {
          voice.restoreAccess()
          if voice.paired && !voice.active && !voice.revoking
            && FileManager.default.fileExists(atPath: resumeFile.path)
          {
            voice.resumeLink()
          }
        }
        .onDisappear { voice.stop() }
    }.windowResizability(.contentSize)
  }
}
