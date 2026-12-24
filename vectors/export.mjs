// Writes the vector files from the cases below. Run it after a change here: node export.mjs
//
// Every `expect` is written by hand. The ones of the arithmetic are checked against integer arithmetic
// (BigInt) and the ones of the format against Intl on the decimal text, before a file is written.
// Where the npm package answers something else, its answer is recorded in `npm`.
import { writeFileSync } from 'node:fs';
import * as npm from '@bakissation/dinar';
import { answer, same } from './check.mjs';

const MAX = Number.MAX_SAFE_INTEGER;
const PARSE_ERROR = { error: 'PARSE_ERROR' };
const INVALID_INPUT = { error: 'INVALID_INPUT' };
const OVERFLOW = { error: 'OVERFLOW' };
const centimes = (value) => ({ centimes: value });
const expected = (value) => (typeof value === 'object' && !Array.isArray(value) ? value : centimes(value));

const parse = (text, value) => ({ fn: 'fromString', args: { text }, expect: expected(value) });
const multiply = (c, factor, rounding, value) =>
  ({ fn: 'multiply', args: { centimes: c, factor, rounding }, expect: expected(value) });
const percentage = (c, percent, rounding, value) =>
  ({ fn: 'percentage', args: { centimes: c, percent, rounding }, expect: expected(value) });
const ratio = (c, numerator, denominator, rounding, value) =>
  ({ fn: 'multiplyRatio', args: { centimes: c, numerator, denominator, rounding }, expect: expected(value) });
const pair = (fn, c, other, value) =>
  ({ fn, args: { centimes: c, other }, expect: ['add', 'subtract'].includes(fn) ? expected(value) : { value } });
const single = (fn, c, value) =>
  ({ fn, args: { centimes: c }, expect: typeof value === 'number' ? centimes(value) : { value } });
const sum = (items, value) => ({ fn: 'sum', args: { items }, expect: expected(value) });
const allocate = (c, weights, value) => ({ fn: 'allocate', args: { centimes: c, weights }, expect: expected(value) });
const split = (c, parts, value) => ({ fn: 'split', args: { centimes: c, parts }, expect: expected(value) });
const format = (args, value) => ({ fn: 'format', args, expect: { value } });
const words = (text, locale, value) =>
  ({ fn: 'inWords', args: { centimes: Number(text.replace('.', '')), locale }, expect: { value } });
const both = (text, fr, ar) => [words(text, 'fr', fr), words(text, 'ar', ar)];
/** An amount of the Journal officiel, whose texts give whole dinars and say no centime. */
const official = (dinars, ar, source) => ({ ...words(`${dinars}.00`, 'ar', `${ar} وصفر سنتيم`), source });

const NARROW = '\u202f';
const NBSP = '\u00a0';
const LRM = '\u200e';

