// Unelte comune paginilor TURNIR: SHA-256 în JavaScript curat (paginile servite prin
// HTTP în rețeaua locală nu au acces la crypto.subtle) și amprentele folosite la
// tragerea la sorți, la licitația de handicap și la predicții.
(function () {
  "use strict";
  const K = [], H0 = [];
  (function () {
    const frac = x => ((x - Math.floor(x)) * 4294967296) | 0;
    for (let n = 2, i = 0; i < 64; n++) {
      let prime = true;
      for (let d = 2; d * d <= n; d++) if (n % d === 0) { prime = false; break; }
      if (!prime) continue;
      if (i < 8) H0.push(frac(Math.sqrt(n)));
      K.push(frac(Math.cbrt(n)));
      i++;
    }
  })();
  function sha256(text) {
    const src = new TextEncoder().encode(text), n = src.length;
    const len = ((n + 9 + 63) >> 6) << 6, m = new Uint8Array(len);
    m.set(src); m[n] = 0x80;
    const dv = new DataView(m.buffer);
    dv.setUint32(len - 8, Math.floor(n / 0x20000000)); dv.setUint32(len - 4, (n << 3) >>> 0);
    const h = H0.slice(), w = new Int32Array(64), r = (x, k) => (x >>> k) | (x << (32 - k));
    for (let o = 0; o < len; o += 64) {
      for (let i = 0; i < 16; i++) w[i] = dv.getInt32(o + i * 4);
      for (let i = 16; i < 64; i++) {
        const a = w[i - 15], b = w[i - 2];
        w[i] = (w[i - 16] + (r(a, 7) ^ r(a, 18) ^ (a >>> 3)) + w[i - 7] + (r(b, 17) ^ r(b, 19) ^ (b >>> 10))) | 0;
      }
      let [a, b, c, d, e, f, g, hh] = h;
      for (let i = 0; i < 64; i++) {
        const t1 = (hh + (r(e, 6) ^ r(e, 11) ^ r(e, 25)) + ((e & f) ^ (~e & g)) + K[i] + w[i]) | 0;
        const t2 = ((r(a, 2) ^ r(a, 13) ^ r(a, 22)) + ((a & b) ^ (a & c) ^ (b & c))) | 0;
        hh = g; g = f; f = e; e = (d + t1) | 0; d = c; c = b; b = a; a = (t1 + t2) | 0;
      }
      h[0] = (h[0] + a) | 0; h[1] = (h[1] + b) | 0; h[2] = (h[2] + c) | 0; h[3] = (h[3] + d) | 0;
      h[4] = (h[4] + e) | 0; h[5] = (h[5] + f) | 0; h[6] = (h[6] + g) | 0; h[7] = (h[7] + hh) | 0;
    }
    return h.map(x => (x >>> 0).toString(16).padStart(8, "0")).join("");
  }
  // Un cuvânt secret la întâmplare, ținut minte de acest telefon sub cheia dată.
  function secret(key) {
    let v = null;
    try { v = localStorage.getItem(key); } catch (e) {}
    if (!v) {
      const b = new Uint8Array(16); crypto.getRandomValues(b);
      v = Array.from(b, x => x.toString(16).padStart(2, "0")).join("");
      try { localStorage.setItem(key, v); } catch (e) {}
    }
    return v;
  }
  window.turnirLib = {
    sha256, secret,
    draw: (name, nonce) => sha256("TRAGERE\n" + name + "\n" + nonce),
    bid: (bid, nonce) => sha256("LICITATIE\n" + bid + "\n" + nonce),
    prediction: (mid, pick, prob, nonce) => sha256("PRONOSTIC\n" + mid + "\n" + pick + "\n" + prob + "\n" + nonce),
  };
})();
