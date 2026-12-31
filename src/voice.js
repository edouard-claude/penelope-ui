// Dialogue sur l'origine locale explicitement désignée par le CLI.
(() => {
  const el = id => document.getElementById('voice-' + id);
  const status = text => { el('status').textContent = text; };
  let ws, ctx, track, node, source, turn = 0n, epoch = 0, muted = false, off = false;
  let pending, playing, blocked, speed, backlog, bytes, ready, fallback;
  const buttons = () => {
    for (const id of ['mic','sound','cut']) el(id).disabled = !ready;
    el('end').disabled = !ws;
    el('connect').disabled = !!ws;
    el('mic').textContent = muted ? 'Activer le micro' : 'Couper le micro';
    el('sound').textContent = off ? 'Activer le son' : 'Couper le son';
  };
  function send(kind, data = new Uint8Array()) {
    if (!ws || ws.readyState !== 1) return;
    if (ws.bufferedAmount > 32000) return stop('Liaison saturée');
    data = new Uint8Array(data);
    const packet = new Uint8Array(data.byteLength + 5);
    new DataView(packet.buffer).setUint32(0, data.byteLength + 1);
    packet[4] = kind.charCodeAt(0);
    packet.set(data, 5);
    ws.send(packet);
  }
  function cut() {
    epoch++;
    if (playing) { playing.onended = null; playing.stop(); playing = null; }
    pending = Promise.resolve();
    bytes = backlog = 0;
    blocked = turn;
  }
  function silence() {
    if (track) { track.onended = null; track.stop(); track = null; }
    if (source) source.disconnect();
    if (node) { node.port.onmessage = null; node.disconnect(); node.port.close(); }
    node = source = null;
    muted = true;
  }
  function stop(reason = 'Voix · micro coupé') {
    cut(); silence(); ready = false;
    if (ws) { ws.onclose = ws.onmessage = ws.onerror = null; ws.close(); ws = null; }
    if (ctx) { ctx.close().catch(() => {}); ctx = null; }
    if (el('status')) { status(reason); buttons(); }
  }
  const route = () => { if (ws) stop('Périphérique modifié · micro coupé'); };
  const hide = () => { if (document.hidden && ws) stop(); };
  window.stopLocalVoice = () => {
    stop();
    navigator.mediaDevices?.removeEventListener('devicechange', route);
    document.removeEventListener('visibilitychange', hide);
    window.removeEventListener('pagehide', window.stopLocalVoice);
  };
  navigator.mediaDevices?.addEventListener('devicechange', route);
  document.addEventListener('visibilitychange', hide);
  const worklet = `
    class Capture extends AudioWorkletProcessor {
      constructor() {
        super(); this.block = new Int16Array(320); this.i = 0; this.credit = 8;
        this.port.onmessage = () => this.credit++;
      }
      process(inputs) {
        const data = inputs[0][0];
        if (!data) return true;
        for (let j = 0; j < data.length; j++) {
          this.block[this.i++] = Math.max(-32768, Math.min(32767, data[j]*32768));
          if (this.i === 320) {
            if (!this.credit) { this.port.postMessage(null); return false; }
            this.credit--; this.port.postMessage(this.block.buffer); this.i = 0;
          }
        }
        return true;
      }
    }
    registerProcessor('capture', Capture);
  `;
  async function mic(socket) {
    try {
      const stream = await navigator.mediaDevices.getUserMedia({audio:{
        channelCount:1,echoCancellation:true,noiseSuppression:true,autoGainControl:true
      }});
      if (ws !== socket) { stream.getTracks().forEach(t => t.stop()); return; }
      track = stream.getAudioTracks()[0];
      track.onended = () => stop('Micro indisponible');
      node = new AudioWorkletNode(ctx,'capture');
      source = ctx.createMediaStreamSource(stream);
      node.port.onmessage = ({data}) => {
        if (ws !== socket || muted) return;
        if (!data) return stop('Micro saturé');
        send('P',data); node?.port.postMessage(1);
      };
      source.connect(node); node.connect(ctx.destination);
      muted = false; ready = true; send('M',[1]); buttons();
      status(track.getSettings().echoCancellation ? 'À l’écoute' : 'À l’écoute · casque conseillé');
    } catch { if (ws === socket) stop('Micro refusé ou indisponible'); }
  }
  function play(data) {
    if (off || blocked === turn) return;
    if (++backlog > 12 || (bytes += data.byteLength) > 16777216) return stop('Lecture saturée');
    const id = epoch, generation = turn;
    pending = pending.then(async () => {
      if (id !== epoch) return;
      const audio = await ctx.decodeAudioData(data.slice().buffer);
      if (id !== epoch) return;
      const sound = ctx.createBufferSource();
      playing = sound; sound.buffer = audio; sound.playbackRate.value = speed;
      sound.connect(ctx.destination);
      status(muted ? 'Réponse vocale · micro coupé' : 'Réponse vocale · micro actif');
      await new Promise(resolve => {
        sound.onended = () => {
          if (id === epoch) {
            playing = null; backlog--; bytes -= data.byteLength;
            const ack = new ArrayBuffer(8);
            new DataView(ack).setBigUint64(0,generation); send('A',ack);
            if (!backlog) status(muted ? 'Micro coupé' : 'À l’écoute');
          }
          resolve();
        };
        sound.start();
      });
    }).catch(() => { if (id === epoch) stop('Lecture impossible'); });
  }
  function frame(data) {
    if (data[0] === 71) {
      if (data.length < 10) throw Error();
      const id = new DataView(data.buffer,data.byteOffset).getBigUint64(1);
      if (id < turn) return;
      if (id > turn && data[9] !== 83) throw Error();
      turn = id; data = data.subarray(9);
    }
    const text = () => new TextDecoder('utf-8',{fatal:true}).decode(data.subarray(1));
    switch(String.fromCharCode(data[0])) {
      case 'R': if (!ready) mic(ws); break;
      case 'I': el('session').textContent = 'Fil local · ' + text(); break;
      case 'Z': speed = Math.min(2,Math.max(.5,(data[1]*256+data[2])/100)); break;
      case 'S': cut(); blocked = null; fallback = false; el('text').textContent = ''; status('Parole détectée'); break;
      case 'T': status('Transcription…'); break;
      case 'B': status('Réflexion…'); break;
      case 'K': break;
      case 'P': case 'F': el('text').textContent = text(); break;
      case 'Y': el('answer').textContent = text(); break;
      case 'W': play(data.subarray(1)); break;
      case 'D': if (!backlog && !fallback) status(muted ? 'Micro coupé' : 'À l’écoute'); break;
      case 'H': fallback = true; status('Voix indisponible · réponse écrite'); break;
      case 'L': case 'E': cut(); status('Tour interrompu · réessaie'); break;
      default: throw Error();
    }
  }
  el('connect').onclick = async () => {
    if (ws) return;
    const code = /^(\d{1,5})-([0-9a-f]{48})$/.exec(el('key').value.trim());
    el('key').value = '';
    if (!code || !window.isSecureContext || !navigator.mediaDevices) return status('Code local ou navigateur indisponible');
    try {
      ctx = new AudioContext({sampleRate:16000});
      const socket = ws = new WebSocket('ws://127.0.0.1:' + code[1] + '/' + code[2]);
      socket.binaryType = 'arraybuffer';
      const thread = document.getElementById('local-voice').dataset.thread;
      socket.onopen = () => { if (ws === socket) send('U',new TextEncoder().encode(thread)); };
      turn = 0n; speed = 1; off = fallback = false; cut(); buttons();
      status('Connexion · micro coupé');
      let buffer = new Uint8Array();
      const url = URL.createObjectURL(new Blob([worklet],{type:'text/javascript'}));
      const setup = Promise.all([ctx.resume(),ctx.audioWorklet.addModule(url)]).finally(() => URL.revokeObjectURL(url));
      socket.onmessage = async ({data}) => {
        try {
          await setup;
          if (socket !== ws) return;
          const joined = new Uint8Array(buffer.length + data.byteLength);
          joined.set(buffer); joined.set(new Uint8Array(data),buffer.length);
          buffer = joined;
          while (buffer.length >= 4 && socket === ws) {
            const size = new DataView(buffer.buffer,buffer.byteOffset).getUint32(0);
            if (!size || size > 4300000) throw Error();
            if (buffer.length < size+4) return;
            frame(buffer.subarray(4,size+4));
            buffer = buffer.subarray(size+4);
          }
        } catch { if (socket === ws) stop('Flux local invalide'); }
      };
      socket.onclose = socket.onerror = () => stop('Déconnexion · nouveau code requis');
      setup.catch(() => { if (socket === ws) stop('Audio indisponible'); });
    } catch { stop('Connexion locale impossible'); }
  };
  el('end').onclick = () => stop();
  el('mic').onclick = () => {
    if (muted) { el('mic').disabled = true; mic(ws); }
    else { silence(); send('M',[0]); status('Micro coupé'); buttons(); }
  };
  el('sound').onclick = () => { off = !off; if (off) cut(); send('O',[off ? 0 : 1]); buttons(); };
  el('cut').onclick = () => { cut(); send('C'); status('Réponse interrompue'); };
  document.getElementById('local-voice').ontoggle = e => { if (!e.target.open) stop(); };
  window.addEventListener('pagehide',window.stopLocalVoice,{once:true});
  buttons();
})();
