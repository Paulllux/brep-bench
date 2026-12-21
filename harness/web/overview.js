// The overview: the kernels, and a strip of every case.
import { load, tally, words, legend, esc, casePage, kernelPage, groupOf, markColours,
         failed, placeTip, solved, secondsText, megabytesText, STEP_VERDICTS, stepStanding,
         stepTally, GROUPS, FINE_TIME_FLOOR, softwareLinks, holdoutSets, setBar }
  from './board.js';
import { sortable } from './sort.js';

/** Kernel `k`'s geometric mean time over the cases it passes or builds, its runner's start-up
 * left out (each time no less than its `timeFloor`, board.js), and how many cases it is over;
 * null if none. */
function meanTime(k) {
  const at = k.built.flatMap((x, i) => (x != null && solved(k.outcomes[i]) ? [i] : []));
  if (!at.length) return null;
  const logs = at.reduce((s, i) => s + Math.log(Math.max(k.built[i], k.timeFloor[i])), 0);
  return { seconds: Math.exp(logs / at.length), n: at.length };
}

/** Kernel `k`'s geometric mean lines of code over the cases it passes or builds, and how many
 * cases it is over; null if none. */
function meanLoc(k) {
  const xs = k.loc.filter((x, i) => x != null && x > 0 && solved(k.outcomes[i]));
  if (!xs.length) return null;
  const logs = xs.reduce((s, x) => s + Math.log(x), 0);
  return { lines: Math.exp(logs / xs.length), n: xs.length };
}

const main = document.getElementById('board');
load().then(draw, (e) => failed(main, e));

function draw(b) {
  const n = b.cases.length;
  const scale = sparkScale(b);
  main.innerHTML = `
    <h2>Kernels</h2>${kernels(b)}
    <p class=legend>${legend()}</p>
    <p class=muted><em>Outcomes</em> draws each case as a bar in its outcome's colour, grouped
      as the key orders them and slowest first within each group: the kernel's own time rising
      above the middle (${secondsText(scale.t[0])} to ${secondsText(scale.t[1])}), and the most
      memory its run used hanging below (${megabytesText(scale.mb[0])} to
      ${megabytesText(scale.mb[1])}), both on logarithmic scales every kernel shares; a kernel
      last run before memory was recorded has nothing below. Point at a bar for its case, or open
      it. Beside it, its <em>total</em>: its own time over every case it ran, and those runs' peak
      memory summed. Missing means no implementation yet, and says nothing about the kernel.
      Implementations for the kernels awaiting one are welcome from anyone, the kernel's authors
      first. <em>Caveats</em> counts the results reached by working around a feature the kernel
      lacks (<em>workarounds</em>), and those whose solid is a mesh stored as B-rep faces
      (<em>faceted</em>): at least
      ten times as many faces as the other kernels' solids of the case have (their median), by
      each runner's own count. <em>STEP</em> is how many of the solids it built its own STEP
      writer wrote as a closed B-rep, of how many it built of faces on surfaces (the rest faceted, open, refused or
      failed), or that it <em>cannot</em> write STEP, or that its runner is <em>not set up</em> to
      yet. <em>Holdout sets</em> is the over-fitting meter: a bar for each parameterized case, its
      instances at numbers drawn from a seed the board does not show, stacked from the bottom,
      what the kernel passed first and what it did not above it; a kernel that passes the public
      cases and not these was fitted to the public ones. <em>Mean</em> gives, over the cases it passes or builds, the geometric mean (the mean on a
      logarithmic scale) of the kernel's own time, what starting its runner costs left out, and
      under it the geometric mean of the lines of code (comments and blank lines
      left out) of its implementations of those same cases; <em>binary</em>
      is the size on disk of what it runs. <a href='performance.html'>Performance</a> has
      both in full.</p>
    <h2>Every case</h2>
    <p class=muted>All ${n} cases, a column each, grouped by category; a row a kernel. Point at
      one for its outcomes, or open it. <a href='explore.html'>The explorer</a> lists them.</p>
    <p class=legend>${legend()}</p>
    <div class=strip><canvas role=img aria-label='The outcome each kernel had of every case. The explorer lists them as a table.'></canvas></div>
    <div class=tip hidden></div>`;
  sortable(main);
  sparks(b, scale, main.querySelectorAll('canvas.spark'), main.querySelector('.tip'));
  strip(b, main.querySelector('.strip canvas'), main.querySelector('.tip'));
}

