import { readFileSync, writeFileSync } from 'node:fs';
import { crc32, deflateSync, inflateSync } from 'node:zlib';

function chunk(type: string, data: Buffer): Buffer {
  const head = Buffer.alloc(8);
  head.writeUInt32BE(data.length, 0);
  head.write(type, 4, 'latin1');
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(crc32(Buffer.concat([head.subarray(4), data])) >>> 0, 0);
  return Buffer.concat([head, data, crc]);
}

for (const file of process.argv.slice(2)) {
  const src = readFileSync(file);
  const out: Buffer[] = [src.subarray(0, 8)];
  const idat: Buffer[] = [];
  for (let at = 8; at < src.length; ) {
    const len = src.readUInt32BE(at);
    const type = src.toString('latin1', at + 4, at + 8);
    const data = src.subarray(at + 8, at + 8 + len);
    at += 12 + len;
    if (type === 'IDAT') {
      idat.push(data);
      continue;
    }
    if (type === 'IEND') out.push(chunk('IDAT', deflateSync(inflateSync(Buffer.concat(idat)), { level: 9 })));
    out.push(chunk(type, data));
  }
  const packed = Buffer.concat(out);
  writeFileSync(file, packed);
  console.log(`${file}: ${src.length} → ${packed.length} bytes`);
}
