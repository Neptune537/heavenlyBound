const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');

const html = fs.readFileSync(path.join(__dirname, '../dist/index.html'), 'utf8');

function extractBlock(startMarker, endMarker) {
  const start = html.indexOf(startMarker);
  assert.notEqual(start, -1, `missing marker: ${startMarker}`);
  const end = html.indexOf(endMarker, start);
  assert.notEqual(end, -1, `missing end marker after ${startMarker}: ${endMarker}`);
  return html.slice(start, end);
}

const mat4LookAtSrc = extractBlock(
  '    function mat4LookAt(',
  '    function mat4Multiply('
);
const updateGlobeCameraSrc = extractBlock(
  '    function updateGlobeCamera(',
  '    function positionAtlantisPin('
);
const pointerBlockSrc = extractBlock(
  '    let invertControls',
  '    // Tactical Keyboard Shortcuts'
);
const locomotionBlockSrc = extractBlock(
  '        // Process player WASD locomotion for SimReady avatar',
  '        if (atlantisGround && !atlantisDart) {'
);
const lodAndIkSrc = extractBlock(
  '    function selectAvatarLodTier(',
  '    // Renders an articulated 13-bone humanoid'
);
const combatTechSrc = extractBlock(
  '    const ELEMENTAL_COMBAT_TECHNIQUES =',
  '\nfunction fireElementalProjectile()'
);

const combatCalls = [];
const listeners = new Map();
const context = vm.createContext({
  Math,
  Float32Array,
  Object,
  performance: { now: () => 1000 },
  TRAVEL_SPEED_SCALES: { Walk: 9.5, Run: 14 },
  currentTravelMode: 'Walk',
  keysDown: {},
  dt: 0.05,
  atlantisDart: null,
  atlantisGround: true,
  atlantisDungeonFloor: 0,
  atlantisCameraYaw: Math.PI,
  atlantisCameraPitch: Math.atan2(0.6, 5.2),
  atlantisSurface: {
    dungeon: { clearPath: () => 1 },
    fortress: { clearPath: () => 1 },
    dartPad: { blocked: false },
  },
  cameraRegime: 'avatar',
  fpsYaw: 0,
  fpsPitch: 0,
  isDrivingRover: false,
  isFiringWeapon: false,
  wasmExports: null,
  engineTelemetry: null,
  footmanPos: { x: 0, y: 10, z: 0 },
  footmanHeading: Math.PI,
  playerElementalSeal: 'Water',
  avatarTurnClip: 'TurnRight',
  avatarTurnUntil: 0,
  avatarGestureUntil: 0,
  activeDualQuatClipName: 'standing',
  terrainHeight: () => 10,
  mat4Model: () => new Float32Array(16),
  mat4ModelArticulated: () => new Float32Array(16),
  submitCombatIntent: (element, skill, target, posX, posZ) => {
    combatCalls.push({ element, skill, target, posX, posZ });
  },
  xrSession: null,
  tacticalMapOpen: false,
  homeFlight: null,
  warehouseApproach: null,
  globeTheta: 0,
  globePhi: Math.PI / 2,
  globeDistance: 320,
  clampGlobeDistance: d => Math.max(120, Math.min(900, d)),
  camPos: { x: 0, y: 0, z: 0 },
  camLook: { x: 0, y: 0, z: 0 },
  handleGroundTap() {},
  canvas: {
    clientHeight: 900,
    setPointerCapture() {},
    addEventListener(name, handler) {
      listeners.set('canvas:' + name, handler);
    },
  },
  window: {
    addEventListener(name, handler) {
      listeners.set('window:' + name, handler);
    },
  },
});

vm.runInContext(
  `${mat4LookAtSrc}\n${updateGlobeCameraSrc}\n${pointerBlockSrc}\n${lodAndIkSrc}\n${combatTechSrc}\n` +
    `function stepLocomotionForTest() {\n${locomotionBlockSrc}\n}`,
  context
);

