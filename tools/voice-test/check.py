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
    conn, _ = listener.accept()
    with conn:
        req = json.loads(conn.makefile("rb").readline())
        assert req["params"]["text"] == "test"
        conn.sendall(b'{"jsonrpc":"2.0","id":1,"result":{"outcome":"answered","text":"ok"}}\n')

with tempfile.TemporaryDirectory(dir="/tmp") as folder:
    tmp = pathlib.Path(folder)
    http = ThreadingHTTPServer(("127.0.0.1", 0), Models)
    threading.Thread(target=http.serve_forever,daemon=True).start()
    cfg = (core/"crates/penelope-kernel/tests/fixtures/config-0.17.0.toml").read_text()
    before, local = cfg.split("[providers.local]",1)
    cfg = before+"[providers.local]"+local.replace("enabled = false","enabled = true",1).replace("127.0.0.1:8080",f"127.0.0.1:{http.server_port}")
    (tmp/"config").mkdir()
    (tmp/"config/config.toml").write_text(cfg)
    (tmp/"state").mkdir()
    rpc = socket.socket(socket.AF_UNIX)
    rpc.bind(str(tmp/"state/rpc.sock"))
    rpc.listen(1)
    for _ in range(2):
        threading.Thread(target=daemon,args=(rpc,),daemon=True).start()
    (tmp/"penelope").symlink_to(core/"target/debug/penelope")
    remote = os.environ.get("WEBRTC_TEST") == "1"
    if remote:
        import shutil
        shutil.copy2(root/"target/rtc/check",tmp/"check")
    else:
        subprocess.run(["./tools/native-swiftc.sh","mac/MacBridge.swift","ios/Host/Voice/Wire.swift","tools/voice-test/main.swift","-o",tmp/"check"],cwd=root,check=True)
    args = ["--relay"] if remote and os.environ.get("TURN_ONLY") else []
    subprocess.run([tmp/"check",*args],env=dict(os.environ,PENELOPE_HOME=folder),check=True,timeout=90)