const files = {
  parse: {
    cases: [
      // The tests of the npm package.
      parse('5000', 500000),
      parse('806.5', 80650),
      parse('806.50', 80650),
      parse('0.99', 99),
      parse('.5', 50),
      parse('806,5', 80650),
      parse('1 234,56', 123456),
      parse(`1${NBSP}234,56`, 123456),
      parse('1.234,56', 123456),
      parse('1,234.56', 123456),
      parse('5000 DA', 500000),
      parse('5000 DZD', 500000),
      parse('806,5 دج', 80650),
      parse('٨٠٦٫٥', 80650),
      parse('٥٠٠٠', 500000),
      parse('-806,5', -80650),
      parse('+5000', 500000),
      parse('806.555', 80656),
      parse('806.554', 80655),
      parse('', PARSE_ERROR),
      parse('   ', PARSE_ERROR),
      parse('abc', PARSE_ERROR),
      parse('1.2.x', PARSE_ERROR),
      parse('9'.repeat(20), OVERFLOW),
      // The last separator is the decimal one, whatever it looks like.
      parse('1.234', 123),
      parse('24.000', 2400),
      // The comma of an Arabic keyboard.
      parse('1234،56', 123456),
      parse('١٢٣٤،٥', 123450),
      parse('1،234،56', 123456),
      parse('1.234،56', 123456),
      parse('،5', 50),
      parse('،', PARSE_ERROR),
      parse('1.234،567.89', PARSE_ERROR),
      parse('1,234', 123),
      parse('1,2,3', 1230),
      parse('12.3.4', 12340),
      parse('1,234,567', 123457),
      parse('1.234.567', 123457),
      parse('1.234.567,89', 123456789),
      parse('1,234,567.89', 123456789),
      parse('5.', 500),
      parse('5,', 500),
      parse('00012', 1200),
      // Rounding, on the magnitude.
      parse('0,005', 1),
      parse('0,0049', 0),
      parse('-0,005', -1),
      parse('-806.555', -80656),
      // Spaces, digits and separators of other scripts.
      parse(' 5000 ', 500000),
      parse('5 000 000', 500000000),
      parse(`1${NARROW}234,56`, 123456),
      parse('1\u2009234,56', 123456),
      parse('\ufeff5000', 500000),
      parse('5000\u0085', PARSE_ERROR),
      parse('۱۲۳٫۴۵', 12345),
      parse('١٬٢٣٤٫٥٦', 123456),
      parse('１２', PARSE_ERROR),
      // Currency words at either end.
      parse('DA 5000', 500000),
      parse('-DA 5000', -500000),
      parse('DA -5000', -500000),
      parse('5000 dinars', 500000),
      parse('1 Dinar', 100),
      parse('5000 دينار', 500000),
      parse('5000 dzd', 500000),
      parse('dinarsdinars5', 500),
      parse('DA', PARSE_ERROR),
      parse('10 euros', PARSE_ERROR),
      // Not amounts.
      parse('1e3', PARSE_ERROR),
      parse('+-5', PARSE_ERROR),
      parse('5-', PARSE_ERROR),
      parse('\u22125', PARSE_ERROR),
      parse('NaN', PARSE_ERROR),
      // The bound.
      parse('90071992547409.91', MAX),
      parse('-90071992547409.91', -MAX),
      parse('90071992547409.92', OVERFLOW),
      parse('90071992547409.915', OVERFLOW),
      parse('-90071992547409.92', OVERFLOW),
      // Read otherwise by the npm package: a separator alone, a currency word inside the digits,
      // both separators used as thousands, its own Arabic output, minus zero.
      parse('.', PARSE_ERROR),
      parse(',', PARSE_ERROR),
      parse('-.', PARSE_ERROR),
      parse('. DA', PARSE_ERROR),
      parse('12da34', PARSE_ERROR),
      parse('5 DA 6', PARSE_ERROR),
      parse('1,234.567,89', PARSE_ERROR),
      parse('1.234,567.89', PARSE_ERROR),
      parse(`${LRM}-1.234,56${NBSP}دج`, -123456),
      parse('\u200f5000', 500000),
      parse('\u061c5000', 500000),
      parse('-0', 0),
      parse('-0,00 DA', 0),
      parse('-0,004', 0),
    ],
  },
  arithmetic: {
    cases: [
      // The tests of the npm package.
      single('fromCentimes', 80650, 80650),
      { fn: 'fromDinars', args: { dinars: '5000' }, expect: centimes(500000) },
      pair('add', 10, 20, 30),
      { fn: 'toJSON', args: { centimes: 80650 }, expect: { value: '80650' } },
      pair('add', 10000, 5000, 15000),
      pair('subtract', 10000, 15000, -5000),
      multiply(100, '0.125', 'half-up', 13),
      multiply(-100, '0.125', 'half-up', -13),
      multiply(100, '0.125', 'floor', 12),
      multiply(100, '0.125', 'ceil', 13),
      multiply(100, '0.125', 'half-even', 12),
      multiply(100, '0.375', 'half-even', 38),
      percentage(100000, '19', 'half-up', 19000),
      percentage(100000, '9', 'half-up', 9000),
      single('negate', -500, 500),
      single('abs', -500, 500),
      sum([100, 200, 300], 600),
      sum([], 0),
      sum([34, 33, 33], 100),
      pair('compare', 100, 200, -1),
      pair('compare', 200, 100, 1),
      pair('compare', 100, 100, 0),
      pair('lessThan', 100, 200, true),
      pair('greaterThan', 200, 100, true),
      pair('lessThanOrEqual', 100, 100, true),
      pair('greaterThanOrEqual', 100, 100, true),
      pair('equals', 100, 100, true),
      single('isPositive', 1, true),
      single('isNegative', -1, true),
      single('isZero', 0, true),
      // The other side of each.
      pair('lessThan', 100, 100, false),
      pair('greaterThan', 100, 100, false),
      pair('lessThanOrEqual', 200, 100, false),
      pair('greaterThanOrEqual', 100, 200, false),
      pair('equals', 100, -100, false),
      pair('compare', -100, 100, -1),
      single('isPositive', 0, false),
      single('isNegative', 0, false),
      single('isZero', -1, false),
      single('abs', 500, 500),
      single('negate', 500, -500),
      { fn: 'toJSON', args: { centimes: -5 }, expect: { value: '-5' } },
      // Negative amounts in the four modes.
      multiply(-100, '0.125', 'floor', -13),
      multiply(-100, '0.125', 'ceil', -12),
      multiply(-100, '0.125', 'half-even', -12),
      multiply(-100, '0.375', 'half-even', -38),
      multiply(100, '-0.125', 'half-up', -13),
      multiply(-100, '-0.125', 'half-up', 13),
      multiply(80650, '0', 'half-up', 0),
      percentage(-100000, '19', 'half-up', -19000),
      percentage(100000, '0', 'half-up', 0),
      percentage(100000, '250', 'half-up', 250000),
      // The bound.
      single('fromCentimes', MAX, MAX),
      single('fromCentimes', -MAX, -MAX),
      { fn: 'fromCentimes', args: { centimes: MAX + 1 }, expect: OVERFLOW },
      { fn: 'fromCentimes', args: { centimes: -MAX - 1 }, expect: OVERFLOW },
      { fn: 'fromDinars', args: { dinars: '90071992547409' }, expect: centimes(9007199254740900) },
      { fn: 'fromDinars', args: { dinars: '-7' }, expect: centimes(-700) },
      { fn: 'fromDinars', args: { dinars: '90071992547410' }, expect: OVERFLOW },
      pair('add', MAX - 1, 1, MAX),
      pair('add', MAX, 1, OVERFLOW),
      pair('subtract', -MAX, 1, OVERFLOW),
      multiply(MAX, '1', 'half-up', MAX),
      multiply(MAX, '2', 'half-up', OVERFLOW),
      multiply(1, '10000000000000000000000000000', 'half-up', OVERFLOW),
      percentage(MAX, '100', 'half-up', MAX),
      sum([MAX, 1], OVERFLOW),
      // Floats lose the centime.
      percentage(50, '29', 'half-up', 15),
      percentage(-50, '29', 'half-up', -15),
      percentage(50, '29', 'half-even', 14),
      percentage(50, '29', 'floor', 14),
      percentage(50, '29', 'ceil', 15),
      percentage(100, '29', 'floor', 29),
      percentage(90, '35', 'half-up', 32),
      percentage(1310730, '35', 'half-up', 458756),
      percentage(400, '25.875', 'half-up', 104),
      multiply(100, '1.005', 'half-up', 101),
      multiply(50, '1.15', 'half-up', 58),
      multiply(100, '1.1', 'ceil', 110),
      multiply(-100, '1.1', 'floor', -110),
      multiply(MAX, '0.3333333333333333', 'half-up', 3002399751580330),
      multiply(MAX, '0.9999999999999999', 'floor', MAX - 1),
      multiply(MAX, '0.0000000000000000000000000001', 'ceil', 1),
      // A total within the bound, over it on the way.
      sum([MAX, 1, -1], MAX),
      // Minus zero.
      single('negate', 0, 0),
      multiply(0, '-1', 'half-up', 0),
      multiply(-1, '0.1', 'half-up', 0),
      multiply(-1, '0.1', 'ceil', 0),
      // Ratios that no decimal holds.
      ratio(100, 1, 3, 'half-up', 33),
      ratio(100, 2, 3, 'half-up', 67),
      ratio(1, 1, 2, 'half-up', 1),
      ratio(-1, 1, 2, 'half-up', -1),
      ratio(1, 1, 2, 'half-even', 0),
      ratio(3, 1, 2, 'half-even', 2),
      ratio(5, 1, 2, 'half-even', 2),
      ratio(-1, 1, 2, 'half-even', 0),
      ratio(1, 1, 2, 'floor', 0),
      ratio(-1, 1, 2, 'floor', -1),
      ratio(1, 1, 2, 'ceil', 1),
      ratio(-1, 1, 2, 'ceil', 0),
      ratio(1, -1, 2, 'half-up', -1),
      ratio(1, 1, -2, 'half-up', -1),
      ratio(1, -1, -2, 'half-up', 1),
      ratio(12000, 100, 119, 'half-up', 10084),
      ratio(999999999999994, 100, 119, 'half-up', 840336134453776),
      ratio(100000, 137, 51, 'half-up', 268627),
      ratio(100000, 93, 61, 'half-up', 152459),
      ratio(MAX, MAX, MAX, 'half-up', MAX),
      ratio(MAX, 2, 1, 'half-up', OVERFLOW),
      ratio(100, 0, 5, 'half-up', 0),
      ratio(100, 1, 0, 'half-up', INVALID_INPUT),
      ratio(0, 1, 0, 'half-up', INVALID_INPUT),
    ],
    // No twin in Rust: an i64 is always finite and whole, and there is no float to build from or go to.
    npm_only: [
      { fn: 'fromCentimes', args: { centimes: 1.5 }, expect: { error: 'NOT_INTEGER' } },
      { fn: 'fromCentimes', args: { centimes: 'NaN' }, expect: { error: 'NOT_FINITE' } },
      { fn: 'fromCentimes', args: { centimes: 'Infinity' }, expect: { error: 'NOT_FINITE' } },
      { fn: 'fromDinars', args: { dinars: 'NaN' }, expect: { error: 'NOT_FINITE' } },
      { fn: 'fromDinars', args: { dinars: '806.5' }, expect: centimes(80650) },
      { fn: 'fromDinars', args: { dinars: '0.1' }, expect: centimes(10) },
      { fn: 'fromDinars', args: { dinars: '0.2' }, expect: centimes(20) },
      { fn: 'fromDinars', args: { dinars: '1e-7' }, expect: centimes(0) },
      { fn: 'fromDinars', args: { dinars: '1e21' }, expect: OVERFLOW },
      { fn: 'toDinars', args: { dinars: '806.5' }, expect: { value: 806.5 } },
      multiply(100, 'NaN', 'half-up', INVALID_INPUT),
    ],
  },
  allocate: {
    cases: [
      // The tests of the npm package.
      allocate(100, ['1', '1', '1'], [34, 33, 33]),
      allocate(1000, ['1', '3'], [250, 750]),
      allocate(-100, ['1', '1', '1'], [-34, -33, -33]),
      allocate(100, [], INVALID_INPUT),
      allocate(100, ['0', '0'], INVALID_INPUT),
      allocate(100, ['-1', '2'], INVALID_INPUT),
      split(100, 3, [34, 33, 33]),
      split(100, 1, [100]),
      split(100, 0, INVALID_INPUT),
      // A leftover centime goes to the first shares, a zero weight included.
      allocate(1, ['0', '1', '1'], [1, 0, 0]),
      allocate(5, ['1', '1', '1'], [2, 2, 1]),
      allocate(100, ['0', '1'], [0, 100]),
      allocate(100, ['5'], [100]),
      allocate(0, ['1', '2'], [0, 0]),
      allocate(100, ['0.5', '0.5'], [50, 50]),
      allocate(100, ['0.10', '0.3'], [25, 75]),
      allocate(1000, ['3', '1'], [750, 250]),
      split(-100, 3, [-34, -33, -33]),
      split(2, 3, [1, 1, 0]),
      split(0, 2, [0, 0]),
      split(MAX, 2, [4503599627370496, 4503599627370495]),
      // Floats give a share its centime too late, or to another one.
      allocate(6, ['1.1', '2.2', '3.3'], [1, 2, 3]),
      allocate(2, ['0.1', '0.2', '0.3'], [1, 0, 1]),
      allocate(999999999999685, ['333', '667'], [332999999999896, 666999999999789]),
      allocate(MAX, ['1', '1', '1'], [3002399751580331, 3002399751580330, 3002399751580330]),
      // Minus zero.
      allocate(-1, ['0', '1', '1'], [-1, 0, 0]),
      allocate(-100, ['0', '1'], [0, -100]),
    ],
    npm_only: [
      split(100, -2, INVALID_INPUT),
      split(100, 1.5, INVALID_INPUT),
    ],
  },
  format: {
    cases: [
      // The tests of the npm package, with the whole text.
      format({ centimes: 123456 }, `1${NARROW}234,56${NBSP}DA`),
      format({ centimes: 123456, symbol: false }, `1${NARROW}234,56`),
      format({ centimes: 123456, locale: 'ar' }, `1.234,56${NBSP}دج`),
      format({ centimes: 500000, symbol: false }, `5${NARROW}000,00`),
      format({ centimes: 50, symbol: false }, '0,50'),
      format({ centimes: -5000 }, `-50,00${NBSP}DA`),
      { fn: 'toString', args: { centimes: 123456 }, expect: { value: `1${NARROW}234,56${NBSP}DA` } },
      // Every form of both locales.
      format({ centimes: 0 }, `0,00${NBSP}DA`),
      format({ centimes: 5 }, `0,05${NBSP}DA`),
      format({ centimes: -5 }, `-0,05${NBSP}DA`),
      format({ centimes: 99999 }, `999,99${NBSP}DA`),
      format({ centimes: 100000 }, `1${NARROW}000,00${NBSP}DA`),
      format({ centimes: -123456 }, `-1${NARROW}234,56${NBSP}DA`),
      format({ centimes: -123456, symbol: false }, `-1${NARROW}234,56`),
      format({ centimes: 123456789 }, `1${NARROW}234${NARROW}567,89${NBSP}DA`),
      format({ centimes: 1000000005 }, `10${NARROW}000${NARROW}000,05${NBSP}DA`),
      format({ centimes: 0, locale: 'ar' }, `0,00${NBSP}دج`),
      format({ centimes: 5, locale: 'ar' }, `0,05${NBSP}دج`),
      format({ centimes: -5, locale: 'ar' }, `${LRM}-0,05${NBSP}دج`),
      format({ centimes: 99999, locale: 'ar' }, `999,99${NBSP}دج`),
      format({ centimes: 123456, locale: 'ar', symbol: false }, '1.234,56'),
      format({ centimes: -123456, locale: 'ar' }, `${LRM}-1.234,56${NBSP}دج`),
      format({ centimes: -123456, locale: 'ar', symbol: false }, `${LRM}-1.234,56`),
      format({ centimes: 123456789, locale: 'ar' }, `1.234.567,89${NBSP}دج`),
      // The group sign of one's choice: a page in both languages has one column of amounts.
      format({ centimes: 123456, locale: 'ar', group: 'narrow-space' }, `1${NARROW}234,56${NBSP}دج`),
      format({ centimes: 123456, locale: 'fr', group: 'narrow-space' }, `1${NARROW}234,56${NBSP}DA`),
      format({ centimes: 123456, locale: 'fr', group: 'full-stop' }, `1.234,56${NBSP}DA`),
      format({ centimes: 123456, locale: 'ar', group: 'full-stop' }, `1.234,56${NBSP}دج`),
      format({ centimes: 123456, locale: 'ar', group: 'locale' }, `1.234,56${NBSP}دج`),
      format({ centimes: -5000, locale: 'ar', group: 'narrow-space' }, `${LRM}-50,00${NBSP}دج`),
      format({ centimes: -5000, locale: 'fr', group: 'narrow-space' }, `-50,00${NBSP}DA`),
      format({ centimes: 100, locale: 'ar', group: 'narrow-space' }, `1,00${NBSP}دج`),
      format({ centimes: -123456789, locale: 'ar', group: 'narrow-space', symbol: false }, `${LRM}-1${NARROW}234${NARROW}567,89`),
      // The bound.
      format({ centimes: MAX }, `90${NARROW}071${NARROW}992${NARROW}547${NARROW}409,91${NBSP}DA`),
      format({ centimes: -MAX, locale: 'ar' }, `${LRM}-90.071.992.547.409,91${NBSP}دج`),
      // Minus zero.
      format({ text: '-0' }, `0,00${NBSP}DA`),
      format({ text: '-0', locale: 'ar' }, `0,00${NBSP}دج`),
    ],
  },
  words: {
    cases: [
      // Amounts that the Journal officiel says in words.
      official(24000, 'أربعة وعشرون ألف دينار', 'JO 1/2026, Arabic edition, p. 7, in the genitive there'),
      official(3196000000, 'ثلاثة ملايير ومائة وستة وتسعون مليون دينار', 'JO 1/2026, Arabic edition, p. 5'),
      official(24596442000, 'أربعة وعشرون مليارا وخمسمائة وستة وتسعون مليونا وأربعمائة واثنان وأربعون ألف دينار', 'JO 1/2026, Arabic edition, p. 5'),
      official(404400000, 'أربعمائة وأربعة ملايين وأربعمائة ألف دينار', 'JO 1/2026, Arabic edition, p. 6'),
      official(34163206000, 'أربعة وثلاثون مليارا ومائة وثلاثة وستون مليونا ومائتان وستة آلاف دينار', 'JO 1/2026, Arabic edition, p. 7'),
      official(2884000000, 'ملياران وثمانمائة وأربعة وثمانون مليون دينار', 'JO 77/2026, Arabic edition, p. 5'),
      official(63926000, 'ثلاثة وستون مليونا وتسعمائة وستة وعشرون ألف دينار', 'JO 77/2026, Arabic edition, p. 6'),
      official(9142024239, 'تسعة ملايير ومائة واثنان وأربعون مليونا وأربعة وعشرون ألفا ومائتان وتسعة وثلاثون دينارا', 'JO 77/2026, Arabic edition, p. 7'),
      official(2448901201000, 'ألفان وأربعمائة وثمانية وأربعون مليارا وتسعمائة وواحد مليون ومائتان وواحد ألف دينار', 'JO 100/2021, Arabic edition, p. 58'),
      official(3546900172000, 'ثلاثة آلاف وخمسمائة وستة وأربعون مليارا وتسعمائة مليون ومائة واثنان وسبعون ألف دينار', 'JO 100/2021, Arabic edition, p. 57'),
      official(6311532437000, 'ستة آلاف وثلاثمائة وأحد عشر مليارا وخمسمائة واثنان وثلاثون مليونا وأربعمائة وسبعة وثلاثون ألف دينار', 'JO 100/2021, Arabic edition, p. 57'),
      official(300000000000, 'ثلاثمائة مليار دينار', 'JO 100/2021, Arabic edition, p. 60'),
      official(200000, 'مائتا ألف دينار', 'JO 100/2021, Arabic edition, p. 49'),
      official(4000000, 'أربعة ملايين دينار', 'JO 100/2021, Arabic edition, p. 21'),
      official(10000, 'عشرة آلاف دينار', 'JO 100/2021, Arabic edition, p. 49'),
      official(400, 'أربعمائة دينار', 'JO 100/2021, Arabic edition, p. 10'),
      official(10, 'عشرة دنانير', 'JO 100/2021, Arabic edition, p. 54'),
      official(1, 'دينار واحد', 'JO 100/2021, Arabic edition, p. 59'),
      // Worked by hand from the rules of each language.
      ...both('0.00', 'zéro dinar et zéro centime', 'صفر دينار وصفر سنتيم'),
      words('1.00', 'fr', 'un dinar et zéro centime'),
      ...both('1.50', 'un dinar et cinquante centimes', 'دينار واحد وخمسون سنتيما'),
      ...both('2.00', 'deux dinars et zéro centime', 'ديناران وصفر سنتيم'),
      ...both('11.00', 'onze dinars et zéro centime', 'أحد عشر دينارا وصفر سنتيم'),
      ...both('21.00', 'vingt et un dinars et zéro centime', 'واحد وعشرون دينارا وصفر سنتيم'),
      ...both('103.03', 'cent trois dinars et trois centimes', 'مائة وثلاثة دنانير وثلاثة سنتيمات'),
      ...both('200.75', 'deux cents dinars et soixante-quinze centimes', 'مائتا دينار وخمسة وسبعون سنتيما'),
      ...both('1100.11', 'mille cent dinars et onze centimes', 'ألف ومائة دينار وأحد عشر سنتيما'),
      ...both('1200.80', 'mille deux cents dinars et quatre-vingts centimes', 'ألف ومائتا دينار وثمانون سنتيما'),
      ...both('15300.00', 'quinze mille trois cents dinars et zéro centime', 'خمسة عشر ألفا وثلاثمائة دينار وصفر سنتيم'),
      words('24000.00', 'fr', 'vingt-quatre mille dinars et zéro centime'),
      ...both('71281.94', 'soixante et onze mille deux cent quatre-vingt-un dinars et quatre-vingt-quatorze centimes', 'واحد وسبعون ألفا ومائتان وواحد وثمانون دينارا وأربعة وتسعون سنتيما'),
      ...both('80045.00', 'quatre-vingt mille quarante-cinq dinars et zéro centime', 'ثمانون ألفا وخمسة وأربعون دينارا وصفر سنتيم'),
      ...both('180200.00', 'cent quatre-vingt mille deux cents dinars et zéro centime', 'مائة وثمانون ألفا ومائتا دينار وصفر سنتيم'),
      ...both('200500.00', 'deux cent mille cinq cents dinars et zéro centime', 'مائتا ألف وخمسمائة دينار وصفر سنتيم'),
      ...both('299999.99', 'deux cent quatre-vingt-dix-neuf mille neuf cent quatre-vingt-dix-neuf dinars et quatre-vingt-dix-neuf centimes', 'مائتان وتسعة وتسعون ألفا وتسعمائة وتسعة وتسعون دينارا وتسعة وتسعون سنتيما'),
      ...both('1000000.00', 'un million de dinars et zéro centime', 'مليون دينار وصفر سنتيم'),
      ...both('1234567.89', 'un million deux cent trente-quatre mille cinq cent soixante-sept dinars et quatre-vingt-neuf centimes', 'مليون ومائتان وأربعة وثلاثون ألفا وخمسمائة وسبعة وستون دينارا وتسعة وثمانون سنتيما'),
      ...both('-1500.00', 'moins mille cinq cents dinars et zéro centime', 'ناقص ألف وخمسمائة دينار وصفر سنتيم'),
      // Each class of number once.
      ...both('0.01', 'zéro dinar et un centime', 'صفر دينار وسنتيم واحد'),
      ...both('-0.02', 'moins zéro dinar et deux centimes', 'ناقص صفر دينار وسنتيمان'),
      ...both('3.10', 'trois dinars et dix centimes', 'ثلاثة دنانير وعشرة سنتيمات'),
      ...both('12.17', 'douze dinars et dix-sept centimes', 'اثنا عشر دينارا وسبعة عشر سنتيما'),
      ...both('70.71', 'soixante-dix dinars et soixante et onze centimes', 'سبعون دينارا وواحد وسبعون سنتيما'),
      ...both('80.00', 'quatre-vingts dinars et zéro centime', 'ثمانون دينارا وصفر سنتيم'),
      ...both('81.91', 'quatre-vingt-un dinars et quatre-vingt-onze centimes', 'واحد وثمانون دينارا وواحد وتسعون سنتيما'),
      ...both('90.22', 'quatre-vingt-dix dinars et vingt-deux centimes', 'تسعون دينارا واثنان وعشرون سنتيما'),
      ...both('100.00', 'cent dinars et zéro centime', 'مائة دينار وصفر سنتيم'),
      ...both('101.00', 'cent un dinars et zéro centime', 'مائة وواحد دينار وصفر سنتيم'),
      ...both('102.00', 'cent deux dinars et zéro centime', 'مائة واثنان دينار وصفر سنتيم'),
      ...both('280.00', 'deux cent quatre-vingts dinars et zéro centime', 'مائتان وثمانون دينارا وصفر سنتيم'),
      ...both('1000.00', 'mille dinars et zéro centime', 'ألف دينار وصفر سنتيم'),
      ...both('1001.00', 'mille un dinars et zéro centime', 'ألف وواحد دينار وصفر سنتيم'),
      ...both('2000.00', 'deux mille dinars et zéro centime', 'ألفا دينار وصفر سنتيم'),
      ...both('2200.00', 'deux mille deux cents dinars et zéro centime', 'ألفان ومائتا دينار وصفر سنتيم'),
      ...both('2000000.00', 'deux millions de dinars et zéro centime', 'مليونا دينار وصفر سنتيم'),
      ...both('1200000.00', 'un million deux cent mille dinars et zéro centime', 'مليون ومائتا ألف دينار وصفر سنتيم'),
      ...both('80000000.00', 'quatre-vingts millions de dinars et zéro centime', 'ثمانون مليون دينار وصفر سنتيم'),
      ...both('200000000.00', 'deux cents millions de dinars et zéro centime', 'مائتا مليون دينار وصفر سنتيم'),
      ...both('1000000000.00', 'un milliard de dinars et zéro centime', 'مليار دينار وصفر سنتيم'),
      ...both('2000000000.00', 'deux milliards de dinars et zéro centime', 'مليارا دينار وصفر سنتيم'),
      ...both('613.16', 'six cent treize dinars et seize centimes', 'ستمائة وثلاثة عشر دينارا وستة عشر سنتيما'),
      ...both('706.18', 'sept cent six dinars et dix-huit centimes', 'سبعمائة وستة دنانير وثمانية عشر سنتيما'),
      ...both('2600008.00', 'deux millions six cent mille huit dinars et zéro centime', 'مليونان وستمائة ألف وثمانية دنانير وصفر سنتيم'),
      // A thousand right before a milliard is before a noun too.
      ...both('2000000000000.00', 'deux mille milliards de dinars et zéro centime', 'ألفا مليار دينار وصفر سنتيم'),
      ...both('24000000000000.00', 'vingt-quatre mille milliards de dinars et zéro centime', 'أربعة وعشرون ألف مليار دينار وصفر سنتيم'),
      // The bound.
      ...both('90071992547409.91', 'quatre-vingt-dix mille soixante et onze milliards neuf cent quatre-vingt-douze millions cinq cent quarante-sept mille quatre cent neuf dinars et quatre-vingt-onze centimes', 'تسعون ألفا وواحد وسبعون مليارا وتسعمائة واثنان وتسعون مليونا وخمسمائة وسبعة وأربعون ألفا وأربعمائة وتسعة دنانير وواحد وتسعون سنتيما'),
    ],
  },
};