/** A kernel's version as its cell shows it: its runner's version, said in its title, left out. */
const shortVersion = (v) => (v || '').replace(/\s*\((brep-bench )?runner [^)]*\)/, '');

/** Kernel `k`'s cell: its name and its languages on a line, then its version and last run, then
 * its license and the software it is used in, each line cut to the cell's width (whole in its
 * title). */
function kernelCell(k) {
  let head = `<a href='${kernelPage(k.name)}'>${esc(k.name)}</a>`;
  if (k.measured === 'mesh') {
    head += ` <span class=muted title='no exact measures of its own: graded on its triangles, to 1e-3, where it writes no STEP'>(mesh)</span>`;
  }
  head += ` ${languages(k)}`;
  const lines = [];
  if (k.outcomes) {
    lines.push(`<small class=muted title='${esc(`${k.version} · run ${k.run.slice(0, 10)}`)}'>${
      esc(shortVersion(k.version))} · ${esc(k.run.slice(0, 10))}</small>`);
  }
  if (k.note) lines.push(`<small class=muted title='${esc(k.note)}'>${esc(k.note)}</small>`);
  const used = (k.software || []).map((x) => x.name).join(', ');
  const about = [k.license, used && `used in ${used}`].filter(Boolean).join(' · ');
  lines.push(`<small class=muted title='${esc(about)}'>${esc(k.license || '')}${
    used ? ` · used in ${softwareLinks(k)}` : ''}</small>`);
  return `<td class=kernel data-v='${esc(k.name)}'><div class=kname>${head}</div>${lines.join('')}</td>`;
}

function kernels(b) {
  const total = b.cases.length;
  const rows = b.kernels.map((k) => {
    const about = kernelCell(k);
    if (!k.outcomes) {
      return `<tr>${about}<td class=muted colspan=8>awaiting an implementation</td></tr>`;
    }
    const t = tally(k);
    return `<tr>${about}${missingCell(k, t.missing, total)}
      <td class=spark data-v=${t.pass + t.built}><canvas class=spark data-k='${esc(k.name)}'
        role=img aria-label='${esc(`${words(t)}; a bar a case, its time above and its memory below`)}'></canvas></td>${sumCell(k)}${holdoutCell(b, k)}${caveatCell(k)}${stepCell(k)}${meanCell(k)}${sizeCell(k)}</tr>`;
  });
  return `<div class=scroll><table class=kernels><tr><th title='the kernel, the language it is written in and after a slash the language its implementations of the cases are written in where that is another; its version and last run; its license and the software it is used in'>kernel</th>
    <th class=num title='cases it has no implementation of yet: open them in the explorer'>missing</th>
    <th title='a bar a case in its outcome&#39;s colour: its time above the middle, its memory below'>outcomes</th>
    <th class=num title='its own time over every case it ran (the bars above the middle, summed), and the peak memory of those runs summed (the bars below)'>total</th>
    <th title='the over-fitting meter: a bar a parameterized case, its holdout set, the case at numbers drawn from a seed only the scheduled run holds, which no implementation was written against. Each bar stacks that set&#39;s instances from the bottom: what the kernel passed, then what it did not (refused; wrong, crashed or timed out; missing, where it has no implementation of the case). An empty frame is a set its last run did not draw. ⚠ counts the probes and holdout instances it got wrong of a case whose public outcome is not wrong'>holdout sets</th>
    <th class=num title='passed or built by working around a feature the kernel lacks (above), and passed or built as a faceted solid: a mesh stored as B-rep faces, at least ten times as many as the median of the other kernels&#39; solids of the case (below)'>caveats</th>
    <th class=num title='what its STEP files are: of the solids it built, how many its STEP judged a closed B-rep; or that it cannot write STEP, or has not been set up to'>STEP</th>
    <th class=num title='the geometric mean of its own time (start-up left out) over the cases it passes or builds (above), and of the lines of code (comments and blank lines left out) of its implementations of them (below)'>mean</th>
    <th class=num title='the size on disk of its binary, as built for its last run'>binary</th></tr>
    ${rows.join('')}</table></div>`;
}

/** Kernel `k`'s caveats: how many of its results it reached by a workaround, over how many are
 * faceted, the latter linked to its page's list. */
