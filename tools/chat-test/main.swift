import Foundation

let id = "ui-" + UUID().uuidString
let ask = ["op": "ask", "session": "ui-main", "id": id, "text": "privé"]
func turn(_ state: String, session: String = "ui-main") -> [String: Any] {
  ["id": id, "session": session, "result": ["state": state, "text": "Question ?\n"]]
}
let answer = turn("answered")
precondition(chatStep(Data(), turns: [answer]).notices.isEmpty)
precondition(chatStep(Data(), action: ["op": "poll"]).started == nil)
precondition(chatStep(Data(), action: ["op": "ask", "id": id, "session": "ui-runtime-v1"]).started == nil)
let start = chatStep(Data(), action: ask)
precondition(start.started?.id == id && start.pending == [id])
let ignored = chatStep(start.snapshot, turns: [
  turn("started"), turn("answered", session: "ui-" + UUID().uuidString),
])
precondition(ignored.notices.isEmpty && ignored.pending == [id])
let done = chatStep(ignored.snapshot, turns: [answer, answer], alerts: true)
precondition(done.notices.count == 1 && done.notices.first?.status == "question")
precondition(done.notices.first?.sound == true && done.pending.isEmpty)
let snapshot = String(decoding: done.snapshot, as: UTF8.self)
precondition(!snapshot.contains("privé") && !snapshot.contains("Question"))
let replay = chatStep(done.snapshot, action: ask, turns: [answer])
precondition(replay.started == nil && replay.notices.isEmpty)
let retry = chatStep(done.snapshot, action: ask, now: Date().addingTimeInterval(3601))
precondition(retry.started?.id == id)
let visible = chatStep(Data(), action: ask, turns: [answer], visible: "ui-main", alerts: true)
precondition(visible.started == nil && visible.notices.first?.alert == false)
precondition(visible.notices.first?.immediate == true)
func status(_ result: [String: Any]) -> ChatStatus? {
  let packet: [String: Any] = ["id": id, "session": "ui-main", "result": result]
  return chatStep(start.snapshot, turns: [packet]).notices.first.flatMap { ChatStatus(rawValue: $0.status) }
}
precondition(status(["state": "answered", "host": "mac", "approval_id": "a_id"]) == .approval)
precondition(status(["state": "answered", "text": "OK"]) == .reply)
precondition(status(["state": "uncertain"]) == .interrupted)
print("Chat notification checks passed")

let mac = hostRoute(unpaired: false, state: "mac", control: false)
precondition(mac == .mac)
func checkAccess(_ method: String, _ route: HostRoute = .mac) -> AccessResult {
  prepareAccess(route: route, name: method, controlling: false, inCall: false,
                document: false, budget: 25000)
}
guard case .allowed(let plan) = checkAccess("ui.decide") else { fatalError("Décision refusée") }
precondition(plan.decision && plan.limited && !plan.biometricReason.isEmpty && plan.deadlineMs == 22000)
for (method, route) in [("config.set", mac), ("ui.decide", .vps), ("ui.unknown", .control)] {
  guard case .denied = checkAccess(method, route) else { fatalError("Accès inattendu") }
}

let upload = Upload(id: "photo", thread: "ui-main", size: 8, extension: "jpg")
let session = PhoneSession()
precondition(session.requiresAuth(limited: true, upload: upload))
session.authenticated(limited: true, upload: upload)
precondition(!session.requiresAuth(limited: true, upload: upload))
precondition(!session.adminActive())
session.startUpload()
precondition(session.requiresAuth(limited: true, upload: upload))
session.authenticated(limited: false, upload: nil)
precondition(session.adminActive() && session.requiresAuth(limited: true, upload: nil))
print("Accès et portée biométrique validés")

let peer = Data(repeating: 7, count: 32)
var reads = PhoneReads()
precondition(!reads.permits(method: "ui.read", peer: peer))
reads.record(method: "ui.decide", peer: peer)
precondition(reads.permits(method: "ui.read", peer: peer))
precondition(reads.permits(method: "ui.approvals", peer: peer))
for name in ["ui.decide", "ui.deposit", "ui.mcp.lookup", "ui.mcp.url", "config.get", "ui.command"] {
  precondition(!reads.permits(method: name, peer: peer))
}
reads = PhoneReads()
precondition(!reads.permits(method: "ui.read", peer: peer))
