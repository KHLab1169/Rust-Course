/* The natural reading voice for Listen, run in a web worker so the page stays responsive.

   It turns text into speech with a Piper voice, entirely on this computer:
   1. piper_phonemize (espeak-ng compiled to WebAssembly) turns the text into phoneme ids;
   2. ONNX Runtime (WebAssembly) runs the voice model on those ids and returns the audio samples;
   3. the samples become a WAV file that the page plays.

   The files come from the course's local server at voicepack/, downloaded once with "Get the
   natural voice" and checked against their fingerprints (see VoicePack in courseapp.py).

   Messages in:  {type: "init"}  then  {type: "speak", id, text}
   Messages out: {type: "ready"}, {type: "audio", id, wav: ArrayBuffer}, {type: "error", id, message}
*/
"use strict";

var BASE = new URL("voicepack/", self.location.href).href;
var config = null, // the voice's .onnx.json: sample rate, espeak language, inference settings
  session = null, // the loaded voice model
  phonemizeFiles = null; // piper_phonemize's .wasm and .data, loaded once and reused for every call

async function fetchBuffer(name) {
  var r = await fetch(BASE + name);
  if (!r.ok) throw new Error(name + ": " + r.status);
  return r.arrayBuffer();
}

async function init(voice) {
  importScripts(BASE + "ort.wasm.min.js", BASE + "piper_phonemize.js");
  ort.env.wasm.wasmPaths = BASE;
  // Several threads would need the page to be "cross-origin isolated", which a plain local server
  // isn't; one thread is fast enough for reading paragraph by paragraph.
  ort.env.wasm.numThreads = 1;
  config = JSON.parse(new TextDecoder().decode(await fetchBuffer(voice + ".onnx.json")));
  session = await ort.InferenceSession.create(await fetchBuffer(voice + ".onnx"));
  phonemizeFiles = {
    wasm: await fetchBuffer("piper_phonemize.wasm"),
    data: await fetchBuffer("piper_phonemize.data"),
  };
}

// Text -> phoneme ids. piper_phonemize is a command-line program compiled to WebAssembly: each call
// starts a fresh instance (it exits after one run), fed the already-loaded files so nothing is fetched again.
function phonemize(text) {
  return new Promise(function (resolve, reject) {
    createPiperPhonemize({
      wasmBinary: phonemizeFiles.wasm,
      getPreloadedPackage: function () {
        return phonemizeFiles.data;
      },
      print: function (line) {
        try {
          resolve(JSON.parse(line).phoneme_ids);
        } catch (e) {
          reject(e);
        }
      },
      printErr: function (line) {
        reject(new Error(line));
      },
    })
      .then(function (m) {
        m.callMain([
          "-l",
          config.espeak.voice,
          "--input",
          JSON.stringify([{ text: text }]),
          "--espeak_data",
          "/espeak-ng-data",
        ]);
      })
      .catch(reject);
  });
}

async function speak(text) {
  var ids = await phonemize(text);
  var inf = config.inference || {};
  var feeds = {
    input: new ort.Tensor("int64", BigInt64Array.from(ids.map(BigInt)), [1, ids.length]),
    input_lengths: new ort.Tensor("int64", BigInt64Array.from([BigInt(ids.length)]), [1]),
    scales: new ort.Tensor(
      "float32",
      Float32Array.from([inf.noise_scale, inf.length_scale, inf.noise_w]),
      [3],
    ),
  };
  // Voices with several speakers also need to know which one; ours have one, speaker 0.
  if (config.speaker_id_map && Object.keys(config.speaker_id_map).length)
    feeds.sid = new ort.Tensor("int64", BigInt64Array.from([0n]), [1]);
  var out = await session.run(feeds);
  return wav(out.output.data, config.audio.sample_rate);
}

// Float samples in [-1, 1] -> a 16-bit mono WAV file.
function wav(samples, rate) {
  var buf = new ArrayBuffer(44 + samples.length * 2),
    v = new DataView(buf);
  function text(at, s) {
    for (var i = 0; i < s.length; i++) v.setUint8(at + i, s.charCodeAt(i));
  }
  text(0, "RIFF");
  v.setUint32(4, 36 + samples.length * 2, true);
  text(8, "WAVEfmt ");
  v.setUint32(16, 16, true); // size of the format block
  v.setUint16(20, 1, true); // PCM
  v.setUint16(22, 1, true); // mono
  v.setUint32(24, rate, true);
  v.setUint32(28, rate * 2, true); // bytes per second
  v.setUint16(32, 2, true); // bytes per sample
  v.setUint16(34, 16, true); // bits per sample
  text(36, "data");
  v.setUint32(40, samples.length * 2, true);
  for (var i = 0; i < samples.length; i++) {
    var x = Math.max(-1, Math.min(1, samples[i]));
    v.setInt16(44 + i * 2, x < 0 ? x * 0x8000 : x * 0x7fff, true);
  }
  return buf;
}

// One request at a time, in order: the page asks for the next paragraph while the current one plays.
var queue = Promise.resolve();
self.onmessage = function (e) {
  var msg = e.data;
  queue = queue.then(async function () {
    try {
      if (msg.type === "init") {
        await init(msg.voice);
        self.postMessage({ type: "ready" });
      } else if (msg.type === "speak") {
        var audio = await speak(msg.text);
        self.postMessage({ type: "audio", id: msg.id, wav: audio }, [audio]);
      }
    } catch (err) {
      self.postMessage({ type: "error", id: msg.id, message: String((err && err.message) || err) });
    }
  });
};
