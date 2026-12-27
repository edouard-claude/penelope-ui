import AVFoundation
import SwiftUI
import VisionKit

struct VoiceSheet: View {
  @ObservedObject var voice: Duplex
  @State private var scanned: String?
  @State private var scanner = false
  @State private var confirm: Pair?
  private func accept(_ text: String) {
    scanner = false
    if text.hasPrefix("penelope-v1|") {
      voice.status = "Mets à jour le Mac et génère un nouveau QR"
      return
    }
    do { confirm = try Pair.scan(text) } catch { voice.status = "Code Mac invalide" }
  }
  @State private var code = ""
  @Environment(\.dismiss) private var dismiss
  var body: some View {
    NavigationStack {
      Form {
        Section {
          Label(voice.status, systemImage: voice.listening ? "waveform" : "mic.slash")
          if voice.active {
            if !voice.verification.isEmpty {
              Text(voice.verification).font(.largeTitle.monospacedDigit())
              Text("Confirme sur le Mac uniquement si les six chiffres correspondent.")
            }
            Button("Arrêter la conversation", role: .destructive) { voice.stop() }
          } else {
            if voice.paired {
              Button("Parler à Pénélope") { voice.resumeLink() }.accessibilityIdentifier(
                "resume-voice")
              Button("Oublier ce Mac", role: .destructive) { voice.revoke() }
            } else {
              Button("Scanner le QR du Mac", systemImage: "qrcode.viewfinder") {
                Task {
                  guard DataScannerViewController.isSupported,
                    await AVCaptureDevice.requestAccess(for: .video),
                    DataScannerViewController.isAvailable
                  else {
                    voice.status = "Caméra indisponible · colle le code"
                    return
                  }
                  scanner = true
                }
              }.accessibilityIdentifier("scan-mac")
              SecureField("Code unique du Mac", text: $code)
                .textInputAutocapitalization(.never).autocorrectionDisabled()
                .accessibilityIdentifier("voice-code")
              Button("Démarrer le dialogue") {
                if code.hasPrefix("penelope-") { accept(code) } else { voice.begin(code) }
                code = ""
              }
              .disabled(code.isEmpty).accessibilityIdentifier("voice-start")
            }
          }
        } header: {
          Text("Conversation vocale")
        } footer: {
          Text(
            "Sur ton Mac, ouvre Voix puis Accès distant. Scanne une seule fois. La voix utilise le vrai daemon sur Wi-Fi ou réseau mobile."
          )
        }
        Section {
          Label("Parle pour interrompre la réponse.", systemImage: "waveform")
          Label(
            "Après le démarrage, le micro reste actif écran verrouillé. Utilise Arrêter pour couper la liaison.",
            systemImage: "lock")
          Label(
            "Les actions déjà lancées peuvent continuer.", systemImage: "exclamationmark.triangle")
        }
      }.sheet(
        isPresented: $scanner,
        onDismiss: {
          if let scanned {
            accept(scanned)
            self.scanned = nil
          }
        }
      ) {
        NavigationStack {
          Scanner(
            found: {
              scanned = $0
              scanner = false
            },
            fail: {
              scanner = false
              voice.status = "Caméra indisponible"
            }
          )
          .navigationTitle("QR du Mac").toolbar { Button("Annuler") { scanner = false } }
        }
      }
      .alert(
        "Associer ce Mac ?",
        isPresented: Binding(get: { confirm != nil }, set: { if !$0 { confirm = nil } }),
        presenting: confirm
      ) { pair in
        Button("Associer et parler") { voice.connect(pair) }
        Button("Annuler", role: .cancel) {}
      } message: { pair in
        Text(
          "Serveur " + pair.host
            + ". Vérifie le domaine et scanne uniquement le code de ton Mac. Le micro restera actif écran verrouillé."
        )
      }
      .navigationTitle("Voix").toolbar {
        ToolbarItem(placement: .confirmationAction) { Button("Fermer") { dismiss() } }
      }
    }
  }
}
