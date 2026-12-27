import LocalAuthentication
import UIKit

/// Un défi par intention d’appel, jamais par changement de réseau.
final class PhoneCall {
  var challenge: LAContext?
  func cancel() {
    challenge?.invalidate()
    challenge = nil
  }
}

extension Duplex {
  func authorizeCall(_ start: @escaping () -> Void) {
    guard phoneCall.challenge == nil, UIApplication.shared.applicationState == .active else {
      return
    }
    let context = LAContext()
    phoneCall.challenge = context
    status = "Confirme l’appel"
    Task { @MainActor [weak self] in
      let accepted = try? await context.evaluatePolicy(
        .deviceOwnerAuthenticationWithBiometrics,
        localizedReason: "Démarrer un appel vocal avec Pénélope sur le Mac")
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
