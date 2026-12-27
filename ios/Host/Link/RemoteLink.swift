import Foundation
import Network

final class DirectOnly: NSObject, URLSessionTaskDelegate {
  func urlSession(
    _ session: URLSession, task: URLSessionTask,
    willPerformHTTPRedirection response: HTTPURLResponse, newRequest request: URLRequest,
    completionHandler: @escaping (URLRequest?) -> Void
  ) { completionHandler(nil) }
}
final class RemoteLink {
  private static let session = URLSession(
    configuration: .ephemeral, delegate: DirectOnly(), delegateQueue: nil)
  private var pair: Pair
  var decisionPair: Pair { pair }
  var verification: (String) -> Void = { _ in }
  private var pending: (candidate: Pair, code: String)?
  private var awaitingConfirmation = false
  private var expectedReceipt: Data?
  private var socket: URLSessionWebSocketTask?
  private var challenge: UUID?
  private var call: UUID?
  private var peer: Peer?
  private var credentials: [String: String] = [:]
  private var attempts = 0
  private(set) var droppedSignals = 0
  private var badStreak = 0
  private var delayedRead: DispatchWorkItem?
  private var retry: DispatchWorkItem?
  private var monitor: NWPathMonitor?
  private var route: String?
  private var connected = false
  #if os(macOS)
  var allowControl: ()->Bool = {false}
  private var leaseFile: URL {URL.applicationSupportDirectory.appending(path:"PenelopeSync/control.ready")}
  func expireLease(){
    #if !RELAY_TEST
    if mac {try? FileManager.default.removeItem(at:leaseFile)}
    #endif
  }
  private var heartbeat: DispatchWorkItem?
  private weak var heartbeatSocket: URLSessionWebSocketTask?
  private func startControl(_ ws: URLSessionWebSocketTask) {
    guard heartbeatSocket !== ws else { return }
    #if RELAY_TEST
      heartbeatStarts += 1
    #endif
    heartbeatSocket = ws
    checkControl(ws)
  }
  private func checkControl(_ ws:URLSessionWebSocketTask){
    guard active, socket === ws, mac else{return}
    ws.sendPing { [weak self,weak ws] err in
      DispatchQueue.main.async {
        guard let self, let ws, self.socket === ws else{return}
        guard err == nil else {self.reconnect();return}
        if self.allowControl() && self.pair.phone != nil{
          try? Data().write(to:self.leaseFile,options:.atomic)
        }else{ self.expireLease() }
        let work = DispatchWorkItem { [weak self, weak ws] in
          if let ws {self?.checkControl(ws)}
        }
        self.heartbeat = work
        DispatchQueue.main.asyncAfter(deadline:.now()+4, execute:work)
      }
    }
  }
  #endif
  var settings = false
  private var active = false
  private var mac: Bool { pair.owner != nil }
  private var forceRelay = false
  private var endpoint: String { "wss://" + pair.host + (pair.host == Pair.domain ? ":8443" : "") + "/v1/signal" }
  var status: (String) -> Void = { _ in }
  var trusted: (Pair) throws -> Void = { try $0.save() }
  var up: () -> Void = {}
  var down: () -> Void = {}
  var input: (Data) -> Void = { _ in }
  var error: (String) -> Void = { _ in }
  init(_ pair: Pair) { self.pair = pair }
  func start() {
    active = true
    let watch = NWPathMonitor()
    monitor = watch
    watch.pathUpdateHandler = { [weak self] path in
      guard let self, self.active else { return }
      let kind =
        path.usesInterfaceType(.wifi)
        ? "wifi" : path.usesInterfaceType(.cellular) ? "cell" : "other"
      if let previous = self.route, previous != kind, path.status == .satisfied { self.reconnect() }
      if path.status == .satisfied { self.route = kind }
    }
    watch.start(queue: .main)
    connect()
  }
  #if RELAY_TEST
    func testStart(relay: Bool) {
      forceRelay = relay
      active = true
      connect()
    }
    func simulateHandover() { reconnect() }
    func sendMalformedTestFrame() { socket?.send(.string("v1.invalid")) { _ in } }
    private(set) var heartbeatStarts = 0
  #endif
  private func connect() {
    guard active else { return }
    #if RELAY_TEST
      let url = URL(string: pair.host == "127.0.0.1" ? "ws://127.0.0.1:8787/v1/signal" : endpoint)!
    #else
      guard let url = URL(string: endpoint) else {
        error("Domaine invalide")
        return
      }
    #endif
    var request = URLRequest(url: url)
    var bearer = pair.owner ?? pair.token
    #if os(macOS) && !RELAY_TEST
      // La rotation du jeton du relais ne doit pas modifier l’identité de l’iPhone.
      if mac && pair.host == Pair.domain {
        let file = URL.applicationSupportDirectory.appending(path: "PenelopeSync/relay/admin")
        if let raw = try? String(contentsOf: file, encoding: .utf8) {
          let token = raw.trimmingCharacters(in: .whitespacesAndNewlines)
          guard token.count == 64, token.allSatisfy({ $0.isHexDigit }) else {
            error("Jeton d’administration invalide")
            return
          }
          bearer = token
        }
      }
    #endif
    request.setValue("Bearer " + bearer, forHTTPHeaderField: "Authorization")
    if mac { request.setValue(pair.token, forHTTPHeaderField: "X-Phone") }
    let ws = Self.session.webSocketTask(with: request)
    ws.maximumMessageSize = 65536
    #if RELAY_TEST
      heartbeatStarts = 0
    #endif
    socket = ws
    ws.resume()
    read(ws)
    if !mac {
      DispatchQueue.main.asyncAfter(deadline: .now() + 23) { [weak self, weak ws] in
        if let self, let ws, self.socket === ws, !self.connected, !self.awaitingConfirmation { self.reconnect() }
      }
    }
  }
  private func read(_ ws: URLSessionWebSocketTask) {
    ws.receive { [weak self, weak ws] result in
      DispatchQueue.main.async {
        guard let self, let ws, self.socket === ws else { return }
        guard case .success(let message) = result else {
          if self.mac, (ws.response as? HTTPURLResponse)?.statusCode == 401 {
            self.error("Jeton d’administration refusé")
            return
          }
          self.reconnect()
          return
        }
        do {
          guard case .string(let value) = message else { throw URLError(.cannotParseResponse) }
          try self.handle(value)
          self.badStreak = 0
        } catch {
          // Ne jamais journaliser une enveloppe ni déconnecter le Mac sur une trame invalide.
          self.droppedSignals &+= 1
          self.badStreak = min(6, self.badStreak + 1)
          let work = DispatchWorkItem { [weak self, weak ws] in
            guard let self, let ws, self.socket === ws else { return }
            self.read(ws)
          }
          self.delayedRead = work
          DispatchQueue.main.asyncAfter(
            deadline: .now() + .milliseconds(25 << self.badStreak), execute: work)
          return
        }
        if self.socket === ws { self.read(ws) }
      }
    }
  }
  private func signal(_ msg: Envelope) throws {
    let sealed = try pair.seal(msg)
    guard let ws = socket else { return }
    ws.send(.string(sealed)) { [weak self, weak ws] err in
      if err != nil {
        DispatchQueue.main.async { if let self, let ws, self.socket === ws { self.reconnect() } }
      }
    }
  }
  private func handle(_ text: String) throws {
    if text.first == "{" {
      let incoming = try JSONDecoder().decode([String: String].self, from: Data(text.utf8))
      guard incoming["user"]?.isEmpty == false, incoming["password"]?.isEmpty == false else {
        throw URLError(.badServerResponse)
      }
      credentials = incoming
      if mac {
        attempts = 0
        #if os(macOS)
        if let socket {startControl(socket)}
        #endif
        status(pair.phone == nil ? "Scanne le QR sur l’iPhone" : "iPhone associé · en attente")
      }
      return
    }
    if mac && (text == "left" || text == "join") {
      resetPeer()
      if text == "join" {
        let id = UUID()
        challenge = id
        let phase: Envelope.Phase? = pair.macPublic == nil ? nil : (pair.phone == nil ? .pair : .challenge)
        try signal(Envelope(challenge: id, phase: phase))
      } else {
        status(pair.phone == nil ? "Scanne le QR sur l’iPhone" : "iPhone associé · en attente")
      }
      return
    }
    let msg = try pair.open(text)
    if mac {
      guard msg.challenge == challenge, peer == nil, let id = msg.call else { return }
      if pair.phone == nil {
        guard msg.phase == .request, let mac = pair.macIdentity, pending == nil,
          let signer = msg.signer, msg.sdp == nil else { return }
        var candidate = pair
        candidate.phone = signer
        candidate.decisionPin = msg.decisionPin
        // Le Mac contresigne la demande exacte avant l’affichage du code.
        var comparison = Envelope(challenge: msg.challenge, call: id, phase: .compare, receipt: msg.proof)
        try comparison.sign(mac)
        let code = try comparison.comparisonCode()
        try signal(comparison)
        call = id
        pending = (candidate, code)
        verification(code)
        return
      }
      guard msg.phase == (pair.macPublic == nil ? nil : .offer),
        call == nil || call == id, let offer = msg.sdp else { return }
      if pair.macPublic == nil { _ = try msg.verified(pair.phone) }
      call = id
      negotiate(offer)
    } else if challenge == nil, msg.sdp == nil, msg.call == nil {
      let id = UUID()
      if msg.phase == .pair, let key = pair.identity {
        var request = Envelope(challenge: msg.challenge, call: id, phase: .request, decisionPin: pair.decisionPin)
        try request.sign(key)
        challenge = msg.challenge
        call = id
        awaitingConfirmation = true
        expectedReceipt = request.proof
        try signal(request)
      } else if msg.phase == (pair.macPublic == nil ? nil : .challenge) {
        challenge = msg.challenge
        call = id
        negotiate(nil)
      }
    } else if msg.challenge == challenge, msg.call == call {
      if msg.phase == .compare, awaitingConfirmation, let expectedReceipt, msg.receipt == expectedReceipt {
        self.expectedReceipt = nil
        verification(try msg.comparisonCode())
      } else if msg.phase == .accepted, awaitingConfirmation, expectedReceipt == nil {
        awaitingConfirmation = false
        verification("")
        negotiate(nil)
      } else if msg.phase == (pair.macPublic == nil ? nil : .answer), let answer = msg.sdp {
        peer?.remote(answer)
      }
    }
  }
  func confirmPairing(_ code: String) {
    guard active, let pending, code == pending.code, let challenge, let call else { return }
    self.pending = nil
    verification("")
    do { try trusted(pending.candidate) }
    catch { self.error("Échec de la sauvegarde de l’association"); return }
    pair = pending.candidate
    do { try signal(Envelope(challenge: challenge, call: call, phase: .accepted)) }
    catch { reconnect() }
  }
  private func negotiate(_ offer: String?) {
    guard let user = credentials["user"], let password = credentials["password"],
      let id = challenge, let call
    else {
      reconnect()
      return
    }
    let channel = Peer()
    channel.settings = !mac && settings
    peer = channel
    channel.local = { [weak self] sdp in
      guard let self, self.call == call else { return }
      do {
        var msg = Envelope(challenge: id, call: call, sdp: sdp)
        if self.pair.macPublic != nil { msg.phase = self.mac ? .answer : .offer }
        else if let identity = self.pair.identity { try msg.sign(identity) }
        try self.signal(msg)
      } catch { self.reconnect() }
    }
    channel.ready = { [weak self] in
      guard let self, self.call == call else { return }
      if !self.mac {
        do { try self.trusted(self.pair) } catch {
          self.error("Échec du trousseau")
          return
        }
      }
      self.settings = self.peer?.settings == true
      self.connected = true
      self.attempts = 0
      self.up()
    }
    channel.bytes = { [weak self] data in
      if let self, self.call == call, self.connected { self.input(data) }
    }
    channel.failed = { [weak self] in if let self, self.call == call { self.reconnect() } }
    channel.start(
      host: pair.host, user: user, password: password, offer: offer, forceRelay: forceRelay)
  }
  func send(_ data: Data) { if connected { peer?.send(data) } }
  func denyVoice() {
    guard mac, !settings, connected else { return }
    send(Data([0,0,0,1,86]))
  }
  private func resetPeer() {
    pending = nil
    expectedReceipt = nil
    awaitingConfirmation = false
    verification("")
    peer?.close()
    peer = nil
    challenge = nil
    call = nil
    if connected {
      connected = false
      down()
    }
  }
  private func clear() {
    #if os(macOS)
    expireLease()
    heartbeat?.cancel()
    heartbeat = nil
    heartbeatSocket = nil
    #endif
    delayedRead?.cancel()
    delayedRead = nil
    retry?.cancel()
    socket?.cancel(with: .goingAway, reason: nil)
    socket = nil
    resetPeer()
  }
  private func reconnect() {
    guard active else { return }
    clear()
    attempts += 1
    if !mac && attempts > 5 {
      error("Mac indisponible")
      return
    }
    status("Reconnexion…")
    let task = DispatchWorkItem { [weak self] in self?.connect() }
    retry = task
    DispatchQueue.main.asyncAfter(deadline: .now() + Double(min(10, attempts)), execute: task)
  }
  func stop() {
    active = false
    monitor?.cancel()
    monitor = nil
    clear()
  }
  deinit {
    monitor?.cancel()
    socket?.cancel(with: .goingAway, reason: nil)
    peer?.close()
  }
}
