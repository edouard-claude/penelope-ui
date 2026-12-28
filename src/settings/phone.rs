use dioxus::prelude::*;
use penelope_companion::settings::phone::{UNKNOWN, decode, request};
use serde_json::Value;
pub async fn call(method: &'static str, params: Value) -> Result<Value, &'static str> {
    let mut pipe = document::eval(
        r#"
        const {request,timeout}=await dioxus.recv();
        const response=await new Promise(resolve=>{
            const pending = window.penelopeRequests ??= new Map();
            window.penelopeAdmin=(id,result)=>pending.get(id)?.(result);
            const finish = result => {
                pending.delete(request.id);
                clearTimeout(expire);
                resolve(result);
            };
            const expire=setTimeout(()=>finish({error:"timeout"}),timeout);
            pending.set(request.id, finish);
            window.webkit.messageHandlers.penelope.postMessage({admin:request,timeout});
        });
        dioxus.send(response);
    "#,
    );
    pipe.send(request(method, params)).map_err(|_| UNKNOWN)?;
    decode(method, pipe.recv().await.map_err(|_| UNKNOWN)?)
}