function cameraBasisForYaw(yaw) {
  const eye = { x: -Math.sin(yaw) * 5.2, y: 12.4, z: -Math.cos(yaw) * 5.2 };
  const center = { x: 0, y: 11.8, z: 0 };
  const view = context.mat4LookAt(eye, center, { x: 0, y: 1, z: 0 });
  const rightLen = Math.hypot(view[0], view[8]) || 1;
  const fwdLen = Math.hypot(-view[2], -view[10]) || 1;
  return {
    view,
    right: { x: view[0] / rightLen, z: view[8] / rightLen },
    forward: { x: -view[2] / fwdLen, z: -view[10] / fwdLen },
  };
}

function measureStep({ regime, ground, camYaw, fYaw, startHeading, keys }) {
  context.cameraRegime = regime;
  context.atlantisGround = ground;
  context.atlantisCameraYaw = camYaw;
  context.fpsYaw = fYaw;
  context.footmanPos = { x: 0, y: 10, z: 0 };
  context.footmanHeading = startHeading;
  context.avatarTurnUntil = 0;
  context.keysDown = { ...keys };
  context.stepLocomotionForTest();
  const dx = context.footmanPos.x;
  const dz = context.footmanPos.z;
  const dist = Math.hypot(dx, dz) || 1;
  return {
    dx: dx / dist,
    dz: dz / dist,
    heading: context.footmanHeading,
    turnClip: context.avatarTurnClip,
    turnUntil: context.avatarTurnUntil,
  };
}

// 1. Verify WASD & Arrow keys relative to actual mat4LookAt screen axes across yaws.
for (const yaw of [Math.PI, 0, Math.PI / 2, -Math.PI / 2, 0.73]) {
  const { right, forward } = cameraBasisForYaw(yaw);

  const moveRightD = measureStep({ regime: 'avatar', ground: true, camYaw: yaw, fYaw: yaw, startHeading: yaw, keys: { d: true } });
  assert.ok(moveRightD.dx * right.x + moveRightD.dz * right.z > 0.999, `D must move +camRight at yaw=${yaw}`);
  assert.ok(Math.abs(moveRightD.dx * forward.x + moveRightD.dz * forward.z) < 1e-6, `D must not move forward/back at yaw=${yaw}`);

  const moveRightArrow = measureStep({ regime: 'avatar', ground: true, camYaw: yaw, fYaw: yaw, startHeading: yaw, keys: { arrowright: true } });
  assert.ok(moveRightArrow.dx * right.x + moveRightArrow.dz * right.z > 0.999, `ArrowRight must move +camRight at yaw=${yaw}`);

  const moveLeftA = measureStep({ regime: 'avatar', ground: true, camYaw: yaw, fYaw: yaw, startHeading: yaw, keys: { a: true } });
  assert.ok(moveLeftA.dx * right.x + moveLeftA.dz * right.z < -0.999, `A must move -camRight at yaw=${yaw}`);

  const moveLeftArrow = measureStep({ regime: 'avatar', ground: true, camYaw: yaw, fYaw: yaw, startHeading: yaw, keys: { arrowleft: true } });
  assert.ok(moveLeftArrow.dx * right.x + moveLeftArrow.dz * right.z < -0.999, `ArrowLeft must move -camRight at yaw=${yaw}`);

  const moveFwdW = measureStep({ regime: 'avatar', ground: true, camYaw: yaw, fYaw: yaw, startHeading: yaw, keys: { w: true } });
  assert.ok(moveFwdW.dx * forward.x + moveFwdW.dz * forward.z > 0.999, `W must move +camForward at yaw=${yaw}`);

  const moveBackS = measureStep({ regime: 'avatar', ground: true, camYaw: yaw, fYaw: yaw, startHeading: yaw, keys: { s: true } });
  assert.ok(moveBackS.dx * forward.x + moveBackS.dz * forward.z < -0.999, `S must move -camForward at yaw=${yaw}`);

  const moveFwdRightWD = measureStep({ regime: 'avatar', ground: true, camYaw: yaw, fYaw: yaw, startHeading: yaw, keys: { w: true, d: true } });
  assert.ok(moveFwdRightWD.dx * forward.x + moveFwdRightWD.dz * forward.z > 0.7, `W+D has forward component at yaw=${yaw}`);
  assert.ok(moveFwdRightWD.dx * right.x + moveFwdRightWD.dz * right.z > 0.7, `W+D has right component at yaw=${yaw}`);

  // FPS mode must strafe relative to fpsYaw, with D moving right and A moving left.
  const fpsD = measureStep({ regime: 'fps', ground: true, camYaw: 0, fYaw: yaw, startHeading: yaw, keys: { d: true } });
  assert.ok(fpsD.dx * right.x + fpsD.dz * right.z > 0.999, `FPS D must strafe +camRight at fpsYaw=${yaw}`);
  const fpsA = measureStep({ regime: 'fps', ground: true, camYaw: 0, fYaw: yaw, startHeading: yaw, keys: { a: true } });
  assert.ok(fpsA.dx * right.x + fpsA.dz * right.z < -0.999, `FPS A must strafe -camRight at fpsYaw=${yaw}`);
}

