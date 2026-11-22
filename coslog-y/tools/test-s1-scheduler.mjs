// Run after cargo xtask build-y: node coslog-y/tools/test-s1-scheduler.mjs
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createContext, runInContext } from 'node:vm';

const html = readFileSync(new URL('../CosLog-Y.html', import.meta.url), 'utf8');
const [, script] = html.match(/<script>([\s\S]*?)<\/script>/);

function schedulerContext() {
  const performance = { now: () => 2000 };
  const elements = new Map();
  const element = () => ({
    value: '', style: {}, append() {}, getContext() { return {}; },
    getBoundingClientRect() { return { width: 800, height: 600 }; },
    classList: { toggle() {} },
  });
  return createContext({
    assert, performance, window: {}, devicePixelRatio: 1,
    navigator: { hardwareConcurrency: 4 },
    document: {
      getElementById(id) {
        if (!elements.has(id)) elements.set(id, element());
        return elements.get(id);
      },
      createElement: element,
      querySelectorAll() { return []; },
    },
    getComputedStyle() { return { getPropertyValue() { return ''; } }; },
    matchMedia() { return { addEventListener() {} }; },
    addEventListener() {}, requestAnimationFrame() { return 1; },
    setInterval() { return 1; }, clearInterval() {},
    ResizeObserver: class { observe() {} },
    Blob: class { constructor(parts) { this.script = parts.join(''); } },
    URL: class { static createObjectURL(blob) { return blob.script; } },
    Worker: class {
      constructor(source) {
        const self = { postMessage: data => this.onmessage({ data: structuredClone(data) }) };
        runInContext(source, createContext({ performance, self }));
        this.dispatch = self.onmessage;
      }
      postMessage(data) { this.dispatch({ data: structuredClone(data) }); }
      terminate() {}
    },
  });
}

function partialRecovery(mode) {
  farm.mode = mode;
  qa = 0;
  $('spd').value = '50';
  net = null;
  load(JSON.stringify({
    c: [
      {t:'dc', x:100, y:100, v:'5'}, {t:'dc', x:200, y:100, v:'9'},
      {t:'gnd', x:100, y:140}, {t:'gnd', x:200, y:140},
      {t:'dc', x:100, y:300, v:'3'}, {t:'gnd', x:100, y:340},
    ],
    w: [{x1:100, y1:60, x2:200, y2:60}],
  }));
  let budget = Infinity;
  let target;
  const loadFarm = () => {
    farmLoad();
    for (const act of farm.act) {
      const send = act.send;
      act.send = msg => send({ ...msg, tg: target ?? msg.tg, bud: budget });
    }
  };
  loadFarm();
  const pump = elapsedMs => {
    lt = performance.now() - elapsedMs;
    farmPump();
    assert.equal(farm.mode, mode);
    assert.equal(farm.pend, 0);
  };

  let [recovering, healthy] = farm.gs;
  const hasSingular = () => dd.some(([level, msg]) => level === 'e' && msg === SPEC.S.unsolvableMessage);
  dtk = 14;
  pump(100);
  assert.equal(recovering.t, 0);
  assert.ok(net.t >= 0.1);
  assert.ok(hasSingular());

  recovering.send({k:'poke', gid:recovering.id, li:comps[1].li, d:{val:5}});
  comps[1].v = '5';
  // The fake clock never advances within a batch. A negative budget forces the eight-step check.
  budget = -1;
  for (const quality of [1, 2, 4]) {
    if (qs !== quality) {
      const clock = net.t, accepted = recovering.t, current = comps[0].ix;
      const voltage = recovering.x?.[recovering.loc.get(comps[0].na) - 1];
      assert.equal(voltage, 5);
      assert.notEqual(current, 0);
      assert.ok(accepted < clock);

      run = true;
      qs = quality;
      build();
      loadFarm();
      [recovering, healthy] = farm.gs;
      // Read back the rebuilt engine before it takes another step.
      target = accepted;
      pump(0);
      target = undefined;
      assert.equal(net.t, clock);
      assert.equal(recovering.t, accepted);
      assert.equal(recovering.x?.[recovering.loc.get(comps[0].na) - 1], voltage);
      assert.equal(comps[0].ix, current);
      assert.equal(recovering.status, SIMK.status.solved);
      assert.ok(!hasSingular());
    }
    const before = net.t, healthyBefore = healthy.t, recoveringBefore = recovering.t;
    pump(0.5);
    assert.equal(recovering.status, SIMK.status.solved);
    assert.ok(Math.abs(recovering.t - recoveringBefore - 8 * recovering.dt) < 1e-12);
    assert.ok(recovering.t < before);
    assert.ok(net.t > before, 'frame clock stalled or rewound');
    assert.ok(healthy.t > healthyBefore, 'healthy island stalled');
    assert.ok(!hasSingular());
  }
}

for (const mode of ['inline', 'worker']) {
  const context = schedulerContext();
  runInContext(script, context, { filename: 'CosLog-Y.html' });
  runInContext(`(${partialRecovery.toString()})(${JSON.stringify(mode)})`, context);
  console.log(`S1 partial recovery passed (${mode})`);
}
