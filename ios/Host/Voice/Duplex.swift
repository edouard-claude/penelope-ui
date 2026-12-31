import AVFoundation
import Network
import SwiftUI
#if os(macOS)
  import CoreAudio
#endif

#if os(iOS)
  import MediaPlayer
#endif

// Graphe natif indépendant de WKWebView.
final class Duplex: NSObject, ObservableObject, AVAudioPlayerDelegate {
  @Published var status = "Micro coupé"
  @Published var active = false
  @Published var listening = false
  @Published var muted = false
  @Published var outputOff = false
  @Published var transcript = ""
  @Published var answer = ""
  @Published var thread = "ui-main"
  @Published var session = ""
  @Published var fallback = false
  private var turn: UInt64 = 0
  private var blocked: UInt64?
  private var speed: Float = 1
  private var captureID = UUID()

  func send(_ kind: UInt8, _ body: Data = Data()) {
    let packet = Wire.packet(kind, body)
    #if os(iOS)
      transport?.send(packet, limit: 32000)
      if waitingForAudio == nil || kind == 85 { remote?.send(packet) }
    #else
      bridge?.write(packet)
    #endif
  }
  func interrupt() {
    blocked = turn
    cut()
    packets.cut()
    send(67)
    status = "Réponse interrompue"
  }
  func toggleSound() {
    outputOff.toggle()
    if outputOff { cut(); packets.cut(); blocked = turn }
    send(79, Data([outputOff ? 0 : 1]))
  }
  func toggleMic() {
    guard listening || muted else { return }
    if muted {
      muted = false
      requestMic()
    } else {
      muted = true
      captureID = UUID()
      listening = false
      clearCaptureObserver()
      engine?.inputNode.removeTap(onBus: 0)
      engine?.stop()
      engine = nil
      send(77, Data([0]))
      status = "Micro coupé"
      #if os(iOS)
        MPNowPlayingInfoCenter.default().nowPlayingInfo?[MPMediaItemPropertyTitle] = "Pénélope V2 · Micro coupé"
      #endif
    }
  }
  @Published var invitation = ""
  private var generation = UUID()
  private var engine: AVAudioEngine?
  private var player: AVAudioPlayer?
  var packets = Packets()
  private var transport: Stream?
  var remote: RemoteLink?
  @Published var paired = Pair.read() != nil
  @Published var qr = ""
  @Published var verification = ""
  private var waitingForAudio: UUID?
  @MainActor func revoke() {
    stop()
    #if os(macOS)
      revokeMacAccess()
    #else
      if Pair.forget() {
        Companion.shared.chatFollow.reset()
        paired = false
        status = "Association supprimée"
      } else {
        status = "Suppression impossible dans le trousseau"
      }
    #endif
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
    #if os(iOS)
      authorizeCall { [weak self] in self?.startLink(pair) }
    #else
      guard !revoking, !LocalTrust.shared.pending else {
        status = "Révocation en attente"
        return
      }
      startLink(pair)
    #endif
  }
  private func startLink(_ pair: Pair) {
    guard !active else { return }
    let link = RemoteLink(pair)
    active = true
    remote = link
    status = "Connexion…"
    link.status = { [weak self] text in self?.status = text }
    link.error = { [weak self] text in self?.stop(text) }
    link.verification = { [weak self] code in
      guard let self, !self.paired else { return }
      self.verification = code
    }
    link.trusted = { [weak self] value in
      try value.save()
      self?.paired = true
      self?.qr = ""
    }
    #if os(macOS)
      configureMacHost(link, pair)
    #else
      configurePhoneCall(link)
    #endif
    guard self.remote === link else { return }
    link.start()
  }
  func limitReconnect() {
    let token = UUID()
    waitingForAudio = token
    DispatchQueue.main.asyncAfter(deadline: .now() + (paired ? 35 : 125)) { [weak self] in
      if self?.waitingForAudio == token { self?.stop("Mac indisponible · micro coupé") }
    }
  }
  private let sessionObservers = SessionObservers()
  private var captureObserver: NSObjectProtocol?
  private func clearCaptureObserver() {
    if let captureObserver { NotificationCenter.default.removeObserver(captureObserver) }
    captureObserver = nil
  }
  #if os(macOS)
    var bridge: MacBridge?
    var registration: Task<Void, Never>?
    var revocation: Task<Void, Never>?
    @Published var revoking = LocalTrust.shared.pending
    @Published var access = Pair.Access()
    @Published var accessError: String?
    @Published var adminEnabled = false { didSet { if !adminEnabled {remote?.expireLease()} } }
    var admin: MacSettings?
  #else
    var phoneCall = PhoneCall()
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
    #if os(iOS)
      let parts = code.trimmingCharacters(in: .whitespacesAndNewlines).split(separator: "|")
      guard parts.count == 2, Data(base64Encoded: String(parts[1]))?.count == 32 else {
        status = "Code Mac invalide"
        return
      }
      authorizeCall { [weak self] in self?.startAudio(code, phone: false) }
    #else
      startAudio(code, phone: phone)
    #endif
  }
  private func startAudio(_ code: String, phone: Bool) {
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
      guard let self, self.generation == id, !phone, !self.listening, !self.muted else { return }
      self.stop("Connexion expirée")
    }
  }
  func receive(_ data: Data) {
    do {
      guard let events = packets.feed(chunk: data) else { throw URLError(.cannotParseResponse) }
      for event in events where active {
        switch event {
        case .denied: stop("Sur le Mac, active « Autoriser la voix » puis relance l’appel.")
        case .unavailable: stop("Vérifie le daemon et les modèles vocaux sur le Mac")
        case .select: send(85, Data(thread.utf8))
        case .session(let text): session = text
        case .rate(let percent): speed = Float(percent) / 100
        case .generation(let id): turn = id; blocked = nil
        case .partial(let text): transcript = text
        case .transcript(let text): transcript = text
        case .answer(let text): answer = text
        case .generating: status = "Réflexion…"
        case .token: break
        case .fallback: fallback = true; status = "Synthèse indisponible · réponse écrite"
        case .ready:
          waitingForAudio = nil
          if !listening && !muted { requestMic() }
        case .speech:
          cut()
          transcript = ""
          fallback = false
          status = "Parole détectée"
        case .thinking: status = "Transcription…"
        case .play(let wav):
          if outputOff || blocked == turn { packets.cut() } else { try play(wav) }
        case .done: if player == nil && !fallback { status = muted ? "Micro coupé" : "À l’écoute" }
        case .failed:
          cut()
          status = "Tour en échec · réessaie"
        case .tooLong:
          cut()
          status = "Prise trop longue · 30 s maximum"
        }
      }
    } catch { stop("Réponse audio illisible") }
  }
  func cut() {
    player?.stop()
    player = nil
  }
  private func play(_ wav: Data) throws {
    let next = try AVAudioPlayer(data: wav)
    player = next
    next.enableRate = true
    next.rate = speed
    next.delegate = self
    guard next.play() else { throw URLError(.cannotDecodeContentData) }
    status = muted ? "Pénélope parle · micro coupé" : "Pénélope parle · tu peux l’interrompre"
  }
  func audioPlayerDidFinishPlaying(_ audio: AVAudioPlayer, successfully ok: Bool) {
    guard player === audio else { return }
    player = nil
    guard ok else { stop("Lecture interrompue"); return }
    var ack = turn.bigEndian
    send(65, withUnsafeBytes(of: &ack) { Data($0) })
    guard let next = packets.finished() else {
      status = muted ? "Micro coupé" : "À l’écoute"
      return
    }
    do { try play(next) } catch { stop("Lecture impossible") }
  }
  private func requestMic() {
    let id = generation
    status = "Accès au micro…"
    let result: (Bool) -> Void = { [weak self] granted in
      DispatchQueue.main.async {
        guard let self, self.generation == id, !self.listening, !self.muted else { return }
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
    try sessionObservers.begin { [weak self] in
      if self?.generation == id { self?.stop("Sortie modifiée ou audio interrompu · relance la conversation") }
    }
    let capture = UUID()
    captureID = capture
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
    let queue = DispatchQueue(label: "app.penelope.audio.convert", qos: .userInitiated)
    let slots = DispatchSemaphore(value: 4)
    let convert: @Sendable (AVAudioPCMBuffer) -> Void = { [weak self] input in
      defer { DispatchQueue.main.async { slots.signal() } }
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
          if self?.captureID == capture { self?.stop("Conversion micro impossible") }
        }
        return
      }
      let data = Data(bytes: samples[0], count: Int(output.frameLength) * 2)
      DispatchQueue.main.async { [weak self] in
        guard let self, self.generation == id, self.captureID == capture, self.listening,
          !data.isEmpty else { return }
        self.send(80, data)
      }
    }
    // Copie dans quatre emplacements préalloués. Aucun appel au convertisseur,
    // au lecteur ni au réseau sur le chemin de capture.
    guard source.commonFormat == .pcmFormatFloat32, !source.isInterleaved else {
      throw URLError(.cannotDecodeContentData)
    }
    let pool = (0..<4).compactMap { _ in AVAudioPCMBuffer(pcmFormat: source, frameCapacity: 8192) }
    guard pool.count == 4 else { throw URLError(.resourceUnavailable) }
    let cursor = TapCursor()
    mic.installTap(onBus: 0, bufferSize: 1024, format: source) { [weak self] input, _ in
      guard !cursor.failed else { return }
      guard input.frameLength <= 8192, let samples = input.floatChannelData,
        slots.wait(timeout: .now()) == .success else {
        cursor.failed = true
        DispatchQueue.main.async { [weak self] in
          if self?.captureID == capture { self?.stop("Micro saturé · relance la conversation") }
        }
        return
      }
      let copy = pool[cursor.index]
      cursor.index = (cursor.index + 1) % pool.count
      copy.frameLength = input.frameLength
      for channel in 0..<Int(source.channelCount) {
        copy.floatChannelData![channel].update(from: samples[channel], count: Int(input.frameLength))
      }
      queue.async { convert(copy) }
    }
    try graph.start()
    captureObserver = NotificationCenter.default.addObserver(
      forName: .AVAudioEngineConfigurationChange, object: graph, queue: .main
    ) { [weak self] _ in
      if self?.captureID == capture { self?.stop("Capture interrompue") }
    }
    #if os(iOS)
      if commands.isEmpty { lockControls() }
      MPNowPlayingInfoCenter.default().nowPlayingInfo?[MPMediaItemPropertyTitle] = "Pénélope V2 · Micro actif"
    #endif
    send(77, Data([1]))
    listening = true
    status = "À l’écoute"
  }
  func stop(_ reason: String = "Micro coupé") {
    generation = UUID()
    captureID = UUID()
    session = ""
    muted = false
    outputOff = false
    transcript = ""
    answer = ""
    blocked = nil
    turn = 0
    fallback = false
    #if os(macOS)
    access = Pair.Access()
    accessError = nil
    adminEnabled = false
    admin = nil
    #else
    phoneCall.cancel()
    #endif
    remote?.stop()
    remote = nil
    qr = ""
    verification = ""
    waitingForAudio = nil
    clearCaptureObserver()
    sessionObservers.end()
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

// Le tap est l'unique producteur. La file série restitue les places dans l'ordre.
private final class TapCursor: @unchecked Sendable {
  var index = 0
  var failed = false
}

struct VoiceControls: View {
  @ObservedObject var voice: Duplex
  var body: some View {
    VStack(alignment: .leading, spacing: 8) {
      Label(voice.muted ? "Micro coupé" : "Micro actif", systemImage: voice.muted ? "mic.slash" : "mic")
      Text("Fil · " + voice.thread).font(.caption).lineLimit(1)
      if !voice.transcript.isEmpty { Text(voice.transcript).textSelection(.enabled) }
      if !voice.answer.isEmpty { Text(voice.answer).foregroundStyle(.secondary).textSelection(.enabled) }
      HStack {
        Button(voice.muted ? "Activer le micro" : "Couper le micro") { voice.toggleMic() }
        Button(voice.outputOff ? "Activer le son" : "Couper le son") { voice.toggleSound() }
      }.buttonStyle(.bordered)
      Button("Interrompre la réponse") { voice.interrupt() }.buttonStyle(.bordered)
    }
  }
}

// La restitution survit au mute. Le changement de sortie doit encore couper le son.
final class SessionObservers {
  private var tokens: [NSObjectProtocol] = []
  #if os(macOS)
    private var address = AudioObjectPropertyAddress(
      mSelector: kAudioHardwarePropertyDefaultOutputDevice,
      mScope: kAudioObjectPropertyScopeGlobal, mElement: kAudioObjectPropertyElementMain)
    private var listener: AudioObjectPropertyListenerBlock?
  #endif
  func begin(_ interrupt: @escaping () -> Void) throws {
    guard tokens.isEmpty else { return }
    let center = NotificationCenter.default
    #if os(iOS)
      let session = AVAudioSession.sharedInstance()
      try session.setCategory(
        .playAndRecord, mode: .voiceChat, options: [.defaultToSpeaker, .allowBluetoothHFP])
      try session.setActive(true)
      tokens.append(center.addObserver(forName: AVAudioSession.routeChangeNotification,
        object: session, queue: .main) { note in
        guard let value = note.userInfo?[AVAudioSessionRouteChangeReasonKey] as? UInt,
          let reason = AVAudioSession.RouteChangeReason(rawValue: value),
          [.oldDeviceUnavailable, .newDeviceAvailable, .noSuitableRouteForCategory,
            .routeConfigurationChange, .override].contains(reason) else { return }
        interrupt()
      })
      let notices = [AVAudioSession.interruptionNotification,
        AVAudioSession.mediaServicesWereResetNotification, AVAudioSession.mediaServicesWereLostNotification]
    #else
      let callback: AudioObjectPropertyListenerBlock = { _, _ in interrupt() }
      guard AudioObjectAddPropertyListenerBlock(AudioObjectID(kAudioObjectSystemObject),
        &address, .main, callback) == noErr else { throw URLError(.resourceUnavailable) }
      listener = callback
      let notices = [AVCaptureDevice.wasDisconnectedNotification]
    #endif
    for name in notices {
      tokens.append(center.addObserver(forName: name, object: nil, queue: .main) { _ in interrupt() })
    }
  }
  func end() {
    tokens.forEach { NotificationCenter.default.removeObserver($0) }
    tokens.removeAll()
    #if os(macOS)
      if let listener {
        AudioObjectRemovePropertyListenerBlock(AudioObjectID(kAudioObjectSystemObject),
          &address, .main, listener)
        self.listener = nil
      }
    #endif
  }
  deinit { end() }
}
