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
      const acceptedSteps = recovering.acceptedSteps;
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
      assert.equal(recovering.acceptedSteps, acceptedSteps);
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

function parameterGuards(mode) {
  farm.mode = mode;
  qa = 0;
  $('spd').value = '50';
  const wire = (x1,y1,x2,y2) => ({x1,y1,x2,y2});
  const open = (c,w=[]) => {
    run = false;
    qs = 1;
    net = null;
    load(JSON.stringify({c,w}));
  };
  const pump = elapsedMs => {
    lt = performance.now() - elapsedMs;
    farmPump();
    assert.equal(farm.mode, mode);
    assert.equal(farm.pend, 0);
  };
  const healthy = [
    {t:'dc',x:600,y:100,v:'3'}, {t:'gnd',x:600,y:140},
    {t:'vm',x:800,y:100,r:1}, {t:'gnd',x:800,y:140},
  ];
  const warn = (list,message) => list.some(([level,text]) => level==='w' && text===message);

  for (const [t,v,p,parallel] of [
    ['dc','NaN'], ['dc','Inf'], ['dc','1e309'], ['dc','-Infinity'],
    ['r','1k','108.42429320272497'], ['tr','1e300'], ['tr','1e151'],
    ['r','1e151',undefined,'1e-150'], ['r','1e-310'],
  ]) {
    const c = [{t,x:100,y:100,v,p}];
    const w = [wire(600,60,800,60)];
    if (parallel) {
      c.push({t:'r',x:100,y:200,v:parallel});
      w.push(wire(60,100,60,200), wire(140,100,140,200));
    }
    open([...c,...healthy],w);
    dtk = 14;
    for (let i=0;i<3;i++) pump(100);
    assert.equal(farm.gs[0].status,SIMK.status.invalidParameters,JSON.stringify({t,v,p,parallel}));
    assert.equal(farm.gs[0].t,0);
    assert.ok(Number.isFinite(comps[0].val));
    assert.equal(farm.gs[1].status,SIMK.status.solved);
    assert.ok(comps.at(-2).av > 2.99);
    assert.ok(warn(dd,SPEC.S.invalidParametersMessage));
  }

  open([
    {t:'dc',x:100,y:100,v:'-3'}, {t:'dc',x:200,y:100,v:'0'},
    {t:'r',x:400,y:100,v:'0'}, {t:'gnd',x:100,y:140}, {t:'gnd',x:200,y:140},
  ]);
  pump(1);
  assert.ok(farm.gs.every(g=>g.status===SIMK.status.solved));
  assert.equal(comps[0].val,-3);
  assert.ok(Math.abs(comps[0].ix - 3e-9)<1e-15);
  assert.equal(comps[1].val,0);
  assert.equal(Math.abs(comps[1].ix),0);
  assert.equal(comps[2].val,SPEC.S.fallbackValue);
  assert.ok(warn(ds,SPEC.S.fallbackMessage));

  open([{t:'cs',x:100,y:100,v:'1e-9'},{t:'gnd',x:100,y:140}]);
  pump(1);
  const [source] = farm.gs;
  const accepted = source.t;
  assert.equal(source.status,SIMK.status.solved);
  source.send({k:'poke',gid:source.id,li:comps[0].li,d:{val:5e299}});
  dtk = 14;
  pump(1);
  assert.equal(source.status,SIMK.status.invalidParameters);
  assert.equal(source.t,accepted);
  assert.equal(source.x[0],1);
  assert.ok(warn(dd,SPEC.S.invalidParametersMessage));

  for (const kind of ['mo','vm']) {
    open([
      {t:'dc',x:100,y:100,v:'3'}, {t:'c',x:300,y:220,v:'1u'},
      {t:kind,x:500,y:340}, {t:'gnd',x:100,y:140},
    ], [wire(100,60,260,220),wire(100,60,460,340),wire(340,220,100,140),wire(540,340,100,140)]);
    pump(0.05);
    const [island] = farm.gs;
    const time = island.t, current = comps[0].ix;
    const fields = ['w','ang','av','sq'];
    const state = fields.map(key=>comps[2][key]);
    assert.equal(island.status,SIMK.status.solved);
    assert.equal(comps[1].vp,3);
    if (kind==='mo') island.send({k:'poke',gid:island.id,li:comps[2].li,d:{val:1e-320}});
    island.send({k:'poke',gid:island.id,li:comps[0].li,d:{val:kind==='mo'?5:1e160}});
    dtk = 14;
    pump(0.05);
    assert.equal(island.status,SIMK.status.invalidParameters,kind);
    assert.equal(island.t,time);
    assert.equal(island.x[island.loc.get(comps[0].na)-1],3);
    assert.equal(comps[0].ix,current);
    assert.equal(comps[1].vp,3);
    assert.deepEqual(fields.map(key=>comps[2][key]),state);
    assert.ok(warn(dd,SPEC.S.invalidParametersMessage));
  }

  open([
    {t:'cs',x:100,y:100,v:'1'}, {t:'cs',x:300,y:100,v:'1'},
    {t:'r',x:500,y:220,v:'1'}, {t:'gnd',x:100,y:140},
  ], [wire(100,60,300,60),wire(100,60,460,220),wire(300,140,100,140),wire(540,220,100,140)]);
  pump(0.05);
  const [parallel] = farm.gs;
  const time = parallel.t;
  assert.equal(parallel.status,SIMK.status.solved);
  for (const current of [5e299,9e299]) {
    for (const c of comps.slice(0,2)) parallel.send({k:'poke',gid:parallel.id,li:c.li,d:{val:current}});
    dtk = 14;
    pump(0.05);
    assert.equal(parallel.status,SIMK.status.invalidParameters);
    assert.equal(parallel.t,time);
    assert.ok(Math.abs(parallel.x[parallel.loc.get(comps[2].na)-1]-2)<1e-8);
    assert.ok(warn(dd,SPEC.S.invalidParametersMessage));
  }

  // Rust samples power on an island's fourth candidate step. Squaring 1e160
  // at the resistor then overflows, regardless of the healthy island's steps.
  open([
    {t:'dc',x:100,y:100,v:'1e160'}, {t:'r',x:300,y:220,v:'1'},
    {t:'gnd',x:100,y:140}, ...healthy,
  ], [wire(100,60,260,220),wire(340,220,100,140),wire(600,60,800,60)]);
  dtk = 0;
  let [overflowing, separate] = farm.gs;
  for (let step=1;step<=3;step++) {
    pump(0.05);
    assert.equal(overflowing.status,SIMK.status.solved,`candidate step ${step}`);
    assert.ok(Math.abs(overflowing.t-step*overflowing.dt)<1e-12);
    assert.equal(separate.t,overflowing.t);
  }
  const acceptedTime = overflowing.t, sourceCurrent = comps[0].ix;
  const power = comps[1].pw;
  const healthyTime = separate.t, meterReading = comps.at(-2).av;
  dtk = 14;
  pump(0.05);
  assert.equal(overflowing.status,SIMK.status.invalidParameters,'fourth candidate step');
  assert.equal(overflowing.acceptedSteps,3);
  assert.equal(overflowing.t,acceptedTime);
  assert.equal(overflowing.x[overflowing.loc.get(comps[0].na)-1],1e160);
  assert.equal(comps[0].ix,sourceCurrent);
  assert.equal(comps[1].pw,power);
  assert.equal(separate.status,SIMK.status.solved);
  assert.equal(separate.acceptedSteps,4);
  assert.ok(separate.t>healthyTime);
  assert.ok(comps.at(-2).av>meterReading);
  assert.ok(warn(dd,SPEC.S.invalidParametersMessage));

  // The rebuilt worker retries the same fourth candidate step.
  run = true;
  qs = 2;
  build();
  [overflowing, separate] = farm.gs;
  dtk = 14;
  pump(0.05);
  assert.equal(overflowing.status,SIMK.status.invalidParameters);
  assert.equal(overflowing.acceptedSteps,3);
  assert.equal(overflowing.t,acceptedTime);
  assert.equal(overflowing.x[overflowing.loc.get(comps[0].na)-1],1e160);
  assert.equal(comps[0].ix,sourceCurrent);
  assert.equal(comps[1].pw,power);
  assert.equal(separate.status,SIMK.status.solved);
  assert.ok(warn(dd,SPEC.S.invalidParametersMessage));
}

for (const mode of ['inline', 'worker']) {
  const context = schedulerContext();
  runInContext(script, context, { filename: 'CosLog-Y.html' });
  runInContext(`(${partialRecovery.toString()})(${JSON.stringify(mode)})`, context);
  console.log(`S1 partial recovery passed (${mode})`);
  runInContext(`(${parameterGuards.toString()})(${JSON.stringify(mode)})`, context);
  console.log(`S3 parameter and solve guards passed (${mode})`);
}
