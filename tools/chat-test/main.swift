import Foundation

let id = "ui-" + UUID().uuidString
let ask = ["op": "ask", "session": "ui-main", "id": id, "text": "privé"]
func turn(_ state: String, session: String = "ui-main") -> [String: Any] {
  ["id": id, "session": session, "result": ["state": state, "text": "Question ?\n"]]
}
var watch = ChatWatch()
precondition(watch.finish(turn("answered")) == nil)
precondition(watch.start(["op": "poll"]) == nil)
precondition(watch.start(["op": "ask", "id": id, "session": "ui-runtime-v1"]) == nil)
precondition(watch.start(ask) == id)
precondition(watch.finish(turn("started")) == nil)
precondition(watch.finish(turn("answered", session: "ui-" + UUID().uuidString)) == nil)
precondition(watch.finish(turn("answered"))?.2 == .question)
let data = try JSONEncoder().encode(watch)
precondition(!String(decoding: data, as: UTF8.self).contains("privé"))
var restored = try JSONDecoder().decode(ChatWatch.self, from: data)
precondition(restored.start(ask) == nil && restored.finish(turn("answered")) == nil)
restored.prune(now: Date().addingTimeInterval(3601))
precondition(restored.entries.isEmpty)
precondition(ChatStatus(result: ["state": "answered", "host": "mac", "approval_id": "a_id"]) == .approval)
precondition(ChatStatus(result: ["state": "answered", "text": "OK"]) == .reply)
precondition(ChatStatus(result: ["state": "uncertain"]) == .interrupted)
print("Chat notification checks passed")
