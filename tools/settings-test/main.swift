import Foundation
setbuf(stdout,nil)
let pair=try Pair.create("127.0.0.1", ProcessInfo.processInfo.environment["PENELOPE_ADMIN"]!)
let host=RemoteLink(pair)
let phone=RemoteLink(try Pair.scan(pair.code))
host.trusted={_ in}
phone.trusted={_ in}
var comparison = ""
host.verification = { comparison = $0 }
phone.verification = { code in
  guard !code.isEmpty else { return }
  precondition(code == comparison)
  host.confirmPairing(code)
}
phone.settings=true
var started=false
var admin:MacSettings?
var phase=0
var buffer=Data()
host.status={_ in if !started{started=true;phone.testStart(relay:true)}}
host.error={print($0);exit(1)}
phone.error=host.error
var phoneReady = false
func startExchange() {
  if phoneReady && admin != nil { send("status") }
}
host.up={precondition(host.settings);admin=MacSettings(host);startExchange()}
host.input={admin?.receive($0,allowed:(1...3).contains(phase),reads:(4...9).contains(phase),deposits:(10...12).contains(phase),decisions:phase>=14)}
func send(_ method:String,_ name:String="",_ input:String=""){
  let packet=try! JSONSerialization.data(withJSONObject:["method":method,"params":["thread":"ui-main","name":name,"input":input]])
  phone.send(packet+Data([10]))
}
let thread="ui-"+UUID().uuidString
let home = URL(fileURLWithPath: ProcessInfo.processInfo.environment["PENELOPE_HOME"]!)
precondition(FileManager.default.fileExists(atPath: home.appending(path: ".disposable-ui-test").path))
let folder = home.appending(path: "companion")
do {
  try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
  try Data("s_demo".utf8).write(to: folder.appending(path: thread))
}
let fileID=UUID().uuidString
let bytes=Data(repeating:65,count:180015)
func upload(_ offset:Int) {
  let chunk=bytes.subdata(in:offset..<min(offset+180000,bytes.count))
  let params:[String:Any]=["id":fileID,"thread":thread,"ext":"txt","size":bytes.count,"offset":offset,"data":chunk.base64EncodedString()]
  let packet=try! JSONSerialization.data(withJSONObject:["method":"ui.deposit","params":params])
  phone.send(packet+Data([10]))
}
phone.up={phoneReady=true; startExchange()}
phone.input={data in
  buffer.append(data)
  guard buffer.last==10 else{return}
  let response=try! JSONSerialization.jsonObject(with:buffer) as! [String:Any]
  buffer=Data()
  print("Étape",phase,response["error"] as? String ?? "ok")
  switch phase{
  case 0:precondition(response["error"] as? String=="denied");phase=1;send("status")
  case 1:precondition((response["result"] as? [String:Any])?["version"] != nil);phase=2;send("config.get")
  case 2:precondition((response["result"] as? [String:Any])?["voice"] != nil);phase=3;send("unsupported")
  case 3:precondition(response["error"] as? String=="denied");phase=4;send("ui.command","status")
  case 4:precondition(response["error"] as? String=="denied");phase=5;send("ui.read","mode","auto")
  case 5:precondition(response["error"] as? String=="denied");phase=6;send("ui.read","status")
  case 6:precondition((response["result"] as? [String:Any])?["version"] != nil);phase=7;send("ui.read","context")
  case 7:
    if let context=response["result"] as? [String:Any] {
      precondition(context["session"] == nil && context["text"] == nil && context["window_known"] != nil)
      print("OK · contexte réel filtré")
    } else { preconditionFailure("Le fil associé doit renvoyer son contexte") }
    phase=8;send("ui.read","mcp.connected")
  case 8:
    precondition(response["result"] is [String])
    phase=9;upload(0)
  case 9:
    precondition(response["error"] as? String=="denied")
    phase=10;send("config.get")
  case 10:
    precondition(response["error"] as? String=="denied")
    phase=11;upload(0)
  case 11:
    precondition((response["result"] as? [String:Any])?["next"] as? Int == 180000)
    phase=12;upload(180000)
  case 12:
    precondition((response["result"] as? [String:Any])?["next"] as? Int == bytes.count)
    let root = folder.appending(path: "attachments").appending(path: thread)
    let file=root.appending(path:fileID+".txt")
    let stored=try! Data(contentsOf:file)
    precondition(stored==bytes)
    try! FileManager.default.removeItem(at:file)
    try! FileManager.default.removeItem(at:root)
    phase=13;send("ui.approvals")
  case 13:
    precondition(response["error"] as? String=="denied")
    phase=14;send("config.get")
  case 14:
    precondition(response["error"] as? String=="denied")
    phase=15;send("ui.decide")
  case 15:
    precondition(response["error"] as? String=="refused")
    phase=16
    let packet=try! JSONSerialization.data(withJSONObject:["method":"ui.approvals","params":["scope":"paired"]])
    phone.send(packet+Data([10]))
  default:
    let cards=response["result"] as! [[String:Any]]
    for c in cards {
      precondition((c["thread"] as? String)?.hasPrefix("ui-")==true && c["actions"] is [String] && c["payload"]==nil)
    }
    print("OK · TURN, droits isolés, dépôt, cartes associées",cards.count);exit(0)
  }
}
host.testStart(relay:true)
DispatchQueue.main.asyncAfter(deadline:.now()+45){exit(2)}
dispatchMain()
