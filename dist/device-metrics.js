// Opt-in main-thread frame cadence recorder for phone and Quest route review.
(() => {
  if (new URLSearchParams(location.search).get('deviceMetrics') !== '1') return;
  const stages = ['globe', 'descent', 'hangar', 'fortress', 'office', 'dungeon', 'flight', 'landing', 'complete'];
  const started = performance.now();
  const samples = [];
  const marks = [];
  const maxSamples = 60000;
  let lastFrame = 0;
  let droppedSamples = 0;
  let running = true;
  let panelOpen = false;
  const root = document.createElement('div');
  root.style.cssText = 'position:fixed;right:12px;top:12px;z-index:2147483647;font:12px system-ui;color:#eaffff;pointer-events:none';
  root.innerHTML = `<button type="button" id="device-metrics-toggle" style="pointer-events:auto;background:#102a38;color:#eaffff;border:1px solid #27cfe5;border-radius:8px;padding:9px">Metrics</button>
    <div id="device-metrics-panel" hidden style="pointer-events:auto;margin-top:5px;padding:10px;background:#081b29ee;border:1px solid #27cfe5;border-radius:8px;max-width:240px">
      <div id="device-metrics-readout">Waiting for frames</div>
      <label>Route stage <select id="device-metrics-stage"></select></label>
      <button type="button" id="device-metrics-mark">Mark</button>
      <button type="button" id="device-metrics-export">Save JSON</button>
      <button type="button" id="device-metrics-stop">Stop</button>
      <small style="display:block;margin-top:5px">Main-thread frame intervals, not GPU time. Memory only where the browser exposes it.</small>
    </div>`;
  document.body.append(root);
  const panel = root.querySelector('#device-metrics-panel');
  const readout = root.querySelector('#device-metrics-readout');
  const select = root.querySelector('#device-metrics-stage');
  for (const stage of stages) select.add(new Option(stage, stage));
  root.querySelector('#device-metrics-toggle').onclick = () => {
    panelOpen = !panelOpen;
    panel.hidden = !panelOpen;
  };
  root.querySelector('#device-metrics-mark').onclick = () => {
    marks.push({stage: select.value, elapsedMs: Math.round(performance.now() - started)});
    select.selectedIndex = Math.min(select.selectedIndex + 1, stages.length - 1);
    refresh();
  };
  root.querySelector('#device-metrics-stop').onclick = event => {
    running = !running;
    lastFrame = 0;
    event.target.textContent = running ? 'Stop' : 'Resume';
  };
  const percentile = (sorted, p) => sorted.length ? sorted[Math.ceil(sorted.length * p) - 1] : null;
  const summarize = values => {
    const sorted = [...values].sort((a, b) => a - b);
    return {count: sorted.length, p50Ms: percentile(sorted, 0.5), p95Ms: percentile(sorted, 0.95),
      maxMs: sorted.at(-1) ?? null, over50Ms: sorted.filter(value => value > 50).length};
  };
  const memory = () => {
    const value = performance.memory?.usedJSHeapSize;
    return Number.isFinite(value) ? value : null;
  };
  let peakHeapBytes = memory();
  const report = () => {
    const boundaries = [{stage: 'start', elapsedMs: 0}, ...marks,
      {stage: 'end', elapsedMs: Math.round(performance.now() - started)}];
    return {
      scope: 'local browser main-thread cadence; not GPU frame time or process peak memory',
      capturedUtc: new Date().toISOString(), userAgent: navigator.userAgent,
      viewport: {width: innerWidth, height: innerHeight, dpr: devicePixelRatio},
      url: location.origin + location.pathname,
      durationMs: boundaries.at(-1).elapsedMs, peakJsHeapBytes: peakHeapBytes,
      droppedSamples, marks,
      overall: summarize(samples.map(sample => sample.ms)),
      stages: boundaries.slice(0, -1).map((entry, index) => ({
        stage: entry.stage, startMs: entry.elapsedMs, endMs: boundaries[index + 1].elapsedMs,
        frames: summarize(samples.filter(sample => sample.at >= entry.elapsedMs &&
          sample.at < boundaries[index + 1].elapsedMs).map(sample => sample.ms))
      }))
    };
  };
  root.querySelector('#device-metrics-export').onclick = () => {
    const blob = new Blob([JSON.stringify(report(), null, 2) + '\n'], {type: 'application/json'});
    const link = document.createElement('a');
    link.href = URL.createObjectURL(blob);
    link.download = `heavenlybound-device-route-${Date.now()}.json`;
    link.click();
    setTimeout(() => URL.revokeObjectURL(link.href), 1000);
  };
  function refresh() {
    const summary = summarize(samples.slice(-300).map(sample => sample.ms));
    readout.textContent = `${summary.count} recent frames · p50 ${summary.p50Ms ?? '—'} ms · p95 ${summary.p95Ms ?? '—'} ms · >50 ms ${summary.over50Ms} · marks ${marks.length}`;
  }
  function frame(now) {
    if (running) {
      if (lastFrame) {
        if (samples.length === maxSamples) { samples.shift(); droppedSamples++; }
        samples.push({at: Math.round(now - started), ms: Math.round((now - lastFrame) * 100) / 100});
      }
      lastFrame = now;
      const used = memory();
      if (used !== null) peakHeapBytes = Math.max(peakHeapBytes ?? 0, used);
      if (panelOpen && samples.length % 60 === 0) refresh();
    }
    requestAnimationFrame(frame);
  }
  requestAnimationFrame(frame);
  window.HeavenlyBoundDeviceMetrics = {report};
})();