// Exact answers, in integers.

function fraction(text) {
  const [, sign, whole, decimals = ''] = /^(-?)(\d+)(?:\.(\d+))?$/.exec(text);
  return [BigInt(`${sign}${whole}${decimals}`), 10n ** BigInt(decimals.length)];
}

/** Whether a JavaScript number is written with these digits: both languages must get the same factor. */
function isHeld(text) {
  const [numerator, denominator] = fraction(text);
  const [mantissa, exponent] = Number(text).toExponential().split('e');
  const [whole, decimals = ''] = mantissa.split('.');
  const shift = Number(exponent) - decimals.length;
  const digits = BigInt(whole + decimals) * denominator;
  return shift < 0
    ? numerator * 10n ** BigInt(-shift) === digits
    : numerator === digits * 10n ** BigInt(shift);
}

function divide(numerator, denominator, rounding) {
  if (denominator < 0n) [numerator, denominator] = [-numerator, -denominator];
  const down = numerator / denominator - (numerator % denominator < 0n ? 1n : 0n);
  const twice = 2n * (numerator - down * denominator);
  switch (rounding) {
    case 'floor': return down;
    case 'ceil': return twice === 0n ? down : down + 1n;
    case 'half-up': return twice > denominator || (twice === denominator && numerator > 0n) ? down + 1n : down;
    default: return twice > denominator || (twice === denominator && down % 2n !== 0n) ? down + 1n : down;
  }
}