function caveatCell(k) {
  const worked = k.workaround.filter((w, i) => w && solved(k.outcomes[i])).length;
  const faceted = k.faceted.filter((f, i) => f != null && solved(k.outcomes[i])).length;
  const w = worked ? `${worked} <span class=muted>workaround${worked === 1 ? '' : 's'}</span>` : '';
  const f = faceted
    ? `<a href='${kernelPage(k.name)}#faceted'>${faceted} <span class=muted>faceted</span></a>` : '';
  // an empty line holds its place, so a count stays level with its half of the outcomes graph
  return `<td class='num stack' data-v=${worked}><span>${w || '&nbsp;'}</span><span>${
    f || '&nbsp;'}</span></td>`;
}

const dash = '<td class=num><span class=muted>–</span></td>';

// a language's pill: its colour (GitHub's, where it has one), the text's on it, and its page
const LANGUAGES = {
  'Rust': ['#dea584', '#1d1d1f', 'https://www.rust-lang.org/'],
  'C++': ['#f34b7d', '#1d1d1f', 'https://isocpp.org/'],
  'Python': ['#3572a5', '#fff', 'https://www.python.org/'],
  'C#': ['#178600', '#fff', 'https://learn.microsoft.com/dotnet/csharp/'],
  'Rhai': ['#c0562b', '#fff', 'https://rhai.rs/'],
  'Firmament': ['#6e5494', '#fff', 'https://github.com/yuechen-li-dev/Aetheris'],
  'Solvent': ['#2f5fb3', '#fff',
              'https://github.com/bmander/geomsolver/blob/main/docs/solvent-spec.md'],
};

/** A language as kernels.json words it, without what it says of it in brackets. */
const language = (words) => (words || '').replace(/\s*\(.*\)\s*$/, '');

/** A language as a pill in its colour, linked to its page; plain where it has none. */
function pill(name) {
  const known = LANGUAGES[name];
  if (!known) return `<span class=lang>${esc(name)}</span>`;
  const [bg, fg, url] = known;
  return `<a class=lang href='${url}' style='background:${bg};color:${fg}'>${esc(name)}</a>`;
}

/** Kernel `k`'s languages: the one it is written in, and after a slash the one its
 * implementations of the cases are written in where that is another. */
function languages(k) {
  const back = language(k.backend);
  const front = language(k.frontend);
  const names = [back, front].filter((n, i, all) => n && all.indexOf(n) === i);
  const tip = [k.backend && `the kernel written in ${k.backend}`,
               k.frontend && `its cases in ${k.frontend}`].filter(Boolean).join('; ');
  return `<span class=langs title='${esc(tip)}'>${
    names.map(pill).join('<span class=muted>/</span>')}</span>`;
}

/** How many cases kernel `k` has no implementation of, linked to the explorer showing those
 * cases in its column alone. */
function missingCell(k, missing, total) {
  if (!missing) return `<td class='num muted' data-v=0>0</td>`;
  const n = encodeURIComponent(k.name);
  return `<td class=num data-v=${missing}><a href='explore.html?show=${n}&amp;f.${n}=missing'
    title='${esc(`the ${missing} of ${total} cases ${k.name} has no implementation of`)}'>${
    missing}</a></td>`;
}

/** A long time in seconds, as a total shows it: as a table does under a minute, else 12.3 min or
 * 4.56 h. */
function totalText(x) {
  if (x == null || x < 60) return secondsText(x);
  return x < 3600 ? `${(x / 60).toFixed(1)} min` : `${(x / 3600).toFixed(2)} h`;
}

/** Kernel `k`'s holdout sets, the over-fitting meter: a bar a parameterized case standing side by
 * side in the board's order, each its secret set's instances stacked from the bottom, passes
 * first (board.js's `setBar`), linked to the case; under them how many instances it passed of
 * those drawn, and a warning where it got some wrong whose public outcome is not wrong. A dash
 * where the board has no parameterized case. Sorted by passes. */
