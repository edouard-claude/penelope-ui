"""Exerce le moteur et le relais avec des doublures locales sans accès au micro."""
import io, json, os, pathlib, socket, subprocess, tempfile, threading, wave
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

root = pathlib.Path(__file__).resolve().parents[2]
core = pathlib.Path(os.environ.get("PENELOPE_SOURCE", root.parent / "penelope"))

class Models(BaseHTTPRequestHandler):
    def do_POST(self):
        body = self.rfile.read(int(self.headers["Content-Length"]))
        if self.path.endswith("/transcriptions"):
            assert b"RIFF" in body
            data = b'{"text":"test"}'
            mime = "application/json"
        else:
            assert self.path.endswith("/speech")
            buf = io.BytesIO()
            with wave.open(buf, "wb") as f:
                f.setparams((1, 2, 16000, 0, "NONE", ""))
                f.writeframes(bytes(640))
            data = buf.getvalue()
            mime = "audio/wav"
        self.send_response(200)
        self.send_header("Content-Type", mime)
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

def daemon(listener):
    while True:
        conn, _ = listener.accept()
        with conn:
            req = json.loads(conn.makefile("rb").readline())
            if req["method"]=="chat.voice":
                result=dict(session="s_test",local=True,quiet=False)
            else:
                assert req["method"]=="chat.stream" and req["params"]["text"] == "test"
                assert req["params"]["voice"] and req["params"]["session"]=="s_test"
                result=dict(outcome="answered", text="ok")
            conn.sendall((json.dumps(dict(jsonrpc="2.0",id=1,result=result))+"\n").encode())

with tempfile.TemporaryDirectory(dir="/tmp") as folder:
    app = pathlib.Path(folder)
    tmp = app / "profile"
    tmp.mkdir()
    http = ThreadingHTTPServer(("127.0.0.1", 0), Models)
    threading.Thread(target=http.serve_forever,daemon=True).start()
    cfg=(root/"tools/verify-runtime.sh").read_text().split("<<'TOML'\n")[1].split("\nTOML")[0]
    cfg=cfg.replace("[providers.openrouter]\nenabled = true","[providers.openrouter]\nenabled = false").replace("127.0.0.1:1/",f"127.0.0.1:{http.server_port}/")
    (tmp/".penelope-v2").write_text("2\n")
    (tmp/"companion").mkdir()
    (tmp/"companion/ui-main").write_text("s_test")
    (tmp/"config").mkdir()
    (tmp/"config/config.toml").write_text(cfg)
    (tmp/"state").mkdir()
    rpc = socket.socket(socket.AF_UNIX)
    rpc.bind(str(tmp/"state/rpc.sock"))
    rpc.listen(1)
    for _ in range(2):
        threading.Thread(target=daemon,args=(rpc,),daemon=True).start()
    (app/"penelope").symlink_to(os.environ.get("PENELOPE_TEST_BIN",core/"target/debug/penelope"))
    remote = os.environ.get("WEBRTC_TEST") == "1"
    if remote:
        import shutil
        shutil.copy2(root/"target/rtc/check",app/"check")
    else:
        subprocess.run(["./tools/native-swiftc.sh","mac/MacBridge.swift","ios/Host/Voice/Wire.swift","tools/voice-test/main.swift","-o",app/"check"],cwd=root,check=True)
    args = ["--relay"] if remote and os.environ.get("TURN_ONLY") else []
    subprocess.run([app/"check",*args],env=dict(os.environ,PENELOPE_V2_HOME=str(tmp),PENELOPE_SECRETS="file",PENELOPE_PASSPHRASE=os.urandom(32).hex()),check=True,timeout=90)