const bounded = (n) => (n > BigInt(MAX) || n < -BigInt(MAX) ? OVERFLOW : centimes(Number(n)));

function shares(total, weights) {
  if (weights.length === 0) return INVALID_INPUT;
  const scale = weights.reduce((a, [, d]) => (d > a ? d : a), 1n);
  const parts = weights.map(([n, d]) => n * (scale / d));
  const all = parts.reduce((a, b) => a + b, 0n);
  if (all <= 0n || parts.some((p) => p < 0n)) return INVALID_INPUT;
  const out = parts.map((p) => (total * p) / all);
  const left = total - out.reduce((a, b) => a + b, 0n);
  const step = left < 0n ? -1n : 1n;
  for (let i = 0; i < Number(left * step); i++) out[i] += step;
  return centimes(out.map(Number));
}

function exact({ fn, args }) {
  const c = () => BigInt(args.centimes);
  switch (fn) {
    case 'add': return bounded(c() + BigInt(args.other));
    case 'subtract': return bounded(c() - BigInt(args.other));
    case 'sum': return bounded(args.items.reduce((a, b) => a + BigInt(b), 0n));
    case 'multiply': {
      const [n, d] = fraction(args.factor);
      return bounded(divide(c() * n, d, args.rounding));
    }
    case 'percentage': {
      const [n, d] = fraction(args.percent);
      return bounded(divide(c() * n, d * 100n, args.rounding));
    }
    case 'multiplyRatio':
      return args.denominator === 0
        ? INVALID_INPUT
        : bounded(divide(c() * BigInt(args.numerator), BigInt(args.denominator), args.rounding));
    case 'allocate': return shares(c(), args.weights.map(fraction));
    case 'split': return shares(c(), Array.from({ length: args.parts }, () => [1n, 1n]));
    case 'format': {
      if ('text' in args) return undefined;
      const digits = String(Math.abs(args.centimes)).padStart(3, '0');
      const text = `${args.centimes < 0 ? '-' : ''}${digits.slice(0, -2)}.${digits.slice(-2)}`;
      const number = new Intl.NumberFormat(`${args.locale ?? 'fr'}-DZ`, {
        minimumFractionDigits: 2,
        maximumFractionDigits: 2,
      }).format(text);
      const group = { 'narrow-space': NARROW, 'full-stop': '.' }[args.group];
      const grouped = group ? number.replace(/(?<=\d)[.\u202f](?=\d{3})/g, group) : number;
      const symbol = args.locale === 'ar' ? 'دج' : 'DA';
      return { value: args.symbol === false ? grouped : `${grouped}${NBSP}${symbol}` };
    }
    default: return undefined;
  }
}

