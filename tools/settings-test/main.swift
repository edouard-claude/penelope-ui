import Foundation
let pair=try Pair.create("127.0.0.1", ProcessInfo.processInfo.environment["PENELOPE_ADMIN"]!)
let host=RemoteLink(pair)
let phone=RemoteLink(try Pair.scan(pair.code))
host.trusted={_ in}
phone.trusted={_ in}
phone.settings=true
var started=false
var admin:MacSettings?
var phase=0
var buffer=Data()
host.status={_ in if !started{started=true;phone.testStart(relay:true)}}
host.error={print($0);exit(1)}
phone.error=host.error
host.up={precondition(host.settings);admin=MacSettings(host)}
host.input={admin?.receive($0,allowed:(1...3).contains(phase),reads:phase>=4)}
func send(_ method:String,_ name:String="",_ input:String=""){
  let packet=try! JSONSerialization.data(withJSONObject:["method":method,"params":["thread":"ui-main","name":name,"input":input]])
  phone.send(packet+Data([10]))
}
phone.up={send("status")}
phone.input={data in
  buffer.append(data)
  guard buffer.last==10 else{return}
  let response=try! JSONSerialization.jsonObject(with:buffer) as! [String:Any]
  buffer=Data()
  switch phase{
  case 0:precondition(response["error"] as? String=="denied");phase=1;send("status")
  case 1:precondition((response["result"] as? [String:Any])?["version"] != nil);phase=2;send("config.get")
  case 2:precondition((response["result"] as? [String:Any])?["voice"] != nil);phase=3;send("unsupported")
  case 3:precondition(response["error"] as? String=="refused");phase=4;send("ui.command","status")
  case 4:precondition(response["error"] as? String=="denied");phase=5;send("ui.read","mode","auto")
  case 5:precondition(response["error"] as? String=="refused");phase=6;send("ui.read","status")
  case 6:precondition((response["result"] as? [String:Any])?["version"] != nil);phase=7;send("ui.read","context")
  default:
    if let context=response["result"] as? [String:Any] {
      precondition(context["session"] == nil && context["text"] == nil && context["window_known"] != nil)
      print("OK · contexte réel filtré")
    } else { precondition(response["error"] as? String == "noSession") }
    print("OK · TURN, refus, statut, configuration, lecture seule");exit(0)
  }
}
host.testStart(relay:true)
DispatchQueue.main.asyncAfter(deadline:.now()+45){exit(2)}
dispatchMain()
