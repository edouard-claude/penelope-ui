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
host.input={admin?.receive($0,allowed:phase>0)}
func send(_ method:String){
  let packet=try! JSONSerialization.data(withJSONObject:["method":method,"params":[:]])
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
  default:precondition(response["error"] as? String=="refused");print("OK · TURN, refus, statut, configuration, filtre RPC");exit(0)
  }
}
host.testStart(relay:true)
DispatchQueue.main.asyncAfter(deadline:.now()+45){exit(2)}
dispatchMain()
