import AVFoundation
import LocalAuthentication
import UIKit

/// Un défi par intention d’appel, jamais par changement de réseau.
final class PhoneCall {
  var challenge: LAContext?
  var authenticate: (LAContext) async throws -> Bool = { context in
    try await context.evaluatePolicy(
      .deviceOwnerAuthenticationWithBiometrics,
      localizedReason: "Démarrer un appel vocal avec Pénélope sur le Mac")
  }
  var requestMicrophone: (@escaping (Bool) -> Void) -> Void = { completion in
    AVAudioApplication.requestRecordPermission(completionHandler: completion)
  }
  var foreground: () -> Bool = { UIApplication.shared.applicationState == .active }
  func cancel() {
    challenge?.invalidate()
    challenge = nil
  }
}

extension Duplex {
  func authorizeCall(_ start: @escaping () -> Void) {
    guard phoneCall.challenge == nil, phoneCall.foreground() else {
      return
    }
    let context = LAContext()
    phoneCall.challenge = context
    status = "Confirme l’appel"
    Task { @MainActor [weak self] in
      guard let authenticate = self?.phoneCall.authenticate else { return }
      let accepted = try? await authenticate(context)
      guard let self, self.phoneCall.challenge === context else { return }
      self.phoneCall.cancel()
      guard accepted == true else {
        self.status = "Appel annulé"
        return
      }
      start()
    }
  }

  func configurePhoneCall(_ link: RemoteLink) {
    link.up = { [weak self] in self?.status = "Démarrage du moteur…" }
    link.input = { [weak self] data in self?.receive(data) }
    link.down = { [weak self] in
      guard let self else { return }
      self.cut()
      self.packets = Packets()
      self.status = "Reconnexion…"
      self.limitReconnect()
    }
    limitReconnect()
  }
}
