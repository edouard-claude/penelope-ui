// Les périphériques sont factices. Le test charge le script exact de la vue.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import vm from 'node:vm';

const elements = new Map();
const field = key => document.getElementById('voice-' + key);
const document = Object.assign(new EventTarget(), {
  getElementById(key) {
    if (!elements.has(key)) elements.set(key, { dataset: { thread: 'ui-main' } });
    return elements.get(key);
  }
});
let socket, track, capture, denied, plays = 0, stopped = 0;
const sent = [];
class Socket {
  constructor() { socket = this; this.bufferedAmount = 0; this.readyState = 1; }
  close() { this.readyState = 3; }
  send(data) {
    assert.equal(new DataView(data.buffer).getUint32(0), data.length - 4);
    sent.push([String.fromCharCode(data[4]), ...data.slice(5)]);
  }
}
const devices = Object.assign(new EventTarget(), {
  async getUserMedia({audio}) {
    assert.equal(audio.echoCancellation, true);
    if (denied) throw Error();
    track = { stop() { this.stopped = true; }, getSettings() { return {echoCancellation:true}; } };
    return { getAudioTracks: () => [track], getTracks: () => [track] };
  }
});
class Context {
  audioWorklet = { async addModule() {} };
  async resume() {}
  async close() {}
  async decodeAudioData() { return {}; }
  createMediaStreamSource() { return {connect() {}, disconnect() {}}; }
  createBufferSource() {
    return {playbackRate:{}, connect(){}, start(){plays++;}, stop(){stopped++;}};
  }
}
class Worklet {
  constructor() { capture=this; this.port={close(){},postMessage(){}}; }
  connect() {}
  disconnect() {}
}
const window = Object.assign(new EventTarget(), {isSecureContext:true});
vm.runInNewContext(readFileSync(new URL('../../src/voice.js', import.meta.url),'utf8'), {
  document, window, navigator:{mediaDevices:devices}, WebSocket:Socket, AudioContext:Context,
  AudioWorkletNode:Worklet, TextEncoder, TextDecoder, URL, Blob
});
const tick = () => new Promise(resolve=>setImmediate(resolve));
async function frame(kind, gen) {
  const body = gen ? [71,0,0,0,0,0,0,0,gen,kind.charCodeAt(0)] : [kind.charCodeAt(0)];
  const data = new Uint8Array([0,0,0,body.length,...body]);
  for (const part of [data.slice(0,2),data.slice(2)]) await socket.onmessage({data:part.buffer});
  await tick();
}
async function open() {
  field('key').value = '8000-' + '0'.repeat(48);
  await field('connect').onclick();
  socket.onopen();
  assert.deepEqual(sent.at(-1),['U',...new TextEncoder().encode('ui-main')]);
  await frame('R');
}
assert.equal(track,undefined);
denied=true;
await open();
assert.equal(socket.readyState,3);
assert.match(field('status').textContent,/refusé/);
denied=false;
await open();
assert.deepEqual(sent.at(-1),['M',1]);
await frame('S',1);
await frame('W',1);
capture.port.onmessage({data:new ArrayBuffer(640)});
assert.equal(sent.at(-1)[0],'P');
assert.equal(plays,1);
await frame('S',2);
await frame('W',1);
assert.equal(stopped,1);
assert.equal(plays,1);
field('sound').onclick();
assert.deepEqual(sent.at(-1),['O',0]);
await frame('W',2);
assert.equal(plays,1);
field('cut').onclick();
assert.deepEqual(sent.at(-1),['C']);
field('mic').onclick();
assert.deepEqual(sent.at(-1),['M',0]);
assert.ok(track.stopped);
field('mic').onclick();
await tick();
track.onended();
assert.ok(track.stopped);
assert.equal(socket.readyState,3);
await open();
devices.dispatchEvent(new Event('devicechange'));
assert.ok(track.stopped);
await open();
socket.bufferedAmount=32001;
capture.port.onmessage({data:new ArrayBuffer(640)});
assert.ok(track.stopped);
assert.equal(socket.readyState,3);
await open();
socket.onclose();
assert.ok(track.stopped);
window.stopLocalVoice();
console.log('Web simulé OK · refus, capture simultanée, trames fragmentées, retard, commandes, révocation, route, saturation, déconnexion');
