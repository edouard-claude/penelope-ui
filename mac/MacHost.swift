import Foundation

extension Duplex {
  func setAccess(_ key: WritableKeyPath<Pair.Access, Bool>, enabled: Bool) {
    guard !revoking, !LocalTrust.shared.pending, let remote,
      let phone = remote.decisionPair.phone, var pair = Pair.read(),
      pair.phone == phone, pair.host == remote.decisionPair.host
    else {
      accessError = "Association indisponible. Modification non enregistrée."
      return
    }
    var next = pair.access ?? Pair.Access()
    next[keyPath: key] = enabled
    pair.access = next
    do {
      try pair.save()
      accessError = nil
      access = next
      if !next.voice, bridge != nil {
        bridge?.stop()
        bridge = nil
        remote.denyVoice()
      }
    } catch {
      accessError = "Échec du trousseau. Modification non enregistrée."
    }
  }

  func restoreAccess() {
    if LocalTrust.shared.pending {
      retryRevocation()
    } else if let pin = Pair.read()?.phone {
      do { try LocalTrust.shared.publish(pin) } catch { status = "Clé de l’iPhone indisponible" }
    }
  }

  func revokeMacAccess() {
    revoking = true
    let domain = Pair.read().map { $0.host == Pair.domain ? Pair.domain : "" } ?? Pair.domain
    do {
      if !LocalTrust.shared.pending { try LocalTrust.shared.revoke(domain: domain) }
    } catch {
      try? LocalTrust.shared.removePin()
      status = "Échec de l’enregistrement de la révocation. Réessaie."
      return
    }
    retryRevocation()
  }

  private func retryRevocation() {
    guard revocation == nil else { return }
    revoking = true
    do { try LocalTrust.shared.removePin() } catch {
      status = "Impossible de retirer la clé. Réessaie."
      return
    }
    guard Pair.forget() else {
      status = "Révocation bloquée par le trousseau. Réessaie."
      return
    }
    paired = false
    status = "Révoqué sur le Mac · confirmation du serveur en attente"
    revocation = Task { @MainActor [weak self] in
      await self?.registration?.value
      var seconds: UInt64 = 2
      while !Task.isCancelled {
        guard let self else { return }
        do {
          try await LocalTrust.shared.complete(domain: Pair.domain) {
            try await Pair.updateDevice("")
          }
          self.revoking = false
          self.revocation = nil
          self.status = "Association supprimée"
          return
        } catch {
          try? await Task.sleep(nanoseconds: seconds * 1_000_000_000)
          seconds = min(60, seconds * 2)
        }
      }
    }
  }

  private func register(_ pair: Pair) {
    guard registration == nil, pair.host == Pair.domain else { return }
    registration = Task { @MainActor [weak self] in
      defer { self?.registration = nil }
      guard self?.revoking == false else { return }
      do { try await pair.registerSync() } catch {
        if self?.revoking == false { self?.status = "Accès au chat non confirmé" }
      }
    }
  }

  func configureMacHost(_ link: RemoteLink, _ pair: Pair) {
    link.trusted = { [weak self] value in
      guard let self, let pin = value.phone, !self.revoking,
        !LocalTrust.shared.pending
      else { throw URLError(.userAuthenticationRequired) }
      var fresh = value
      fresh.access = nil
      try fresh.save()
      self.access = Pair.Access()
      try LocalTrust.shared.publish(pin)
      self.paired = true
      self.qr = ""
      self.register(value)
    }
    if let pin = pair.phone {
      do { try LocalTrust.shared.publish(pin) } catch {
        stop("Impossible de publier la clé de l’iPhone")
        return
      }
      access = pair.access ?? Pair.Access()
      register(pair)
    }
    link.allowControl = { [weak self] in self?.adminEnabled == true }
    if pair.phone == nil {
      qr = pair.code
      DispatchQueue.main.asyncAfter(deadline: .now() + 120) { [weak self, weak link] in
        if let self, let link, self.remote === link, !self.qr.isEmpty {
          self.stop("QR code expiré")
        }
      }
    }
    link.up = { [weak self, weak link] in
      guard let self, let link else { return }
      if link.settings {
        self.status = "Réglages iPhone · micro coupé"
        self.admin = MacSettings(link)
        return
      }
      guard self.access.voice else {
        self.status = "iPhone associé · voix non autorisée"
        link.denyVoice()
        return
      }
      self.status = "iPhone connecté · micro du Mac coupé"
      let engine = MacBridge()
      self.bridge = engine
      engine.response = { [weak link] data in link?.send(data) }
      engine.failure = { [weak self, weak link] text in
        self?.status = text
        link?.send(Data([0, 0, 0, 1, 88]))
      }
      engine.run()
    }
    link.input = { [weak self, weak link] data in
      guard let self, let link else { return }
      if link.settings {
        self.admin?.receive(
          data, allowed: self.adminEnabled, reads: self.access.reads,
          deposits: self.access.deposits, decisions: self.access.decisions, mcp: self.access.mcp)
      } else if self.access.voice {
        self.bridge?.write(data)
      }
    }
    link.down = { [weak self] in
      self?.admin = nil
      self?.bridge?.stop()
      self?.bridge = nil
    }
  }
}
