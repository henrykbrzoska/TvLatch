#!/usr/bin/env node
/** Key-parity check: every locale JSON must have exactly the same keys as en. */
const fs = require('fs');
const path = require('path');

const dir = path.join(__dirname, 'src', 'i18n');
const files = fs.readdirSync(dir).filter((f) => f.endsWith('.json'));

function keys(obj, prefix = '') {
  const out = [];
  for (const k of Object.keys(obj)) {
    const f = prefix ? `${prefix}.${k}` : k;
    if (obj[k] && typeof obj[k] === 'object') out.push(...keys(obj[k], f));
    else out.push(f);
  }
  return out.sort();
}

const en = keys(JSON.parse(fs.readFileSync(path.join(dir, 'en.json'), 'utf8')));
let fail = 0;
for (const f of files) {
  if (f === 'en.json') continue;
  const raw = JSON.parse(fs.readFileSync(path.join(dir, f), 'utf8'));
  const ks = keys(raw);
  const missing = en.filter((k) => !ks.includes(k));
  const extra = ks.filter((k) => !en.includes(k));
  const empty = [];
  for (const k of ks) {
    let cur = raw;
    for (const p of k.split('.')) cur = cur[p];
    if (typeof cur === 'string' && cur.trim() === '') empty.push(k);
  }
  if (missing.length || extra.length || empty.length) {
    fail = 1;
    console.log(`FAIL ${f}: missing=${missing.length} extra=${extra.length} empty=${empty.length}`);
    for (const k of missing) console.log(`  missing: ${k}`);
    for (const k of extra) console.log(`  extra:   ${k}`);
    for (const k of empty) console.log(`  empty:   ${k}`);
  } else {
    console.log(`OK ${f}: ${ks.length} keys`);
  }
}
console.log(`en: ${en.length} keys`);
process.exit(fail);
