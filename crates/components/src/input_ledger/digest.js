// The digest of a text area's value (RFC-088 §3.2): its length in UTF-16 code units and a
// 53-bit hash of those units (cyrb53, public domain). `input_ledger.rs` computes the same
// thing over `str::encode_utf16`; `vectors.json` is checked against both, by `cargo test`
// and by `scripts/check-input-digest.sh` (node).
const omrissDigest = (v) => {
  let h1 = 0xdeadbeef, h2 = 0x41c6ce57;
  for (let i = 0; i < v.length; i++) {
    const ch = v.charCodeAt(i);
    h1 = Math.imul(h1 ^ ch, 2654435761);
    h2 = Math.imul(h2 ^ ch, 1597334677);
  }
  h1 = Math.imul(h1 ^ (h1 >>> 16), 2246822507);
  h1 ^= Math.imul(h2 ^ (h2 >>> 13), 3266489909);
  h2 = Math.imul(h2 ^ (h2 >>> 16), 2246822507);
  h2 ^= Math.imul(h1 ^ (h1 >>> 13), 3266489909);
  return v.length + ':' + (4294967296 * (2097151 & h2) + (h1 >>> 0)).toString(16);
};
