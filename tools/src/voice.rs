use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::{
    env, fs,
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    os::unix::{
        fs::symlink,
        net::{UnixListener, UnixStream},
    },
    path::PathBuf,
    process::Command,
    thread,
    time::{Duration, Instant},
};

fn wave() -> Vec<u8> {
    let mut data = b"RIFF".to_vec();
    data.extend(676u32.to_le_bytes());
    data.extend(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
    data.extend(16000u32.to_le_bytes());
    data.extend(32000u32.to_le_bytes());
    data.extend(b"\x02\0\x10\0data");
    data.extend(640u32.to_le_bytes());
    data.resize(684, 0);
    data
}

fn models(mut conn: TcpStream) -> Result<()> {
    conn.set_read_timeout(Some(Duration::from_secs(5)))?;
    let mut input = BufReader::new((&conn).take(2 << 20));
    let mut header = String::new();
    while !header.ends_with("\r\n\r\n") {
        ensure!(input.read_line(&mut header)? > 0 && header.len() <= 16384);
    }
    let size: usize = header
        .lines()
        .filter_map(|l| l.split_once(':'))
        .find(|(key, _)| key.eq_ignore_ascii_case("content-length"))
        .context("Content-Length")?
        .1
        .trim()
        .parse()?;
    ensure!(size < 2 << 20 && header.starts_with("POST "));
    let mut body = vec![0; size];
    input.read_exact(&mut body)?;
    let path = header.split_whitespace().nth(1).context("route")?;
    let (mime, data) = if path.ends_with("/transcriptions") {
        ensure!(body.windows(4).any(|x| x == b"RIFF"));
        ("application/json", br#"{"text":"test"}"#.to_vec())
    } else {
        ensure!(path.ends_with("/speech"));
        ("audio/wav", wave())
    };
    write!(
        conn,
        "HTTP/1.1 200 OK\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        data.len()
    )?;
    conn.write_all(&data)?;
    Ok(())
}

fn rpc(mut conn: UnixStream) -> Result<()> {
    conn.set_read_timeout(Some(Duration::from_secs(5)))?;
    let mut line = String::new();
    BufReader::new((&conn).take(1 << 20)).read_line(&mut line)?;
    let req: Value = serde_json::from_str(&line)?;
    let result = if req["method"] == "chat.voice" {
        json!({"session":"s_test","local":true,"quiet":false})
    } else {
        let p = &req["params"];
        ensure!(
            req["method"] == "chat.stream"
                && p["text"] == "test"
                && p["voice"] == true
                && p["session"] == "s_test"
        );
        json!({"outcome":"answered","text":"ok"})
    };
    writeln!(conn, "{}", json!({"jsonrpc":"2.0","id":1,"result":result}))?;
    Ok(())
}

pub fn run() -> Result<()> {
    let temp = tempfile::tempdir_in("/tmp")?;
    let app = temp.path();
    let profile = app.join("profile");
    for dir in ["companion", "config", "state"] {
        fs::create_dir_all(profile.join(dir))?;
    }
    let http = TcpListener::bind(("127.0.0.1", 0))?;
    let socket = UnixListener::bind(profile.join("state/rpc.sock"))?;
    let cfg = include_str!("../verify-runtime.sh")
        .split_once("<<'TOML'\n")
        .context("config")?
        .1
        .split_once("\nTOML")
        .context("TOML")?
        .0
        .replace(
            "[providers.openrouter]\nenabled = true",
            "[providers.openrouter]\nenabled = false",
        )
        .replace("127.0.0.1:1/", &format!("{}/", http.local_addr()?));
    fs::write(profile.join(".penelope-v2"), "2\n")?;
    fs::write(profile.join("companion/ui-main"), "s_test")?;
    fs::write(profile.join("config/config.toml"), cfg)?;
    let core =
        env::var_os("PENELOPE_SOURCE").map_or_else(|| PathBuf::from("../penelope"), PathBuf::from);
    let bin = env::var_os("PENELOPE_TEST_BIN")
        .map_or_else(|| core.join("target/debug/penelope"), PathBuf::from);
    symlink(bin.canonicalize()?, app.join("penelope"))?;
    let check = app.join("check");
    let remote = env::var("WEBRTC_TEST").as_deref() == Ok("1");
    if remote {
        fs::copy("target/rtc/check", &check)?;
    } else {
        ensure!(
            Command::new("./tools/native-swiftc.sh")
                .args([
                    "mac/MacBridge.swift",
                    "ios/Host/Voice/Wire.swift",
                    "tools/voice-test/main.swift",
                    "-o"
                ])
                .arg(&check)
                .status()?
                .success()
        );
    }
    let mut cmd = Command::new(check);
    if remote && env::var_os("TURN_ONLY").is_some() {
        cmd.arg("--relay");
    }
    let key = Command::new("/usr/bin/openssl")
        .args(["rand", "-hex", "32"])
        .output()?;
    ensure!(key.status.success());
    let mut child = cmd
        .env("PENELOPE_V2_HOME", profile)
        .env("PENELOPE_SECRETS", "file")
        .env(
            "PENELOPE_PASSPHRASE",
            std::str::from_utf8(&key.stdout)?.trim(),
        )
        .spawn()?;
    let start = Instant::now();
    let http = thread::spawn(move || -> Result<()> {
        for conn in http.incoming() {
            models(conn?)?;
        }
        Ok(())
    });
    let rpc = thread::spawn(move || -> Result<()> {
        for conn in socket.incoming() {
            rpc(conn?)?;
        }
        Ok(())
    });
    loop {
        if let Some(status) = child.try_wait()? {
            ensure!(status.success() && !http.is_finished() && !rpc.is_finished());
            return Ok(());
        }
        if start.elapsed() > Duration::from_secs(90) || http.is_finished() || rpc.is_finished() {
            let _ = child.kill();
            child.wait()?;
            if http.is_finished() {
                http.join().map_err(|_| anyhow::anyhow!("HTTP"))??;
            }
            if rpc.is_finished() {
                rpc.join().map_err(|_| anyhow::anyhow!("RPC"))??;
            }
            bail!("Délai vocal dépassé");
        }
        thread::sleep(Duration::from_millis(30));
    }
}
