import AVFoundation
import Network
import SwiftUI

#if os(iOS)
  import MediaPlayer
#endif

// Le graphe audio vit hors de WKWebView, y compris pendant le verrouillage.
final class Duplex: NSObject, ObservableObject, AVAudioPlayerDelegate {
  @Published var status = "Micro coupé"
  @Published var active = false
  @Published var listening = false
  @Published var invitation = ""
  private var generation = UUID()
  private var engine: AVAudioEngine?
  private var player: AVAudioPlayer?
  private var sounds = [Data]()
  private var packets = Packets()
  private var transport: Stream?
  private var remote: RemoteLink?
  @Published var paired = Pair.read() != nil
  @Published var qr = ""
  private var waitingForAudio: UUID?
  func revoke() {
    stop()
    #if os(macOS)
    if let pair = Pair.read(), pair.host == Pair.domain {
      Task { @MainActor in
        do { try await pair.registerSync(revoke:true); forgetLocal() }
        catch { status = "Révocation non confirmée · réessayer en ligne" }
      }
      return
    }
    #endif
    forgetLocal()
  }
  private func forgetLocal() {
    if Pair.forget() {
      paired = false
      status = "Association supprimée"
    } else {
      status = "Suppression impossible dans le trousseau"
    }
  }
  func resumeLink() {
    guard let saved = Pair.read() else {
      status = "Association indisponible"
      return
    }
    connect(saved)
  }
  func connect(_ pair: Pair) {
    guard !active else { return }
    let link = RemoteLink(pair)
    active = true
    remote = link
    status = "Connexion…"
    link.status = { [weak self] text in self?.status = text }
    link.error = { [weak self] text in self?.stop(text) }
    link.trusted = { [weak self] value in
      try value.save()
      self?.paired = true
      self?.qr = ""
    }
    #if os(macOS)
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
        self.status = "iPhone connecté · micro du Mac coupé"
        if let saved = Pair.read() {
          Task { @MainActor in
            do { try await saved.registerSync() }
            catch { self.status = "Voix active · accès au chat non confirmé" }
          }
        }
        let engine = MacBridge()
        self.bridge = engine
        engine.response = { [weak link] data in link?.send(data) }
        engine.failure = { [weak self, weak link] text in
          self?.status = text
          link?.send(Data([0, 0, 0, 1, 88]))
        }
        engine.run()
      }
      link.input = { [weak self,weak link] data in
        guard let self,let link else{return}
        if link.settings { self.admin?.receive(data, allowed:self.adminEnabled, reads:self.readsEnabled, deposits:self.depositsEnabled, decisions:self.decisionsEnabled, mcp:self.mcpEnabled) }
        else { self.bridge?.write(data) }
      }
      link.down = { [weak self] in
        self?.admin = nil
        self?.bridge?.stop()
        self?.bridge = nil
      }
    #else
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
    #endif
    link.start()
  }
  private func limitReconnect() {
    let token = UUID()
    waitingForAudio = token
    DispatchQueue.main.asyncAfter(deadline: .now() + 35) { [weak self] in
      if self?.waitingForAudio == token { self?.stop("Mac indisponible · micro coupé") }
    }
  }
  private var observers = [NSObjectProtocol]()
  #if os(macOS)
    private var bridge: MacBridge?
    @Published var mcpEnabled = false
    @Published var decisionsEnabled = false
    @Published var depositsEnabled = false
    @Published var readsEnabled = false
    @Published var adminEnabled = false { didSet { if !adminEnabled {remote?.expireLease()} } }
    private var admin: MacSettings?
  #else
    private var commands = [(MPRemoteCommand, Any)]()
    private func lockControls() {
      let center = MPRemoteCommandCenter.shared()
      for action in [center.stopCommand, center.pauseCommand, center.togglePlayPauseCommand] {
        let id = generation
        let token = action.addTarget { [weak self] _ in
          DispatchQueue.main.async { [weak self] in
            if self?.generation == id { self?.stop() }
          }
          return .success
        }
        commands.append((action, token))
      }
      MPNowPlayingInfoCenter.default().nowPlayingInfo = [
        MPMediaItemPropertyTitle: "Pénélope · Micro actif",
        MPNowPlayingInfoPropertyIsLiveStream: true,
        MPNowPlayingInfoPropertyPlaybackRate: 1.0,
      ]
    }
  #endif
  func begin(_ code: String = "", phone: Bool = false) {
    guard !active else { return }
    active = true
    status = "Connexion…"
    let id = generation
    #if os(macOS)
      let bridge = MacBridge()
      self.bridge = bridge
      bridge.failure = { [weak self] text in self?.stop(text) }
      bridge.response = { [weak self] data in self?.receive(data) }
      bridge.update = { [weak self] text, code in
        self?.status = text
        self?.invitation = code
      }
      if phone { bridge.listen() } else { bridge.run() }
    #else
      let parts = code.trimmingCharacters(in: .whitespacesAndNewlines).split(separator: "|")
      guard parts.count == 2, let key = Data(base64Encoded: String(parts[1])), key.count == 32
      else {
        stop("Code Mac invalide")
        return
      }
      let stream = Stream(
        NWConnection(
          host: NWEndpoint.Host(String(parts[0])), port: Wire.port, using: Wire.parameters(key)))
      transport = stream
      stream.closed = { [weak self] in self?.stop("Liaison interrompue. Vérifie le Mac et le code.")
      }
      stream.input = { [weak self] data in self?.receive(data) }
      stream.start {}
    #endif
    DispatchQueue.main.asyncAfter(deadline: .now() + 18) { [weak self] in
      guard let self, self.generation == id, !phone, !self.listening else { return }
      self.stop("Connexion expirée")
    }
  }
  private func receive(_ data: Data) {
    do {
      var events = [(UInt8, Data)]()
      try packets.read(data) { events.append(($0, $1)) }
      for (kind, body) in events where active {
        switch kind {
        case 88: stop("Vérifie le daemon et les modèles vocaux sur le Mac")
        case 82:
          waitingForAudio = nil
          if listening { status = "À l’écoute" } else { requestMic() }
        case 83:
          cut()
          status = "Je t’écoute"  // S
        case 84: status = "Réflexion…"  // T
        case 87:  // W
          guard sounds.count < 32 else { throw URLError(.dataLengthExceedsMaximum) }
          sounds.append(body)
          try playNext()
        case 68: if player == nil { status = "À l’écoute" }  // D
        case 69:
          cut()
          status = "Tour en échec · réessaie"  // E
        case 76:
          cut()
          status = "Prise trop longue · 30 s maximum"  // L
        default: throw URLError(.cannotParseResponse)
        }
      }
    } catch { stop("Réponse audio illisible") }
  }
  private func cut() {
    player?.stop()
    player = nil
    sounds.removeAll()
  }
  private func playNext() throws {
    guard player == nil else { return }
    guard !sounds.isEmpty else {
      status = "À l’écoute"
      return
    }
    let next = try AVAudioPlayer(data: sounds.removeFirst())
    player = next
    next.delegate = self
    guard next.play() else { throw URLError(.cannotDecodeContentData) }
    status = "Pénélope parle · tu peux l’interrompre"
  }
  func audioPlayerDidFinishPlaying(_ audio: AVAudioPlayer, successfully ok: Bool) {
    guard player === audio else { return }
    player = nil
    do { try playNext() } catch { stop("Lecture impossible") }
  }
  private func requestMic() {
    let id = generation
    status = "Accès au micro…"
    let result: (Bool) -> Void = { [weak self] granted in
      DispatchQueue.main.async {
        guard let self, self.generation == id, !self.listening else { return }
        guard granted else {
          self.stop("Autorise le micro dans Réglages")
          return
        }
        do { try self.capture(id) } catch {
          self.stop("Micro indisponible · vérifie la sortie audio")
        }
      }
    }
    #if os(iOS)
      guard UIApplication.shared.applicationState == .active else {
        stop()
        return
      }
      AVAudioApplication.requestRecordPermission(completionHandler: result)
    #else
      AVCaptureDevice.requestAccess(for: .audio, completionHandler: result)
    #endif
  }
  private func capture(_ id: UUID) throws {
    #if os(iOS)
      let session = AVAudioSession.sharedInstance()
      try session.setCategory(
        .playAndRecord, mode: .voiceChat, options: [.defaultToSpeaker, .allowBluetoothHFP])
      try session.setActive(true)
      observe(AVAudioSession.interruptionNotification)
      observe(AVAudioSession.mediaServicesWereResetNotification)
    #endif
    let graph = AVAudioEngine()
    let mic = graph.inputNode
    try mic.setVoiceProcessingEnabled(true)
    let source = mic.outputFormat(forBus: 0)
    guard source.channelCount > 0, source.sampleRate > 0,
      let pcm = AVAudioFormat(
        commonFormat: .pcmFormatInt16, sampleRate: 16000, channels: 1, interleaved: true),
      let converter = AVAudioConverter(from: source, to: pcm)
    else { throw URLError(.cannotDecodeRawData) }
    engine = graph
    let convert: @Sendable (AVAudioPCMBuffer) -> Void = { [weak self] input in
      let frames =
        AVAudioFrameCount(ceil(Double(input.frameLength) * 16000 / source.sampleRate)) + 32
      guard let output = AVAudioPCMBuffer(pcmFormat: pcm, frameCapacity: frames) else { return }
      var used = false
      var error: NSError?
      let state = converter.convert(to: output, error: &error) { _, flag in
        if used {
          flag.pointee = .noDataNow
          return nil
        }
        used = true
        flag.pointee = .haveData
        return input
      }
      guard state != .error, let samples = output.int16ChannelData else {
        DispatchQueue.main.async { [weak self] in
          if self?.generation == id { self?.stop("Conversion micro impossible") }
        }
        return
      }
      let data = Data(bytes: samples[0], count: Int(output.frameLength) * 2)
      DispatchQueue.main.async { [weak self] in
        guard let self, self.generation == id, !data.isEmpty else { return }
        #if os(iOS)
          self.transport?.send(data, limit: 32000)
          if self.waitingForAudio == nil { self.remote?.send(data) }
        #else
          self.bridge?.write(data)
        #endif
      }
    }
    if #available(macOS 27, iOS 27, *) {
      try mic.installAudioTap(onBus: 0, bufferSize: 1024, format: source) { buffer, _ in
        convert(AVAudioPCMBuffer(copying: buffer))
      }
    } else {
      mic.installTap(onBus: 0, bufferSize: 1024, format: source) { buffer, _ in convert(buffer) }
    }
    try graph.start()
    observe(.AVAudioEngineConfigurationChange, object: graph)
    #if os(iOS)
      lockControls()
    #endif
    listening = true
    status = "À l’écoute"
  }
  private func observe(_ name: Notification.Name, object: AnyObject? = nil) {
    let id = generation
    observers.append(
      NotificationCenter.default.addObserver(forName: name, object: object, queue: .main) {
        [weak self] _ in
        if self?.generation == id { self?.stop("Audio interrompu · relance la conversation") }
      })
  }
  func stop(_ reason: String = "Micro coupé") {
    generation = UUID()
    #if os(macOS)
    mcpEnabled = false
    decisionsEnabled = false
    depositsEnabled = false
    readsEnabled = false
    adminEnabled = false
    admin = nil
    #endif
    remote?.stop()
    remote = nil
    qr = ""
    waitingForAudio = nil
    observers.forEach { NotificationCenter.default.removeObserver($0) }
    observers.removeAll()
    engine?.inputNode.removeTap(onBus: 0)
    engine?.stop()
    engine = nil
    cut()
    packets = Packets()
    transport?.closed = {}
    transport?.close()
    transport = nil
    #if os(macOS)
      bridge?.stop()
      bridge = nil
    #else
      if !commands.isEmpty {
        for (command, token) in commands { command.removeTarget(token) }
        commands.removeAll()
        MPNowPlayingInfoCenter.default().nowPlayingInfo = nil
      }
      try? AVAudioSession.sharedInstance().setActive(false, options: .notifyOthersOnDeactivation)
    #endif
    invitation = ""
    active = false
    listening = false
    status = reason
  }
}