function holdoutCell(b, k) {
  const sets = holdoutSets(b, k);
  if (!sets.length) return `<td data-v=''><span class=muted>–</span></td>`;
  const passed = (s) => s.t.pass + s.t.built;
  const total = (t) => Object.values(t || {}).reduce((x, y) => x + y, 0);
  const said = (s) => {
    const probes = s.probes ? `; its probes ${s.probes.pass || 0} / ${total(s.probes)}` : '';
    const held = s.ran ? `${passed(s)} of ${s.n} passed (${words(s.t)})`
      : 'its holdout set not drawn in its last run';
    return `${s.id}: ${held}; its public instance ${s.public}${probes}`;
  };
  const bars = sets.map((s) =>
    `<a href='${casePage(s.id, k.name)}' title='${esc(said(s))}'>${setBar(s)}</a>`).join('');
  const drawn = sets.filter((s) => s.ran);
  const pass = drawn.reduce((n, s) => n + passed(s), 0);
  const of = drawn.reduce((n, s) => n + s.n, 0);
  const whole = drawn.filter((s) => passed(s) === s.n).length;
  const nearby = sets.reduce((n, s) => n + s.nearby, 0);
  const warn = nearby ? ` <a class=warn href='${kernelPage(k.name)}#across' title='${nearby} wrong at a probe or a holdout instance of a case whose public outcome is not wrong'>⚠ ${nearby}</a>` : '';
  const count = drawn.length
    ? `<span title='${esc(`${pass} of the ${of} holdout instances passed; ${whole} of ${drawn.length} sets passed whole`)}'>${pass} / ${of}</span>`
    : 'not drawn';
  return `<td class=holdouts data-v=${drawn.length ? pass : ''}><div class=sets role=img aria-label='${
    esc(`${pass} of ${of} holdout instances passed, over ${drawn.length} sets`)}'>${bars}</div><small class=muted>${count}${warn}</small></td>`;
}

/** Kernel `k`'s totals, beside its outcomes cell: its own time over every case it ran, the sum
 * of the bars above the middle, over the sum of its runs' peak memory, of the bars below. */
function sumCell(k) {
  let time = 0;
  let memory = 0;
  let timed = 0;
  let measured = 0;
  // a missing case has neither
  for (const t of k.built) if (t != null) { time += t; timed++; }
  for (const m of k.mb) if (m != null) { memory += m; measured++; }
  const of = (n, what) => `${what} over ${n} case${n === 1 ? '' : 's'}`;
  return `<td class='num sums' data-v=${timed ? time : ''}><span title='${esc(of(timed, 'its own time'))}'>${
    timed ? totalText(time) : '–'}</span><span class=muted title='${esc(measured
    ? of(measured, 'peak memory, summed') : 'memory not recorded in its last run')}'>${
    measured ? megabytesText(memory) : '–'}</span></td>`;
}

/** Kernel `k`'s STEP, in a cell: how many of the solids it built its STEP files hold as closed
 * B-reps, the rest in its title; or that it cannot write STEP, or has not been set up to. */
function stepCell(k) {
  const { standing, why } = stepStanding(k);
  const link = (text) => `<a href='${kernelPage(k.name)}#step'>${text}</a>`;
  if (standing === 'cannot') {
    return `<td class='num muted' data-v=-1 title='${esc(`cannot write STEP: ${why}`)}'>${link('cannot')}</td>`;
  }
  if (standing === 'unset') {
    return `<td class='num muted' data-v=-2 title='its runner has not been set up to write STEP'>${
      link('not set up')}</td>`;
  }
  const t = stepTally(k);
  const n = t.reduce((s, [, c]) => s + c, 0);
  if (!n) return dash;
  const brep = (t.find(([v]) => v === 'brep') || [, 0])[1];
  const title = t.map(([v, c]) => `${c} ${STEP_VERDICTS[v].word}`).join(', ');
  return `<td class=num data-v=${brep / n} title='${esc(`${brep} of ${n} a closed B-rep: ${title}`)}'>${
    link(`${brep} <span class=muted>/ ${n}</span>`)}</td>`;
}

/** Kernel `k`'s means over the cases it passes or builds: its own time, over the lines of code
 * of its implementations of them. */
function meanCell(k) {
  const m = meanTime(k);
  const l = meanLoc(k);
  if (!m && !l) return dash;
  // timed between its runner's pauses (its warm start) where it paused, else less the start-up
  const start = k.paused ? ', loading the runner left out'
    : k.start.measured ? `, start-up of ${secondsText(k.start.seconds)} left out`
    : ', its fastest run left out as start-up';
  const over = (n) => `geometric mean over ${n} case${n === 1 ? '' : 's'}`;
  const time = m ? `<span title='${esc(over(m.n) + start)}'>${secondsText(m.seconds)}</span>`
    : '<span class=muted>–</span>';
  const loc = l ? `<span title='${esc(over(l.n))}'>${Math.round(l.lines)} <span class=muted>LOC</span></span>`
    : '<span class=muted>–</span>';
  return `<td class='num stack' data-v=${m ? m.seconds : ''}>${time}${loc}</td>`;
}

