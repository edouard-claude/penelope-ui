import Foundation
import LocalAuthentication
import UIKit

@MainActor
final class PhoneSettings {
  private var link: RemoteLink?
  private var pending: Data?
  private var ready = false
  private var buffer = Data()
  private var callback: (([String:Any])->Void)?
  private var generation = UUID()
  private var auth: LAContext?
  private var transfer: String?
  private var approvedTransfer: String?
  private var consulting = false
  private var biometricReason = ""
  private var authorizedUntil = Date.distantPast

  var inFlight:Bool {callback != nil}

  func close() {
    generation = UUID()
    auth?.invalidate()
    auth = nil
    approvedTransfer = nil
    authorizedUntil = .distantPast
    let previous = link
    link = nil
    ready = false
    previous?.stop()
    finish(["error":"timeout"])
  }

  private func finish(_ response: [String:Any]) {
    let reply = callback
    callback = nil
    pending = nil
    buffer = Data()
    reply?(response)
  }

  private func fail(_ reason:String) {
    finish(["error":reason])
    close()
  }

  func request(_ packet:[String:Any], reply:@escaping ([String:Any])->Void) {
    guard callback == nil else {reply(["error":"busy"]);return}
    guard UIApplication.shared.applicationState == .active,
      var data = try? JSONSerialization.data(withJSONObject:packet),data.count <= 262144
    else {reply(["error":"refused"]);return}
    guard let pair = Pair.read(), pair.identity != nil, pair.owner == nil else {
      reply(["error":"pair"]);return
    }
    data.append(10)
    transfer = nil
    if packet["method"] as? String == "ui.deposit" {
      guard let fields=packet["params"] as? [String:Any], let id=fields["id"] as? String,
            let thread=fields["thread"] as? String,let size=fields["size"] as? Int,
            let ext=fields["ext"] as? String else {reply(["error":"deposit"]);return}
      transfer = [id,thread,String(size),ext].joined(separator:"|")
      if fields["offset"] as? Int == 0 {approvedTransfer=nil}
    }
    switch packet["method"] as? String {
    case "ui.read": biometricReason="Consulter Pénélope sur le Mac"
    case "ui.approvals": biometricReason="Consulter les demandes de ce fil sur le Mac"
    case "ui.decide": biometricReason="Confirmer cette décision sur le Mac"
    case "ui.mcp.lookup": biometricReason="Analyser cette adresse MCP depuis le Mac"
    case "ui.mcp.url": biometricReason="Ajouter ce serveur MCP HTTPS au Mac"
    case "ui.deposit": biometricReason="Joindre ce fichier sur ton Mac"
    default: biometricReason=""
    }
    consulting = !biometricReason.isEmpty
    pending = data
    callback = reply
    generation = UUID()
    let current = generation
    if (packet["params"] as? [String:Any])?["background"] as? Bool == true,
       Date() >= authorizedUntil { finish(["error":"auth"]); return }
    let document = (packet["params"] as? [String:Any])?["name"] as? String == "mien"
    DispatchQueue.main.asyncAfter(deadline:.now() + (document ? 770 : 22)){[weak self] in
      guard let self, self.generation == current, self.callback != nil else { return }
      self.fail(self.pending == nil ? "timeout":"offline")
    }
    if link == nil { connect(pair) }
    else if ready {authenticate()}
  }

  // On établit le canal avant de solliciter Face ID. Aucun RPC ne part avant validation.
  private func authenticate() {
    let current=generation
    Task { @MainActor in
      guard callback != nil, current == generation, ready, pending != nil, auth == nil else {return}
      if transfer != nil ? approvedTransfer != transfer : (consulting || Date() >= authorizedUntil) {
        let context=LAContext()
        auth=context
        let accepted = try? await context.evaluatePolicy(consulting ? .deviceOwnerAuthenticationWithBiometrics : .deviceOwnerAuthentication,
          localizedReason:consulting ? biometricReason : "Accéder aux réglages de Pénélope sur le Mac")
        guard current == generation else{return}
        auth=nil
        guard accepted == true else {fail("auth");return}
        approvedTransfer=transfer
        if !consulting {authorizedUntil=Date().addingTimeInterval(180)}
      }
      guard current == generation else{return}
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
      self.fail("offline")
    }
    remote.input={ [weak self,weak remote] data in
      guard let self,let remote,self.link === remote,self.callback != nil,self.pending == nil else{return}
      self.buffer.append(data)
      guard self.buffer.count <= 2097153 else {self.fail("timeout");return}
      guard self.buffer.last == 10 else{return}
      guard let result=try? JSONSerialization.jsonObject(with:self.buffer) as? [String:Any]
      else {self.fail("timeout");return}
      self.finish(result)
    }
    remote.start()
    DispatchQueue.main.asyncAfter(deadline:.now()+10){[weak self,weak remote] in
      guard let self,let remote,self.link === remote,!self.ready else{return}
      self.fail("offline")
    }
  }
  private func flush(){
    guard ready,let pending,let link else{return}
    self.pending=nil
    link.send(pending)
  }
}
