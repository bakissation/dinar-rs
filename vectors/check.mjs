// Runs every vector on the npm package.
//
//   node check.mjs                       the pinned release: `expect`, or the `npm` value listed for the case
//   node check.mjs <module>              another build: `expect`, listed differences included
//   node check.mjs <module> --released   a release that lacks what came after it: `expect` or the `npm` value
import { readFileSync, realpathSync } from 'node:fs';
import { resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

export const FILES = ['parse', 'arithmetic', 'allocate', 'format', 'words'];

const CENTIMES = new Set([
  'fromCentimes', 'fromDinars', 'fromString', 'add', 'subtract', 'multiply', 'multiplyRatio',
  'percentage', 'negate', 'abs', 'sum', 'allocate', 'split',
]);

// JSON has no minus zero, so it is written as text.
const number = (n) => (Object.is(n, -0) ? '-0' : n);

function call({ Dinar }, { fn, args }) {
  const amount = () => Dinar.fromCentimes(Number(args.centimes)); // "NaN" and "Infinity" are text in JSON
  switch (fn) {
    case 'fromCentimes':
      return amount();
    case 'fromDinars':
      return Dinar.fromDinars(Number(args.dinars));
    case 'fromString':
      return Dinar.fromString(args.text);
    case 'toDinars':
      return Dinar.fromDinars(Number(args.dinars)).toDinars();
    case 'multiply':
      return amount().multiply(Number(args.factor), args.rounding);
    case 'percentage':
      return amount().percentage(Number(args.percent), args.rounding);
    case 'multiplyRatio':
      return amount().multiplyRatio(args.numerator, args.denominator, args.rounding);
    case 'sum':
      return Dinar.sum(args.items.map((c) => Dinar.fromCentimes(c)));
    case 'allocate':
      return amount().allocate(args.weights.map(Number));
    case 'split':
      return amount().split(args.parts);
    case 'format':
      return ('text' in args ? Dinar.fromString(args.text) : amount())
        .format({ locale: args.locale, symbol: args.symbol, group: args.group });
    case 'inWords':
      return amount().inWords({ locale: args.locale });
    case 'toString':
      return String(amount());
    case 'toJSON':
      return JSON.stringify(amount());
    case 'negate':
    case 'abs':
    case 'isZero':
    case 'isPositive':
    case 'isNegative':
      return amount()[fn]();
    default: // add, subtract, compare, equals, greaterThan, ...
      return amount()[fn](Dinar.fromCentimes(args.other));
  }
}

/** What a build of the npm package answers, in the form of `expect`. */
export function answer(npm, vector) {
  if (['multiplyRatio', 'inWords'].includes(vector.fn) && !(vector.fn in npm.Dinar.prototype)) {
    return { missing: vector.fn };
  }
  let result;
  try {
    result = call(npm, vector);
  } catch (error) {
    if (!(error instanceof npm.MoneyError)) throw error;
    return { error: error.code };
  }
  if (Array.isArray(result)) return { centimes: result.map((d) => number(d.centimes)) };
  if (CENTIMES.has(vector.fn)) return { centimes: number(result.centimes) };
  return { value: result };
}

export const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);

async function main(path, isReleased) {
  const npm = await import(path ? pathToFileURL(resolve(path)).href : '@bakissation/dinar');
  const faults = [];
  let listed = 0;
  for (const file of FILES) {
    const { cases, npm_only } = JSON.parse(readFileSync(new URL(`${file}.json`, import.meta.url), 'utf8'));
    for (const vector of [...cases, ...(npm_only ?? [])]) {
      const got = answer(npm, vector);
      const known = !path && 'npm' in vector;
      if (known) listed += 1;
      if (known && same(got, vector.expect)) {
        faults.push(`${file}: a listed difference is gone: ${JSON.stringify(vector)}`);
      } else if (!same(got, known ? vector.npm : vector.expect) && !(isReleased && same(got, vector.npm))) {
        faults.push(`${file}: got ${JSON.stringify(got)} for ${JSON.stringify(vector)}`);
      }
    }
    console.log(`${file}: ${cases.length} cases${npm_only ? `, ${npm_only.length} for the npm package only` : ''}`);
  }
  for (const fault of faults) console.error(fault);
  console.log(`${listed} listed differences, ${faults.length} faults`);
  process.exitCode = faults.length === 0 ? 0 : 1;
}

if (process.argv[1] && realpathSync(process.argv[1]) === fileURLToPath(import.meta.url)) {
  await main(process.argv[2], process.argv[3] === '--released');
}