function sizeCell(k) {
  if (!k.binary) return dash;
  const files = `${k.binary.files} file${k.binary.files === 1 ? '' : 's'}`;
  return `<td class=num data-v=${k.binary.bytes} title='${esc(files)}'>${megabytesText(k.binary.bytes / 1e6)}</td>`;
}

// The outcomes cell's graph, a bar a case with no gap between them: grouped by outcome in the
// key's order and slowest first within each group, the kernel's own time (`built`) rising from
// the middle and its run's peak memory (`mb`) hanging from it, a missing case a stub each way.
// Heights are logarithmic, on scales every kernel shares (`sparkScale`), so rows compare.
// The cell's size is its canvas's, set in style.css (`--spark-h`).
// how opaque the memory below the middle is drawn, so it reads apart from the time above it
const SPARK_MEMORY_ALPHA = 0.5;
// each outcome group's place in the key, which orders a cell's bars
const GROUP_RANK = Object.fromEntries(GROUPS.map((g, j) => [g.key, j]));

/** The scales of the outcomes cells: their time from the finest the harness keeps (board.js's
 * FINE_TIME_FLOOR) to the longest any kernel took, their memory from the least any run used to
 * the most, each `[low, high]`.  A missing case has neither. */
function sparkScale(b) {
  let tHi = 0;
  let mLo = Infinity;
  let mHi = 0;
  for (const k of b.ran) {
    for (const t of k.built) if (t != null) tHi = Math.max(tHi, t);
    for (const m of k.mb) if (m > 0) { mLo = Math.min(mLo, m); mHi = Math.max(mHi, m); }
  }
  if (!(mHi > mLo)) { mLo = 1; mHi = 1000; }
  return { t: [FINE_TIME_FLOOR, Math.max(tHi, FINE_TIME_FLOOR * 10)], mb: [mLo, mHi] };
}

/** Kernel `k`'s cases' indices in the order its outcomes cell draws them. */
function sparkOrder(k) {
  const rank = k.outcomes.map((o) => GROUP_RANK[groupOf(o)]);
  const slow = (i) => k.built[i] ?? -1;
  return rank.map((r, i) => i).sort((i, j) => rank[i] - rank[j] || slow(j) - slow(i) || i - j);
}

/** Draws the outcomes cells' graphs on `canvases` (each naming its kernel), and says of the case
 * pointed at in `tip`; a click opens it. */