// 2. Non-Atlantis ground mode (baseYaw = 0 facing +Z).
{
  const { right } = cameraBasisForYaw(0);
  const nonAtlD = measureStep({ regime: 'avatar', ground: false, camYaw: Math.PI, fYaw: 0, startHeading: 0, keys: { d: true } });
  assert.ok(nonAtlD.dx * right.x + nonAtlD.dz * right.z > 0.999, 'Non-Atlantis D moves screen right');
  const nonAtlA = measureStep({ regime: 'avatar', ground: false, camYaw: Math.PI, fYaw: 0, startHeading: 0, keys: { a: true } });
  assert.ok(nonAtlA.dx * right.x + nonAtlA.dz * right.z < -0.999, 'Non-Atlantis A moves screen left');
}

// 3. Turn animation clip matches clockwise (right) vs counter-clockwise (left) heading change.
{
  const turnRight = measureStep({ regime: 'avatar', ground: true, camYaw: Math.PI, fYaw: Math.PI, startHeading: Math.PI, keys: { d: true } });
  assert.equal(turnRight.turnClip, 'TurnRight', 'turning clockwise (D) plays TurnRight');
  const turnLeft = measureStep({ regime: 'avatar', ground: true, camYaw: Math.PI, fYaw: Math.PI, startHeading: Math.PI, keys: { a: true } });
  assert.equal(turnLeft.turnClip, 'TurnLeft', 'turning counter-clockwise (A) plays TurnLeft');
}

// 4. Atlantis walking horizontal mouse drag (natural vs inverted).
function dragCanvasHorizontal(dx) {
  listeners.get('canvas:pointerdown')({ button: 0, isPrimary: true, pointerId: 7, clientX: 400, clientY: 300 });
  listeners.get('window:pointermove')({ pointerId: 7, buttons: 1, clientX: 400 + dx, clientY: 300 });
  listeners.get('window:pointerup')({ pointerId: 7 });
}

{
  context.cameraRegime = 'avatar';
  context.atlantisGround = true;
  context.atlantisDart = null;
  context.xrSession = null;
  context.tacticalMapOpen = false;
  context.atlantisCameraYaw = Math.PI;
  vm.runInContext('invertControls = false;', context);

  const initialRight = cameraBasisForYaw(context.atlantisCameraYaw).right;
  dragCanvasHorizontal(40);
  const afterForward = cameraBasisForYaw(context.atlantisCameraYaw).forward;
  assert.ok(
    afterForward.x * initialRight.x + afterForward.z * initialRight.z > 0.05,
    'Dragging mouse right turns Atlantis walking view right'
  );

  vm.runInContext('invertControls = true;', context);
  context.atlantisCameraYaw = Math.PI;
  dragCanvasHorizontal(40);
  const invertedForward = cameraBasisForYaw(context.atlantisCameraYaw).forward;
  assert.ok(
    invertedForward.x * initialRight.x + invertedForward.z * initialRight.z < -0.05,
    'invertControls reverses Atlantis horizontal drag cleanly'
  );
}