// Spaces and marks nobody can see in a diff are written as escapes.
const visible = (json) =>
  json.replace(/[\u0085\u00a0\u061c\u2000-\u200f\u2028-\u202f\ufeff]/g, (c) =>
    `\\u${c.charCodeAt(0).toString(16).padStart(4, '0')}`);

for (const [name, { cases, npm_only }] of Object.entries(files)) {
  for (const vector of cases) {
    const { factor, percent, weights } = vector.args;
    for (const text of [factor, percent, ...(weights ?? [])]) {
      if (text !== undefined && !isHeld(text)) throw new Error(`${name}: no number holds ${text}`);
    }
    const right = exact(vector);
    if (right && !same(right, vector.expect)) {
      throw new Error(`${name}: exact is ${JSON.stringify(right)} for ${JSON.stringify(vector)}`);
    }
  }
  for (const vector of [...cases, ...(npm_only ?? [])]) {
    const got = answer(npm, vector);
    if (!same(got, vector.expect)) vector.npm = got;
  }
  const keys = cases.map(({ fn, args }) => JSON.stringify([fn, args]));
  const twice = keys.find((key, i) => keys.indexOf(key) !== i);
  if (twice) throw new Error(`${name}: given twice: ${twice}`);

  const lines = (list) => list.map((vector) => `    ${visible(JSON.stringify(vector))}`).join(',\n');
  const parts = [`  "cases": [\n${lines(cases)}\n  ]`];
  if (npm_only) parts.push(`  "npm_only": [\n${lines(npm_only)}\n  ]`);
  writeFileSync(new URL(`${name}.json`, import.meta.url), `{\n${parts.join(',\n')}\n}\n`);
}
