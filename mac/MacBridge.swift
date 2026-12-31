import CryptoKit
import Foundation
import Network
import SystemConfiguration

// Le seul flux entrant autorisé est le PCM brut d'un téléphone appairé.
final class MacBridge {
  var failure: (String) -> Void = { _ in }
  var response: (Data) -> Void = { _ in }
  var update: (String, String) -> Void = { _, _ in }
  private var listener: NWListener?
  private var peers = [UUID: Stream]()
  private var phone: Stream?
  private var child: Process?
  private let mic = Pipe()
  private let events = Pipe()
  private let writer = DispatchQueue(label: "app.penelope.voice.pcm")
  private var queued = 0
  private var activity: NSObjectProtocol?
  func listen(interface: NWInterface.InterfaceType = .wifi) {
    let key = SymmetricKey(size: .bits256).withUnsafeBytes { Data($0) }
    do {
      let params = Wire.parameters(key)
      params.requiredInterfaceType = interface
      let server = try NWListener(using: params, on: Wire.port)
      listener = server
      guard let local = SCDynamicStoreCopyLocalHostName(nil) as String? else {
        failure("Nom réseau du Mac indisponible")
        return
      }
      server.stateUpdateHandler = { [weak self] state in
        guard let self, self.listener != nil else { return }
        switch state {
        case .ready:
          self.update(
            "En attente de l’iPhone · 2 min", local + ".local|" + key.base64EncodedString())
        case .failed: self.failure("Réseau local indisponible")
        default: break
        }
      }
      server.newConnectionHandler = { [weak self] connection in
        guard let self, self.peers.count < 4, self.phone == nil else {
          connection.cancel()
          return
        }
        let peer = Stream(connection)
        let id = UUID()
        self.peers[id] = peer
        peer.closed = { [weak self] in self?.peers.removeValue(forKey: id) }
        peer.start { [weak self, weak peer] in
          guard let self, let peer, self.phone == nil, self.listener != nil else { return }
          self.phone = peer
          self.listener?.cancel()
          self.listener = nil
          self.peers.removeAll()
          peer.input = { [weak self] data in self?.write(data) }
          peer.closed = { [weak self] in self?.failure("iPhone déconnecté") }
          self.update("iPhone connecté · micro du Mac coupé", "")
          self.run()
        }
      }
      server.start(queue: .main)
      DispatchQueue.main.asyncAfter(deadline: .now() + 120) { [weak self] in
        if self?.listener != nil { self?.failure("Code expiré") }
      }
    } catch { failure("Relais indisponible") }
  }
  func run() {
    let proc = Process()
    proc.executableURL = Bundle.main.url(forAuxiliaryExecutable: "penelope")
    guard proc.executableURL != nil else {
      failure("Moteur absent")
      return
    }
    guard let home = ProcessInfo.processInfo.environment["PENELOPE_V2_HOME"],
      home.hasPrefix("/"), FileManager.default.fileExists(atPath: home + "/.penelope-v2")
    else {
      failure("Profil local V2 indisponible")
      return
    }
    proc.arguments = ["--home", home, "voice", "--stdio", "--duplex"]
    var environment = ProcessInfo.processInfo.environment
    if environment["PENELOPE_HOME"] == home { environment.removeValue(forKey: "PENELOPE_HOME") }
    environment["PENELOPE_SECRETS"] = "file"
    if home.hasSuffix("/.penelope-v2-local") {
      environment["PENELOPE_MASTER_KEY_FILE"] = URL(fileURLWithPath: home)
        .deletingLastPathComponent().appending(path: ".local/penelope-v2/master").path
    }
    proc.environment = environment
    proc.standardInput = mic
    proc.standardOutput = events
    proc.standardError = FileHandle.nullDevice
    proc.terminationHandler = { [weak self] _ in
      DispatchQueue.main.async { [weak self] in
        self?.failure("Vérifie le daemon et les modèles STT/TTS locaux")
      }
    }
    events.fileHandleForReading.readabilityHandler = { [weak self] file in
      let data = file.availableData
      if data.isEmpty {
        file.readabilityHandler = nil
        return
      }
      DispatchQueue.main.async { [weak self] in
        guard let self, self.child != nil else { return }
        if let phone = self.phone { phone.send(data) } else { self.response(data) }
      }
    }
    do {
      try proc.run()
      child = proc
      activity = ProcessInfo.processInfo.beginActivity(
        options: [.idleSystemSleepDisabled, .userInitiated], reason: "Conversation vocale Pénélope")
    } catch { failure("Lancement de Pénélope impossible") }
  }
  func write(_ data: Data) {
    guard child != nil else { return }
    queued += data.count
    guard queued <= 65536 else {
      failure("Flux micro saturé")
      return
    }
    let file = mic.fileHandleForWriting
    writer.async { [weak self] in
      do { try file.write(contentsOf: data) } catch {
        DispatchQueue.main.async { [weak self] in self?.failure("Moteur déconnecté") }
      }
      DispatchQueue.main.async { [weak self] in self?.queued -= data.count }
    }
  }
  func stop() {
    failure = { _ in }
    listener?.cancel()
    listener = nil
    peers.removeAll()
    phone?.close()
    phone = nil
    events.fileHandleForReading.readabilityHandler = nil
    if let proc = child, proc.isRunning { proc.terminate() }
    child = nil
    try? mic.fileHandleForWriting.close()
    if let activity { ProcessInfo.processInfo.endActivity(activity) }
    activity = nil
  }
}
