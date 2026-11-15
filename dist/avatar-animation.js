// Rigid glTF node animation for the existing articulated Sentinel GLB.
// The mesh stays on the GPU; only one small node-transform texture changes per frame.
(function (root) {
  'use strict';

  const identity = () => new Float32Array([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]);
  function multiply(a, b) {
    const out = new Float32Array(16);
    for (let col = 0; col < 4; col++) for (let row = 0; row < 4; row++) {
      out[col * 4 + row] = a[row] * b[col * 4] + a[4 + row] * b[col * 4 + 1] +
        a[8 + row] * b[col * 4 + 2] + a[12 + row] * b[col * 4 + 3];
    }
    return out;
  }
  function invert(a) {
    const out = new Float32Array(16);
    const m = new Float64Array(32);
    for (let row = 0; row < 4; row++) for (let col = 0; col < 4; col++) {
      m[row * 8 + col] = a[col * 4 + row];
      m[row * 8 + col + 4] = row === col ? 1 : 0;
    }
    for (let pivot = 0; pivot < 4; pivot++) {
      let best = pivot;
      for (let row = pivot + 1; row < 4; row++)
        if (Math.abs(m[row * 8 + pivot]) > Math.abs(m[best * 8 + pivot])) best = row;
      if (Math.abs(m[best * 8 + pivot]) < 1e-10) return identity();
      if (best !== pivot) for (let col = 0; col < 8; col++) {
        const tmp = m[pivot * 8 + col];
        m[pivot * 8 + col] = m[best * 8 + col];
        m[best * 8 + col] = tmp;
      }
      const divisor = m[pivot * 8 + pivot];
      for (let col = 0; col < 8; col++) m[pivot * 8 + col] /= divisor;
      for (let row = 0; row < 4; row++) if (row !== pivot) {
        const factor = m[row * 8 + pivot];
        for (let col = 0; col < 8; col++) m[row * 8 + col] -= factor * m[pivot * 8 + col];
      }
    }
    for (let row = 0; row < 4; row++) for (let col = 0; col < 4; col++)
      out[col * 4 + row] = m[row * 8 + col + 4];
    return out;
  }
  function trs(t, q, s) {
    const [x, y, z, w] = q;
    const x2 = 2 * x, y2 = 2 * y, z2 = 2 * z;
    const xx = x * x2, xy = x * y2, xz = x * z2;
    const yy = y * y2, yz = y * z2, zz = z * z2;
    const wx = w * x2, wy = w * y2, wz = w * z2;
    return new Float32Array([
      (1 - yy - zz) * s[0], (xy + wz) * s[0], (xz - wy) * s[0], 0,
      (xy - wz) * s[1], (1 - xx - zz) * s[1], (yz + wx) * s[1], 0,
      (xz + wy) * s[2], (yz - wx) * s[2], (1 - xx - yy) * s[2], 0,
      t[0], t[1], t[2], 1,
    ]);
  }
  function mix(a, b, weight) { return a.map((value, i) => value + (b[i] - value) * weight); }
  function slerp(a, b, weight) {
    let dot = a.reduce((sum, value, i) => sum + value * b[i], 0);
    if (dot < 0) { b = b.map(value => -value); dot = -dot; }
    if (dot > 0.9995) {
      const q = mix(a, b, weight), length = Math.hypot(...q) || 1;
      return q.map(value => value / length);
    }
    const angle = Math.acos(Math.max(-1, Math.min(1, dot)));
    const sin = Math.sin(angle);
    const wa = Math.sin((1 - weight) * angle) / sin;
    const wb = Math.sin(weight * angle) / sin;
    return a.map((value, i) => value * wa + b[i] * wb);
  }
  function sample(channel, seconds) {
    const { times, values, components } = channel;
    if (!times.length) return null;
    const duration = times[times.length - 1];
    const time = duration > 0 ? seconds % duration : 0;
    let low = 0, high = times.length - 1;
    while (low < high) {
      const mid = (low + high + 1) >> 1;
      if (times[mid] <= time) low = mid;
      else high = mid - 1;
    }
    const first = Array.from(values.subarray(low * components, (low + 1) * components));
    if (low + 1 >= times.length) return first;
    const second = Array.from(values.subarray((low + 1) * components, (low + 2) * components));
    const span = times[low + 1] - times[low];
    const weight = span > 0 ? (time - times[low]) / span : 0;
    // The supplied Walk clip is authored with STEP keys. Interpolating its
    // continuous TRS channels avoids a visible pose snap each keyframe.
    return channel.path === 'rotation' ? slerp(first, second, weight) : mix(first, second, weight);
  }
  function create(gl, gltf, readAccessor, bindWorld, bounds, skinInfo = null) {
    const nodes = gltf.nodes || [];
    const jointCount = skinInfo?.skin?.joints?.length || 0;
    if (!nodes.length || nodes.length + jointCount > 512 || !gltf.animations?.length ||
        gl.getParameter(gl.MAX_VERTEX_TEXTURE_IMAGE_UNITS) < 1) return null;
    const clips = new Map();
    for (const animation of gltf.animations) {
      const channels = [];
      for (const channel of animation.channels || []) {
        const sampler = animation.samplers[channel.sampler];
        const path = channel.target?.path;
        if (!sampler || !['translation', 'rotation', 'scale'].includes(path)) continue;
        channels.push({ node: channel.target.node, path,
          times: readAccessor(sampler.input), values: readAccessor(sampler.output),
          components: path === 'rotation' ? 4 : 3 });
      }
      clips.set(animation.name || `clip-${clips.size}`, channels);
    }
    if (!clips.size) return null;
    const n = trs([-bounds.cx * bounds.scale, -bounds.minY * bounds.scale,
      -bounds.cz * bounds.scale], [0, 0, 0, 1], [bounds.scale, bounds.scale, bounds.scale]);
    const nInv = invert(n);
    const inverseBind = bindWorld.map(matrix => matrix ? invert(matrix) : identity());
    const rows = nodes.length + jointCount;
    const pixels = new Float32Array(rows * 16);
    for (let i = 0; i < rows; i++) pixels.set(identity(), i * 16);
    const worldByIndex = new Array(nodes.length);
    const inverseMeshBind = skinInfo ? invert(bindWorld[skinInfo.meshNode]) : null;
    const inverseJointBind = skinInfo?.skin?.inverseBindMatrices !== undefined ?
      readAccessor(skinInfo.skin.inverseBindMatrices) : null;
    const texture = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, texture);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    // Other render passes may have left an error; evaluate this allocation alone.
    for (let i = 0; i < 8 && gl.getError() !== gl.NO_ERROR; i++);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA32F, 4, rows, 0, gl.RGBA, gl.FLOAT, pixels);
    if (gl.getError() !== gl.NO_ERROR) { gl.deleteTexture(texture); return null; }
    let activeClip = clips.has('standing') ? 'standing' : clips.keys().next().value;
    let previousClip = activeClip, changedAt = 0;
    function pose(name, seconds) {
      const result = nodes.map(node => ({
        translation: node.translation || [0, 0, 0],
        rotation: node.rotation || [0, 0, 0, 1],
        scale: node.scale || [1, 1, 1],
      }));
      for (const channel of clips.get(name) || []) {
        if (result[channel.node]) result[channel.node][channel.path] = sample(channel, seconds);
      }
      return result;
    }
    function update(requestedClip, milliseconds) {
      // The supplied Walk clip is a two-key held pose. Re-time the animated
      // Run clip for walking until an authored walk cycle is available.
      const walking = requestedClip === 'Walk' && clips.has('Run') &&
        (!clips.has('Walk') || clips.get('Walk').every(channel => channel.times.length <= 2));
      const next = walking ? 'Run' : clips.has(requestedClip) ? requestedClip : activeClip;
      const playbackRate = walking ? 0.55 : requestedClip === 'Run' ? 1.1 : 1;
      if (next !== activeClip) {
        previousClip = activeClip;
        activeClip = next;
        changedAt = milliseconds;
      }
      const current = pose(activeClip, milliseconds * 0.001 * playbackRate);
      const blend = Math.min(1, (milliseconds - changedAt) / 180);
      if (blend < 1) {
        const prior = pose(previousClip, milliseconds * 0.001 * playbackRate);
        for (let i = 0; i < nodes.length; i++) {
          current[i].translation = mix(prior[i].translation, current[i].translation, blend);
          current[i].rotation = slerp(prior[i].rotation, current[i].rotation, blend);
          current[i].scale = mix(prior[i].scale, current[i].scale, blend);
        }
      }
      function visit(index, parent) {
        const node = nodes[index];
        if (!node) return;
        const p = current[index];
        const local = node.matrix ? node.matrix : trs(p.translation, p.rotation, p.scale);
        const world = multiply(parent, local);
        worldByIndex[index] = world;
        if (bindWorld[index]) {
          const delta = multiply(multiply(multiply(n, world), inverseBind[index]), nInv);
          pixels.set(delta, index * 16);
        }
        for (const child of node.children || []) visit(child, world);
      }
      for (const index of gltf.scenes?.[gltf.scene || 0]?.nodes || nodes.map((_, i) => i))
        visit(index, identity());
      if (skinInfo) for (let joint = 0; joint < jointCount; joint++) {
        const jointWorld = worldByIndex[skinInfo.skin.joints[joint]];
        if (!jointWorld) continue;
        const ibm = inverseJointBind ? inverseJointBind.subarray(joint * 16, joint * 16 + 16) : identity();
        const delta = multiply(multiply(multiply(multiply(n, jointWorld), ibm), inverseMeshBind), nInv);
        pixels.set(delta, (nodes.length + joint) * 16);
      }
      gl.bindTexture(gl.TEXTURE_2D, texture);
      gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, 4, rows, gl.RGBA, gl.FLOAT, pixels);
    }
    return { texture, update, clips: Array.from(clips.keys()), nodeNames: nodes.map(node => node.name || ''),
      skinJointNames: skinInfo ? skinInfo.skin.joints.map(index => nodes[index]?.name || '') : [],
      nodeMatrix(index) { return Array.from(pixels.subarray(index * 16, index * 16 + 16)); } };
  }
  root.AvatarAnimation = { create, _test: { identity, multiply, invert, trs, slerp, sample } };
})(typeof window === 'undefined' ? globalThis : window);
