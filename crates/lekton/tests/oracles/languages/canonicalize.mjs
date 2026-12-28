// Prints the SHA-256 of the canonical form of each dataset of a file, one per line, or `-`.
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import canonize from 'rdf-canonize';

const text = readFileSync(process.argv[2], 'utf8');
for (const dataset of text.split(/^#.*\n/m).filter(dataset => dataset !== '')) {
  try {
    const options = {algorithm: 'RDFC-1.0', format: 'application/n-quads', maxWorkFactor: 3, signal: AbortSignal.timeout(5000)};
    const form = await canonize.canonize(canonize.NQuads.parse(dataset), options);
    console.log(createHash('sha256').update(form).digest('hex'));
  } catch (error) {
    console.error(error.message);
    console.log('-');
  }
}