// 5. Orbital globe horizontal mouse drag moves grabbed surface point toward cursor.
function projectPointViewX(view, pt) {
  return view[0] * pt.x + view[4] * pt.y + view[8] * pt.z + view[12];
}

{
  context.atlantisGround = false;
  context.cameraRegime = 'globe';
  context.homeFlight = null;
  context.warehouseApproach = null;
  context.globeTheta = 0;
  context.globePhi = Math.PI / 2;
  context.globeDistance = 320;
  vm.runInContext('invertControls = false;', context);
  context.updateGlobeCamera();

  const surfaceRadius = 180;
  const frontPoint = { x: 0, y: 0, z: surfaceRadius };
  dragCanvasHorizontal(50);
  const viewAfterRightDrag = context.mat4LookAt(context.camPos, context.camLook, { x: 0, y: 1, z: 0 });
  assert.ok(
    projectPointViewX(viewAfterRightDrag, frontPoint) > 0,
    'Dragging mouse right shifts the grabbed globe point right on screen'
  );

  vm.runInContext('invertControls = true;', context);
  context.globeTheta = 0;
  context.updateGlobeCamera();
  dragCanvasHorizontal(50);
  const viewAfterInvertedDrag = context.mat4LookAt(context.camPos, context.camLook, { x: 0, y: 1, z: 0 });
  assert.ok(
    projectPointViewX(viewAfterInvertedDrag, frontPoint) < 0,
    'invertControls reverses globe horizontal drag cleanly'
  );
}

// 6. Avatar distance LOD tier selection (LOD0 / LOD1 / LOD2).
assert.equal(context.selectAvatarLodTier(10), 'lod0', '10m distance selects LOD0');
assert.equal(context.selectAvatarLodTier(45), 'lod1', '45m distance selects LOD1');
assert.equal(context.selectAvatarLodTier(95), 'lod2', '95m distance selects LOD2');

// 7. Per-foot terrain contact IK maintains foot clearance on sloped terrain.
{
  context.atlantisDungeonFloor = 0;
  context.terrainHeight = (x, z) => 10 + x * 0.4 + z * 0.25;
  const ik = context.computeAvatarFootIk(4, -2, 0.5, 6.0, 1200);
  assert.ok(ik.footClearance >= Math.min(ik.leftFootY, ik.rightFootY), 'foot clearance stays >= lowest foot height on slope');
  assert.notEqual(ik.leftFootY, ik.rightFootY, 'sloped terrain produces distinct left and right foot samples');
  assert.ok(Math.abs(ik.pitch) > 0 && Math.abs(ik.roll) > 0, 'foot IK computes pitch and roll on slope');
  context.terrainHeight = () => 10;
}

// 8. 4-Club Elemental Martial Combat techniques enforce cooldown, stamina, and Earth ground rule.
{
  context.atlantisDart = { altitude: 50 };
  const airborneEarth = context.executeElementalTechnique('Earth', null, 5000);
  assert.equal(airborneEarth.accepted, false, 'Earth techniques are blocked while airborne in Dart');

  context.atlantisDart = null;
  const waterOk = context.executeElementalTechnique('Water', null, 5000);
  assert.equal(waterOk.accepted, true);
  assert.equal(waterOk.skill, 'counter');
  assert.equal(combatCalls.at(-1).element, 'water');

  const waterCooldown = context.executeElementalTechnique('Water', null, 5100);
  assert.equal(waterCooldown.accepted, false, 'rapid repeat within cooldown is rejected');

  const waterAfterCd = context.executeElementalTechnique('Water', null, 5600);
  assert.equal(waterAfterCd.accepted, true, 'technique succeeds after cooldown expires');

  // Exhaust stamina across sequential casts
  vm.runInContext('playerStamina = 5;', context);
  const lowStam = context.executeElementalTechnique('Fire', null, 7000);
  assert.equal(lowStam.accepted, false, 'technique rejects when stamina is below staminaCost');
}

console.log('WASD, Arrow, FPS strafe, TurnLeft/TurnRight clip, mouse drag, LODs, foot IK, and 4-club combat tests passed.');