function sparks(b, scale, canvases, tip) {
  const byName = Object.fromEntries(b.ran.map((k) => [k.name, k]));
  const cells = [...canvases].map((canvas) => {
    const k = byName[canvas.dataset.k];
    return { canvas, k, order: sparkOrder(k), lit: null };
  });
  // a height in [0, 1] of `x` between `lo` and `hi` on a logarithmic scale
  const frac = (x, [lo, hi]) => Math.min(1, Math.max(0,
    Math.log(Math.max(x, lo) / lo) / Math.log(hi / lo)));
  // the theme's colours and the pixel ratio, read once a full paint rather than on every hover
  let ink = null;

  function paint(cell) {
    const { canvas, k, order, lit } = cell;
    const { colours, fg, ratio } = ink;
    const W = canvas.width;
    const H = canvas.height;
    const ctx = canvas.getContext('2d');
    ctx.clearRect(0, 0, W, H);
    const px = Math.max(1, Math.round(ratio));
    // a hairline of surface along the middle, time above it and memory below
    const up = Math.round(H / 2) - Math.ceil(px / 2);
    const down = up + px;
    const n = order.length;
    // device-pixel edges, so neighbouring bars meet with no seam and no gap
    const edge = (j) => Math.floor((j * W) / n);
    order.forEach((i, j) => {
      const x = edge(j);
      const w = edge(j + 1) - x;
      if (w <= 0) return;
      const o = k.outcomes[i];
      ctx.globalAlpha = 1;
      ctx.fillStyle = colours[groupOf(o)];
      if (o === 'missing') {
        ctx.fillRect(x, up - px, w, px);
        ctx.fillRect(x, down, w, px);
        return;
      }
      // a time no finer than its run was kept to (board.js's `timeFloor`), as the mean takes it
      const t = k.built[i];
      const above = t == null ? px
        : Math.max(px, Math.round(frac(Math.max(t, k.timeFloor[i]), scale.t) * up));
      ctx.fillRect(x, up - above, w, above);
      const mb = k.mb[i];
      if (mb != null) {
        ctx.globalAlpha = SPARK_MEMORY_ALPHA;
        ctx.fillRect(x, down, w, Math.max(px, Math.round(frac(mb, scale.mb) * (H - down))));
      }
    });
    ctx.globalAlpha = 1;
    if (lit != null) {
      // the bar pointed at, marked at the top and the bottom
      const x = edge(lit);
      const w = Math.max(px, edge(lit + 1) - x);
      ctx.fillStyle = fg;
      ctx.fillRect(x, 0, w, px);
      ctx.fillRect(x, H - px, w, px);
    }
  }

  const hit = (cell, event) => {
    const box = cell.canvas.getBoundingClientRect();
    const j = Math.floor(((event.clientX - box.left) / box.width) * cell.order.length);
    return j >= 0 && j < cell.order.length ? j : null;
  };
  for (const cell of cells) {
    const { canvas, k } = cell;
    canvas.addEventListener('mousemove', (event) => {
      const j = hit(cell, event);
      if (j == null) { tip.hidden = true; return; }
      if (j !== cell.lit) {
        cell.lit = j;
        paint(cell);
        const i = cell.order[j];
        const ran = k.outcomes[i] === 'missing' ? '' : `<div>time ${secondsText(k.built[i])} · memory ${
          k.mb[i] == null ? 'not recorded' : megabytesText(k.mb[i])}</div>`;
        tip.innerHTML = `${caseHead(b.cases[i])}<div><strong>${outcomeText(k, i)}</strong></div>${ran}`;
      }
      tip.hidden = false;
      placeTip(tip, event);
    });
    canvas.addEventListener('mouseleave', () => {
      tip.hidden = true;
      if (cell.lit != null) { cell.lit = null; paint(cell); }
    });
    canvas.addEventListener('click', (event) => {
      const j = hit(cell, event);
      if (j != null) location.href = casePage(b.cases[cell.order[j]].id, k.name);
    });
  }
  function all() {
    const ratio = window.devicePixelRatio || 1;
    const fg = getComputedStyle(document.documentElement).getPropertyValue('--fg').trim();
    ink = { colours: markColours(), fg, ratio };
    for (const cell of cells) {
      cell.canvas.width = Math.round(cell.canvas.clientWidth * ratio);
      cell.canvas.height = Math.round(cell.canvas.clientHeight * ratio);
      paint(cell);
    }
  }
  all();
  matchMedia('(prefers-color-scheme: dark)').addEventListener('change', all);
}

/** A case, as a tooltip heads it: its title, and its id under it. */
const caseHead = (c) => `<b>${esc(c.title)}</b><span class=muted>${esc(c.id)}</span>`;

/** What kernel `k` had of case `i`, as a tooltip says it: its outcome, then its workaround and why
 * it was refused or failed. */
function outcomeText(k, i) {
  const extra = [k.workaround[i] && `† ${k.workaround[i]}`, k.why[i]].filter(Boolean).join(' · ');
  return `${esc(k.name)}: ${k.outcomes[i]}${extra ? ` <span class=muted>${esc(extra)}</span>` : ''}`;
}

