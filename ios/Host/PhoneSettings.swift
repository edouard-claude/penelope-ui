import Foundation
import LocalAuthentication
import UIKit

@MainActor
final class PhoneSettings {
  private var link: RemoteLink?
  private var pending: Data?
  private var decision: (rpc: Data, blob: Data)?
  private var ready = false
  private var buffer = Data()
  private var callback: (([String:Any])->Void)?
  private var generation = UUID()
  private var auth: LAContext?
  private var transfer: Upload?
  private var session = PhoneSession()
  private var reads = PhoneReads()
  private var method = ""
  private var peer = Data()

  func forgetReads() { reads = PhoneReads() }
  private var consulting = false
  private var biometricReason = ""

  var inFlight:Bool {callback != nil}

  func close(keepReads: Bool = false) {
    if !keepReads { forgetReads() }
    generation = UUID()
    auth?.invalidate()
    auth = nil
    session = PhoneSession()
    transfer = nil
    let previous = link
    link = nil
    ready = false
    previous?.stop()
    finish(["error":"timeout"])
  }

  private func finish(_ response: [String:Any]) {
    let reply = callback
    callback = nil
    method = ""
    peer = Data()
    pending = nil
    decision = nil
    buffer = Data()
    reply?(response)
  }

  private func fail(_ reason:String) {
    finish(["error":reason])
    close()
  }

  func request(_ packet:[String:Any], plan: AccessPlan, reply:@escaping ([String:Any])->Void) {
    guard callback == nil else {reply(["error":"busy"]);return}
    guard UIApplication.shared.applicationState == .active,
      var data = try? JSONSerialization.data(withJSONObject:packet),data.count <= 262144
    else {reply(["error":"refused"]);return}
    guard let pair = Pair.read(), pair.identity != nil, pair.owner == nil else {
      reply(["error":"pair"]);return
    }
    method = packet["method"] as? String ?? ""
    peer = pair.macPublic ?? Data()
    data.append(10)
    transfer = nil
    if plan.deposit {
      guard let fields=packet["params"] as? [String:Any], let id=fields["id"] as? String,
            let thread=fields["thread"] as? String,let size=fields["size"] as? Int,
            let ext=fields["ext"] as? String else {reply(["error":"deposit"]);return}
      transfer = Upload(id: id, thread: thread, size: Int64(size), extension: ext)
      if fields["offset"] as? Int == 0 { session.startUpload() }
    }
    biometricReason = plan.biometricReason
    consulting = plan.limited
    if plan.decision && (pair.macPublic != nil || pair.decisionPin != nil) {
      guard let blob = pair.decisionBlob, pair.decisionPin != nil,
        let challenge = try? JSONSerialization.data(withJSONObject: ["method": DecisionProof.challenge])
      else { reply(["error": "pair"]); return }
      if let fields = packet["params"] as? [String: Any],
        let action = fields["action"] as? String, let id = fields["id"] as? String,
        (action + id).utf8.allSatisfy({ (33...126).contains($0) })
      {
        biometricReason += " · \(action.prefix(32)) · \(id.suffix(8))"
      }
      decision = (data, blob)
      pending = challenge + Data([10])
    } else {
      pending = data
    }
    callback = reply
    generation = UUID()
    let current = generation
    if (packet["params"] as? [String:Any])?["background"] as? Bool == true,
       !session.adminActive() { finish(["error":"auth"]); return }
    let deadline = TimeInterval(plan.deadlineMs) / 1000
    DispatchQueue.main.asyncAfter(deadline:.now() + deadline){[weak self] in
      guard let self, self.generation == current, self.callback != nil else { return }
      self.fail(self.ready ? "timeout" : "link")
    }
    if link == nil { connect(pair) }
    else if ready {authenticate()}
  }

  // On établit le canal avant de solliciter Face ID. Aucun RPC ne part avant validation.
  private func authenticate() {
    let current=generation
    Task { @MainActor in
      guard callback != nil, current == generation, ready, pending != nil, auth == nil else {return}
      // Send only a request for a nonce. The RPC stays on the phone until Face ID succeeds.
      if decision != nil {
        flush()
        return
      }
      guard UIApplication.shared.applicationState == .active,
        UIApplication.shared.isProtectedDataAvailable else { fail("auth"); return }
      let reuse = reads.permits(method: method, peer: peer)
      if !reuse && session.requiresAuth(limited: consulting, upload: transfer) {
        let context=LAContext()
        defer { context.invalidate() }
        auth=context
        let accepted = try? await context.evaluatePolicy(consulting ? .deviceOwnerAuthenticationWithBiometrics : .deviceOwnerAuthentication,
          localizedReason:consulting ? biometricReason : "Accéder aux réglages de Pénélope sur le Mac")
        guard current == generation else{return}
        auth=nil
        guard accepted == true else {fail("auth");return}
        reads.record(method: method, peer: peer)
        session.authenticated(limited: consulting, upload: transfer)
      }
      guard current == generation else{return}
      flush()
    }
  }

  private func answerChallenge(_ result: [String: Any]) {
    guard let decision, let challenge = result["challenge"] as? String,
      Data(base64Encoded: challenge)?.count == 32, UIApplication.shared.applicationState == .active
    else {
      finish(["error": result["error"] as? String ?? "refused"])
      return
    }
    self.decision = nil
    buffer = Data()
    let current = generation
    let context = LAContext()
    auth = context
    Task { @MainActor in
      defer { context.invalidate() }
      guard generation == current else { return }
      let accepted = try? await context.evaluatePolicy(
        .deviceOwnerAuthenticationWithBiometrics, localizedReason: biometricReason)
      guard generation == current else { return }
      auth = nil
      guard accepted == true, ready,
        let signed = try? DecisionProof.sign(
          rpc: decision.rpc, challenge: challenge, blob: decision.blob, context: context)
      else { fail("auth"); return }
      reads.record(method: method, peer: peer)
      pending = signed
      flush()
    }
  }

  private func connect(_ pair:Pair) {
    let remote=RemoteLink(pair)
    link=remote
    remote.settings=true
    remote.trusted={_ in }
    remote.up={ [weak self,weak remote] in
      guard let self, let remote, self.link === remote, !self.ready else{return}
      self.ready=true
      self.authenticate()
    }
    remote.down={ [weak self,weak remote] in
      guard let self,let remote,self.link === remote else{return}
      self.ready=false
      if self.callback != nil {self.fail("timeout")}
      else {self.close()}
    }
    remote.error={ [weak self,weak remote] _ in
      guard let self,let remote,self.link === remote else{return}
      self.fail("link")
    }
    remote.input={ [weak self,weak remote] data in
      guard let self,let remote,self.link === remote,self.callback != nil,self.pending == nil,self.auth == nil else{return}
      self.buffer.append(data)
      guard self.buffer.count <= 2097153 else {self.fail("timeout");return}
      guard self.buffer.last == 10 else{return}
      guard let result=try? JSONSerialization.jsonObject(with:self.buffer) as? [String:Any]
      else {self.fail("timeout");return}
      if self.decision != nil {
        self.answerChallenge(result)
      } else {
        self.finish(result)
      }
    }
    remote.start()
    DispatchQueue.main.asyncAfter(deadline: .now() + 20) { [weak self, weak remote] in
      guard let self, let remote, self.link === remote, !self.ready else { return }
      self.fail("link")
    }
  }
  private func flush(){
    guard ready,let pending,let link else{return}
    self.pending=nil
    link.send(pending)
  }
}