// The strip: a column a case, grouped by category with a column's gap between them and each
// category's name above it where it fits; a row a kernel.  It wraps into bands, its cells as
// large as keep it under about 600 px tall.
function strip(b, canvas, tip) {
  const ran = b.ran;
  const ctx = canvas.getContext('2d');
  let layout = null;

  function plan(width) {
    ctx.font = '12px system-ui, sans-serif';
    const left = Math.ceil(Math.max(...ran.map((k) => ctx.measureText(k.name).width))) + 12;
    const columns = (cell) => Math.max(8, Math.floor((width - left) / cell));
    let best = null;
    for (const cell of [14, 12, 10, 8, 7, 6, 5, 4, 3, 2]) {
      const per = columns(cell);
      // each case's band and column, and each category's run of columns in each band it is in
      const at = [];
      const runs = [];
      let band = 0;
      let col = 0;
      for (const cat of b.categories) {
        if (col && col + 1 >= per) { band++; col = 0; }
        else if (col) col++;
        let run = null;
        for (const i of cat.cases) {
          if (col >= per) { band++; col = 0; }
          if (!run || run.band !== band) runs.push(run = { name: cat.name, band, col, span: 0 });
          run.span++;
          at[i] = [band, col++];
        }
      }
      // a row is never less than 10 px tall, so its kernel's name fits beside it
      const row = Math.max(cell, 10);
      const bandHeight = 16 + ran.length * row + 10;
      best = { cell, row, per, left, at, runs, bands: band + 1, bandHeight };
      if (best.bands * bandHeight <= 640) break;
    }
    // the case at each band and column
    best.grid = new Map();
    best.at.forEach(([band, col], i) => best.grid.set(band * best.per + col, i));
    return best;
  }

  function paint() {
    const width = canvas.clientWidth;
    layout = plan(width);
    const { cell, row, left, at, runs, bands, bandHeight } = layout;
    const height = bands * bandHeight;
    const ratio = window.devicePixelRatio || 1;
    canvas.style.height = `${height}px`;
    canvas.width = Math.round(width * ratio);
    canvas.height = Math.round(height * ratio);
    ctx.setTransform(ratio, 0, 0, ratio, 0, 0);
    ctx.clearRect(0, 0, width, height);
    const colours = markColours();
    const ink = getComputedStyle(canvas).color;
    const muted = getComputedStyle(document.documentElement).getPropertyValue('--muted').trim();
    ctx.font = `${Math.min(12, row)}px system-ui, sans-serif`;
    ctx.textBaseline = 'middle';
    ctx.fillStyle = ink;
    for (let band = 0; band < bands; band++) {
      const top = band * bandHeight + 16;
      ran.forEach((k, r) => ctx.fillText(k.name, 0, top + r * row + row / 2));
    }
    // each category's name over each of its runs, where it fits; a run continued from the band
    // before is marked so
    ctx.font = '12px system-ui, sans-serif';
    ctx.fillStyle = muted;
    ctx.textBaseline = 'alphabetic';
    runs.forEach((run, j) => {
      const label = j && runs[j - 1].name === run.name ? `${run.name} (continued)` : run.name;
      const fits = [label, run.name].find((t) => ctx.measureText(t).width <= (run.span + 1) * cell);
      if (fits) ctx.fillText(fits, left + run.col * cell, run.band * bandHeight + 12);
    });
    const gapX = cell >= 5 ? 1 : 0;
    for (const [i, [band, col]] of at.entries()) {
      const x = left + col * cell;
      const top = band * bandHeight + 16;
      ran.forEach((k, r) => {
        ctx.fillStyle = colours[groupOf(k.outcomes[i])];
        ctx.fillRect(x, top + r * row, cell - gapX, row - 1);
      });
    }
  }

  function hit(event) {
    if (!layout) return null;
    const box = canvas.getBoundingClientRect();
    const x = event.clientX - box.left - layout.left;
    const y = event.clientY - box.top;
    if (x < 0) return null;
    const band = Math.floor(y / layout.bandHeight);
    const row = Math.floor((y - band * layout.bandHeight - 16) / layout.row);
    if (row < 0 || row >= ran.length) return null;
    const i = layout.grid.get(band * layout.per + Math.floor(x / layout.cell));
    return i === undefined ? null : { i, row };
  }

  canvas.addEventListener('mousemove', (event) => {
    const h = hit(event);
    if (!h) { tip.hidden = true; return; }
    const c = b.cases[h.i];
    const lines = ran.map((k, r) => {
      const text = outcomeText(k, h.i);
      return r === h.row ? `<div><strong>${text}</strong></div>` : `<div>${text}</div>`;
    }).join('');
    tip.innerHTML = `${caseHead(c)}${lines}`;
    tip.hidden = false;
    placeTip(tip, event);
  });
  canvas.addEventListener('mouseleave', () => { tip.hidden = true; });
  canvas.addEventListener('click', (event) => {
    const h = hit(event);
    if (h) location.href = casePage(b.cases[h.i].id, ran[h.row].name);
  });
  new ResizeObserver(paint).observe(canvas);
  matchMedia('(prefers-color-scheme: dark)').addEventListener('change', paint);
}
