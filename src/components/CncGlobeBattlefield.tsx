import React, { useRef, useEffect, useState, useCallback } from 'react';
import * as THREE from 'three';
import { CncGameStateEngine } from '../services/gameState';
import { LiveUnit, LiveBuilding } from '../types/game';
import { worldXYToSphere, sphereToWorldXY, GLOBE_RADIUS, orientOnSphere } from '../services/globeUtils';
import { Locate, Compass, Car, Footprints, Home, LogOut, Eye, Wifi, Plane, Crosshair } from 'lucide-react';
import { soundManager } from '../services/sound';
import { TeamCommsTransceiver } from './TeamCommsTransceiver';
import { CyanNetworkMonitor } from './CyanNetworkMonitor';

interface CncGlobeBattlefieldProps {
  engine: CncGameStateEngine;
  onRefresh: () => void;
  cameraTarget?: { x: number; y: number; id: number } | null;
  onEnterBunkerMode?: () => void;
}

export const CncGlobeBattlefield: React.FC<CncGlobeBattlefieldProps> = ({
  engine,
  onRefresh,
  cameraTarget,
  onEnterBunkerMode,
}) => {
  const mountRef = useRef<HTMLDivElement | null>(null);

  // Mutable refs to decouple high-frequency 60 FPS WebGL render loop from React state re-renders
  const engineRef = useRef<CncGameStateEngine>(engine);
  engineRef.current = engine;
  const onRefreshRef = useRef(onRefresh);
  onRefreshRef.current = onRefresh;
  const onEnterBunkerModeRef = useRef(onEnterBunkerMode);
  onEnterBunkerModeRef.current = onEnterBunkerMode;

  const [showCyanNetModal, setShowCyanNetModal] = useState<boolean>(false);

  // Nearby Structure Detection
  const nearbyStructure = engine.getNearbyStructureForPlayer(90);

  const handleEnterBuilding = useCallback((bldg: LiveBuilding) => {
    engineRef.current.enterBuilding(bldg);
    onRefreshRef.current();
    onEnterBunkerModeRef.current?.();
  }, []);

  // Camera Orbit angles & distance
  const orbitRef = useRef<{
    theta: number;
    phi: number;
    distance: number;
    targetDistance: number;
  }>({
    theta: 0.8,
    phi: 1.2,
    distance: 260,
    targetDistance: 260,
  });

  const isMouseDownRef = useRef<boolean>(false);
  const mouseButtonRef = useRef<number>(0);
  const lastMousePosRef = useRef<{ x: number; y: number }>({ x: 0, y: 0 });
  const hasDraggedRef = useRef<boolean>(false);
  const hoverPointRef = useRef<THREE.Vector3 | null>(null);

  const [isPlayerOccluded, setIsPlayerOccluded] = useState<boolean>(false);
  const isOccludedRef = useRef<boolean>(false);

  // Smoothly center camera on player unit
  const centerOnPlayer = useCallback(() => {
    const loc = engineRef.current.playerLocation;
    if (!loc) return;

    soundManager.playSelect();
    const pos = worldXYToSphere(loc.x, loc.y);
    const norm = pos.clone().normalize();

    const phi = Math.acos(Math.max(-1, Math.min(1, norm.y)));
    const theta = Math.atan2(norm.x, norm.z);

    orbitRef.current.phi = phi;
    orbitRef.current.theta = theta;
    orbitRef.current.targetDistance = 180;
  }, []);

  // Jump camera when cameraTarget prop changes
  useEffect(() => {
    if (cameraTarget) {
      const pos = worldXYToSphere(cameraTarget.x, cameraTarget.y);
      const norm = pos.clone().normalize();
      const phi = Math.acos(Math.max(-1, Math.min(1, norm.y)));
      const theta = Math.atan2(norm.x, norm.z);
      orbitRef.current.phi = phi;
      orbitRef.current.theta = theta;
      orbitRef.current.targetDistance = 190;
    }
  }, [cameraTarget]);

  // Spacebar to center on player, E to enter/exit building
  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if ((e.target as HTMLElement).tagName === 'INPUT') return;
      const key = e.key.toLowerCase();
      if (key === ' ' || key === 'spacebar' || key === 'c') {
        e.preventDefault();
        centerOnPlayer();
      } else if (key === 'e') {
        const eng = engineRef.current;
        if (eng.playerPresence.mode === 'garrison') {
          eng.exitBuilding();
          onRefreshRef.current();
        } else {
          const struct = eng.getNearbyStructureForPlayer(90);
          if (struct) {
            handleEnterBuilding(struct);
          } else if (eng.playerPresence.mode === 'vehicle') {
            eng.disembarkPlayer();
            onRefreshRef.current();
          }
        }
      }
    };
    window.addEventListener('keydown', handleKeyDown);
    return () => window.removeEventListener('keydown', handleKeyDown);
  }, [centerOnPlayer, handleEnterBuilding]);

  // Three.js Mount & Persistent 60 FPS Render Loop
  useEffect(() => {
    const container = mountRef.current;
    if (!container) return;

    const width = container.clientWidth || window.innerWidth;
    const height = container.clientHeight || window.innerHeight;

    // 1. Scene, Camera, WebGL Renderer
    const scene = new THREE.Scene();
    scene.background = new THREE.Color(0x040810);

    const camera = new THREE.PerspectiveCamera(45, width / height, 1, 3000);
    const renderer = new THREE.WebGLRenderer({ antialias: true, alpha: false, powerPreference: 'high-performance' });
    renderer.setSize(width, height);
    renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
    container.innerHTML = '';
    container.appendChild(renderer.domElement);

    // 2. Celestial Starfield Background
    const starCount = 1000;
    const starGeo = new THREE.BufferGeometry();
    const starPositions = new Float32Array(starCount * 3);
    for (let i = 0; i < starCount * 3; i += 3) {
      const u = Math.random() * 2 - 1;
      const th = Math.random() * Math.PI * 2;
      const r = 800 + Math.random() * 600;
      starPositions[i] = r * Math.sqrt(1 - u * u) * Math.cos(th);
      starPositions[i + 1] = r * u;
      starPositions[i + 2] = r * Math.sqrt(1 - u * u) * Math.sin(th);
    }
    starGeo.setAttribute('position', new THREE.BufferAttribute(starPositions, 3));
    const starMat = new THREE.PointsMaterial({ color: 0x90e0ef, size: 2.0, transparent: true, opacity: 0.75 });
    scene.add(new THREE.Points(starGeo, starMat));

    // 3. Lighting
    scene.add(new THREE.AmbientLight(0x223344, 1.3));
    const sunLight = new THREE.DirectionalLight(0xffffff, 2.5);
    sunLight.position.set(300, 400, 300);
    scene.add(sunLight);
    const fillLight = new THREE.DirectionalLight(0x00e5ff, 0.8);
    fillLight.position.set(-200, -100, -200);
    scene.add(fillLight);

    // 4. Fluoridian Globe (Planet Mesh)
    const globeGroup = new THREE.Group();
    scene.add(globeGroup);

    // Dark obsidian planetary crust
    const coreGeo = new THREE.SphereGeometry(GLOBE_RADIUS, 64, 64);
    const coreMat = new THREE.MeshStandardMaterial({
      color: 0x09121f,
      roughness: 0.65,
      metalness: 0.45,
    });
    const coreMesh = new THREE.Mesh(coreGeo, coreMat);
    globeGroup.add(coreMesh);

    // Coordinate Grid (Latitude / Longitude)
    const gridGeo = new THREE.SphereGeometry(GLOBE_RADIUS + 0.35, 36, 24);
    const gridMat = new THREE.MeshBasicMaterial({
      color: 0x00e5ff,
      wireframe: true,
      transparent: true,
      opacity: 0.22,
    });
    globeGroup.add(new THREE.Mesh(gridGeo, gridMat));

    // Procedural Landmass Plates
    const continentsGroup = new THREE.Group();
    globeGroup.add(continentsGroup);
    const landMat = new THREE.MeshStandardMaterial({ color: 0x122438, roughness: 0.5, metalness: 0.3 });
    const plateLocations = [
      { lat: 0.2, lon: 0.4, r: 35 },
      { lat: -0.3, lon: -0.6, r: 40 },
      { lat: 0.4, lon: -1.2, r: 30 },
      { lat: -0.1, lon: 1.8, r: 38 },
      { lat: 0.6, lon: 2.4, r: 25 },
      { lat: -0.5, lon: 0.8, r: 32 },
    ];
    plateLocations.forEach(p => {
      const plateGeo = new THREE.CylinderGeometry(p.r, p.r * 1.05, 1.2, 16);
      const plateMesh = new THREE.Mesh(plateGeo, landMat);
      const pos = new THREE.Vector3(
        GLOBE_RADIUS * Math.cos(p.lat) * Math.sin(p.lon),
        -GLOBE_RADIUS * Math.sin(p.lat),
        GLOBE_RADIUS * Math.cos(p.lat) * Math.cos(p.lon)
      );
      orientOnSphere(plateMesh, pos, 0);
      continentsGroup.add(plateMesh);
    });

    // Glowing Atmospheric Halo
    const atmoGeo = new THREE.SphereGeometry(GLOBE_RADIUS + 5.5, 64, 64);
    const atmoMat = new THREE.ShaderMaterial({
      vertexShader: `
        varying vec3 vNormal;
        void main() {
          vNormal = normalize(normalMatrix * normal);
          gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
        }
      `,
      fragmentShader: `
        varying vec3 vNormal;
        void main() {
          float intensity = pow(0.68 - dot(vNormal, vec3(0, 0, 1.0)), 2.5);
          gl_FragColor = vec4(0.0, 0.9, 1.0, 1.0) * intensity * 0.9;
        }
      `,
      side: THREE.BackSide,
      blending: THREE.AdditiveBlending,
      transparent: true,
    });
    scene.add(new THREE.Mesh(atmoGeo, atmoMat));

    // 5. Persistent Entity Groups on Globe
    const crystalsGroup = new THREE.Group();
    globeGroup.add(crystalsGroup);
    const buildingsGroup = new THREE.Group();
    globeGroup.add(buildingsGroup);
    const unitsGroup = new THREE.Group();
    globeGroup.add(unitsGroup);
    const projectilesGroup = new THREE.Group();
    globeGroup.add(projectilesGroup);
    const fxGroup = new THREE.Group();
    globeGroup.add(fxGroup);

    // Blueprint Ghost Mesh
    const ghostGeo = new THREE.BoxGeometry(10, 6, 8);
    const ghostMat = new THREE.MeshBasicMaterial({ color: 0x00ff9d, wireframe: true, transparent: true, opacity: 0.7 });
    const ghostMesh = new THREE.Mesh(ghostGeo, ghostMat);
    ghostMesh.visible = false;
    globeGroup.add(ghostMesh);

    // Initial Aether Crystals on Globe
    const crystalGeo = new THREE.OctahedronGeometry(2.4, 0);
    const crystalMat = new THREE.MeshBasicMaterial({ color: 0x00e5ff });
    for (const spot of engineRef.current.metalSpots) {
      const pos = worldXYToSphere(spot.x, spot.y);
      const crystalMesh = new THREE.Mesh(crystalGeo, crystalMat);
      orientOnSphere(crystalMesh, pos, 0);
      crystalsGroup.add(crystalMesh);
    }

    // 6. SHARED GEOMETRIES & MATERIALS FOR 60 FPS ZERO-ALLOCATION POOLING
    const hullGeo = new THREE.BoxGeometry(4.5, 2.2, 7.5);
    const turretGeo = new THREE.CylinderGeometry(1.6, 1.8, 1.4, 8);
    const barrelGeo = new THREE.CylinderGeometry(0.35, 0.35, 5, 8);
    const barrelMat = new THREE.MeshBasicMaterial({ color: 0x1f2937 });

    const pilotedHullMat = new THREE.MeshStandardMaterial({ color: 0x0284c7, metalness: 0.5, roughness: 0.4 });
    const friendlyHullMat = new THREE.MeshStandardMaterial({ color: 0x2563eb, metalness: 0.5, roughness: 0.4 });
    const enemyHullMat = new THREE.MeshStandardMaterial({ color: 0xdc2626, metalness: 0.5, roughness: 0.4 });

    const pilotedTurretMat = new THREE.MeshStandardMaterial({ color: 0x0369a1 });
    const friendlyTurretMat = new THREE.MeshStandardMaterial({ color: 0x1d4ed8 });
    const enemyTurretMat = new THREE.MeshStandardMaterial({ color: 0x991b1b });

    const beaconBeamGeo = new THREE.CylinderGeometry(0.5, 0.5, 34, 8);
    const beaconBeamMat = new THREE.MeshBasicMaterial({ color: 0x00ff9d, transparent: true, opacity: 0.85 });
    const chevronGeo = new THREE.ConeGeometry(1.6, 2.8, 4);
    const chevronMat = new THREE.MeshBasicMaterial({ color: 0x00ff9d });
    const selectRingGeo = new THREE.RingGeometry(4.5, 4.9, 20);
    const selectRingMat = new THREE.MeshBasicMaterial({ color: 0x00e5ff, side: THREE.DoubleSide });

    // Soldier 3D Model Geometries & Materials
    const footObj = new THREE.Group();
    footObj.visible = false;
    const legMat = new THREE.MeshStandardMaterial({ color: 0x1e293b });
    const lLeg = new THREE.Mesh(new THREE.BoxGeometry(0.7, 2.2, 0.7), legMat);
    lLeg.position.set(-0.55, 1.1, 0);
    footObj.add(lLeg);
    const rLeg = new THREE.Mesh(new THREE.BoxGeometry(0.7, 2.2, 0.7), legMat);
    rLeg.position.set(0.55, 1.1, 0);
    footObj.add(rLeg);
    const torso = new THREE.Mesh(new THREE.BoxGeometry(1.8, 2.4, 1.2), pilotedHullMat);
    torso.position.set(0, 3.1, 0);
    footObj.add(torso);
    const head = new THREE.Mesh(new THREE.SphereGeometry(0.85, 8, 8), new THREE.MeshStandardMaterial({ color: 0x0f172a }));
    head.position.set(0, 4.8, 0);
    const visor = new THREE.Mesh(new THREE.BoxGeometry(0.75, 0.3, 0.5), new THREE.MeshBasicMaterial({ color: 0x00ff9d }));
    visor.position.set(0, 0.1, 0.55);
    head.add(visor);
    footObj.add(head);
    const rifle = new THREE.Mesh(new THREE.BoxGeometry(0.35, 0.45, 2.0), new THREE.MeshBasicMaterial({ color: 0x00e5ff }));
    rifle.position.set(0.7, 3.1, 1.0);
    footObj.add(rifle);

    const footBeam = new THREE.Mesh(beaconBeamGeo, beaconBeamMat);
    footBeam.position.y = 18;
    footObj.add(footBeam);
    const footChevron = new THREE.Mesh(chevronGeo, chevronMat);
    footChevron.position.y = 35;
    footChevron.rotation.x = Math.PI;
    footObj.add(footChevron);
    const footRingGeo = new THREE.RingGeometry(3.0, 3.6, 24);
    const footRingMat = new THREE.MeshBasicMaterial({ color: 0x00ff9d, transparent: true, opacity: 0.8, side: THREE.DoubleSide });
    const footRing = new THREE.Mesh(footRingGeo, footRingMat);
    footRing.rotation.x = Math.PI / 2;
    footRing.position.y = 0.15;
    footObj.add(footRing);
    unitsGroup.add(footObj);

    // 7. REAL-TIME SUPERSONIC ATMOSPHERIC PLANE (VANGUARD-1)
    const planeGroup = new THREE.Group();
    globeGroup.add(planeGroup);

    const fuselageGeo = new THREE.ConeGeometry(1.6, 12, 8);
    const fuselageMat = new THREE.MeshStandardMaterial({ color: 0x0f172a, metalness: 0.8, roughness: 0.2 });
    const fuselage = new THREE.Mesh(fuselageGeo, fuselageMat);
    fuselage.rotation.x = Math.PI / 2;
    planeGroup.add(fuselage);

    const canopyGeo = new THREE.SphereGeometry(0.9, 8, 8);
    const canopyMat = new THREE.MeshBasicMaterial({ color: 0x00e5ff });
    const canopy = new THREE.Mesh(canopyGeo, canopyMat);
    canopy.position.set(0, 0.7, 1.2);
    canopy.scale.set(0.8, 0.7, 2.0);
    planeGroup.add(canopy);

    const wingGeo = new THREE.BoxGeometry(16, 0.35, 6);
    const wingMat = new THREE.MeshStandardMaterial({ color: 0x1e293b, metalness: 0.7, roughness: 0.3 });
    const wings = new THREE.Mesh(wingGeo, wingMat);
    wings.position.set(0, 0.1, -1.2);
    planeGroup.add(wings);

    const finGeo = new THREE.BoxGeometry(0.25, 2.8, 2.4);
    const lFin = new THREE.Mesh(finGeo, wingMat);
    lFin.position.set(-2.2, 1.4, -4.2);
    lFin.rotation.z = -0.22;
    planeGroup.add(lFin);
    const rFin = new THREE.Mesh(finGeo, wingMat);
    rFin.position.set(2.2, 1.4, -4.2);
    rFin.rotation.z = 0.22;
    planeGroup.add(rFin);

    // Twin Fluorescent Afterburners
    const burnerGeo = new THREE.CylinderGeometry(0.55, 0.65, 1.2, 8);
    const burnerMat = new THREE.MeshBasicMaterial({ color: 0x00ffff });
    const lBurner = new THREE.Mesh(burnerGeo, burnerMat);
    lBurner.rotation.x = Math.PI / 2;
    lBurner.position.set(-1.1, 0, -5.8);
    planeGroup.add(lBurner);
    const rBurner = new THREE.Mesh(burnerGeo, burnerMat);
    rBurner.rotation.x = Math.PI / 2;
    rBurner.position.set(1.1, 0, -5.8);
    planeGroup.add(rBurner);

    // Twin Luminous Contrails
    const contrailGeo = new THREE.CylinderGeometry(0.25, 1.2, 32, 6);
    const contrailMat = new THREE.MeshBasicMaterial({ color: 0x00e5ff, transparent: true, opacity: 0.5 });
    const lContrail = new THREE.Mesh(contrailGeo, contrailMat);
    lContrail.rotation.x = Math.PI / 2;
    lContrail.position.set(-1.1, 0, -21);
    planeGroup.add(lContrail);
    const rContrail = new THREE.Mesh(contrailGeo, contrailMat);
    rContrail.rotation.x = Math.PI / 2;
    rContrail.position.set(1.1, 0, -21);
    planeGroup.add(rContrail);

    // Planetary Crust Shadow (Group preserves ground plane orientation)
    const planeShadowGroup = new THREE.Group();
    const shadowGeo = new THREE.RingGeometry(0.1, 6.5, 16);
    const shadowMat = new THREE.MeshBasicMaterial({ color: 0x020610, transparent: true, opacity: 0.45, side: THREE.DoubleSide });
    const planeShadowMesh = new THREE.Mesh(shadowGeo, shadowMat);
    planeShadowMesh.rotation.x = Math.PI / 2;
    planeShadowMesh.position.y = 0.3; // Sits safely above globe crust to eliminate z-fighting
    planeShadowGroup.add(planeShadowMesh);
    globeGroup.add(planeShadowGroup);

    // 8. CYAN NETWORK DYNAMIC HOLOGRAPHIC MESH LINES
    const maxNetLines = 24;
    const cyanNetGeo = new THREE.BufferGeometry();
    const cyanNetPositions = new Float32Array(maxNetLines * 2 * 3);
    cyanNetGeo.setAttribute('position', new THREE.BufferAttribute(cyanNetPositions, 3));
    const cyanNetMat = new THREE.LineBasicMaterial({
      color: 0x00e5ff,
      transparent: true,
      opacity: 0.65,
      blending: THREE.AdditiveBlending,
    });
    const cyanNetLines = new THREE.LineSegments(cyanNetGeo, cyanNetMat);
    globeGroup.add(cyanNetLines);

    // Persistent Entity Mapping: units and buildings are stored by ID
    const unitMeshMap = new Map<number, THREE.Group>();
    const bldgMeshMap = new Map<number, {
      group: THREE.Group;
      shield: THREE.Mesh;
      beam: THREE.Mesh;
      chevron: THREE.Mesh;
      ring: THREE.Mesh;
    }>();

    // Projectile Pool (24 reusable sphere meshes)
    const pGeo = new THREE.SphereGeometry(1.2, 8, 8);
    const pMatFriendly = new THREE.MeshBasicMaterial({ color: 0xfbbf24 });
    const pMatEnemy = new THREE.MeshBasicMaterial({ color: 0xff3366 });
    const projectilePool: THREE.Mesh[] = [];
    for (let i = 0; i < 24; i++) {
      const pm = new THREE.Mesh(pGeo, pMatFriendly);
      pm.visible = false;
      projectilesGroup.add(pm);
      projectilePool.push(pm);
    }

    // Visual FX Pool (16 reusable explosion meshes)
    const fxGeo = new THREE.SphereGeometry(1, 10, 10);
    const fxMatIon = new THREE.MeshBasicMaterial({ color: 0x00e5ff, transparent: true, opacity: 0.85 });
    const fxMatExplode = new THREE.MeshBasicMaterial({ color: 0xf59e0b, transparent: true, opacity: 0.85 });
    const fxPool: THREE.Mesh[] = [];
    for (let i = 0; i < 16; i++) {
      const fxm = new THREE.Mesh(fxGeo, fxMatExplode);
      fxm.visible = false;
      fxGroup.add(fxm);
      fxPool.push(fxm);
    }

    // Helper to create a single unit mesh group
    const createUnitMesh = (u: LiveUnit): THREE.Group => {
      const group = new THREE.Group();

      const hull = new THREE.Mesh(hullGeo, u.isEnemy ? enemyHullMat : friendlyHullMat);
      hull.name = 'hull';
      hull.position.y = 1.1;
      group.add(hull);

      const turret = new THREE.Mesh(turretGeo, u.isEnemy ? enemyTurretMat : friendlyTurretMat);
      turret.name = 'turret';
      turret.position.y = 2.4;

      const barrel = new THREE.Mesh(barrelGeo, barrelMat);
      barrel.rotation.x = Math.PI / 2;
      barrel.position.set(0, 0, 2.5);
      turret.add(barrel);
      group.add(turret);

      // Beacon beam
      const beam = new THREE.Mesh(beaconBeamGeo, beaconBeamMat);
      beam.name = 'beam';
      beam.position.y = 18;
      beam.visible = false;
      group.add(beam);

      // Chevron
      const chev = new THREE.Mesh(chevronGeo, chevronMat);
      chev.name = 'chevron';
      chev.position.y = 35;
      chev.rotation.x = Math.PI;
      chev.visible = false;
      group.add(chev);

      // Selection ring
      const ring = new THREE.Mesh(selectRingGeo, selectRingMat);
      ring.name = 'ring';
      ring.rotation.x = Math.PI / 2;
      ring.position.y = 0.15;
      ring.visible = false;
      group.add(ring);

      return group;
    };

    // Helper to create a single building mesh group
    const createBuildingMesh = (b: LiveBuilding) => {
      const group = new THREE.Group();

      const bGeo = new THREE.BoxGeometry(b.width * 0.1, 7, b.height * 0.08);
      const isFriendly = !b.isEnemy;
      const bMat = new THREE.MeshStandardMaterial({
        color: isFriendly ? 0x1d4ed8 : 0xb91c1c,
        roughness: 0.4,
        metalness: 0.6,
      });
      const bMesh = new THREE.Mesh(bGeo, bMat);
      bMesh.position.y = 3.5;
      group.add(bMesh);

      const roofGeo = new THREE.CylinderGeometry(1.5, 2.5, 2.5, 8);
      const roofMat = new THREE.MeshBasicMaterial({ color: isFriendly ? 0x00e5ff : 0xff3366 });
      const roofMesh = new THREE.Mesh(roofGeo, roofMat);
      roofMesh.position.y = 7.5;
      group.add(roofMesh);

      // Shield dome
      const domeGeo = new THREE.SphereGeometry(11, 16, 16, 0, Math.PI * 2, 0, Math.PI / 2);
      const domeMat = new THREE.MeshBasicMaterial({ color: 0x00ff9d, transparent: true, opacity: 0.35, wireframe: true });
      const shield = new THREE.Mesh(domeGeo, domeMat);
      shield.position.y = 1;
      shield.visible = false;
      group.add(shield);

      // Beacon beam
      const beam = new THREE.Mesh(beaconBeamGeo, beaconBeamMat);
      beam.position.y = 18;
      beam.visible = false;
      group.add(beam);

      // Chevron
      const chev = new THREE.Mesh(chevronGeo, chevronMat);
      chev.position.y = 35;
      chev.rotation.x = Math.PI;
      chev.visible = false;
      group.add(chev);

      // Selection ring
      const ringGeo = new THREE.RingGeometry(b.width * 0.07, b.width * 0.08, 24);
      const ringMat = new THREE.MeshBasicMaterial({ color: 0x00ff9d, side: THREE.DoubleSide });
      const ring = new THREE.Mesh(ringGeo, ringMat);
      ring.rotation.x = Math.PI / 2;
      ring.position.y = 0.2;
      ring.visible = false;
      group.add(ring);

      return { group, shield, beam, chevron: chev, ring };
    };

    // Initial center on player
    centerOnPlayer();

    // 9. HIGH-PERFORMANCE 60 FPS ANIMATION LOOP
    let animId: number;
    let lastOcclusionCheck = 0;

    const animate = () => {
      animId = requestAnimationFrame(animate);
      const eng = engineRef.current;
      const now = performance.now();

      // Smooth camera interpolation
      const orbit = orbitRef.current;
      orbit.distance += (orbit.targetDistance - orbit.distance) * 0.1;
      const cx = orbit.distance * Math.sin(orbit.phi) * Math.sin(orbit.theta);
      const cy = orbit.distance * Math.cos(orbit.phi);
      const cz = orbit.distance * Math.sin(orbit.phi) * Math.cos(orbit.theta);
      camera.position.set(cx, cy, cz);
      camera.lookAt(0, 0, 0);

      // A. UPDATE UNITS
      const activeUnitIds = new Set<number>();
      const pilotedVehicleId = eng.playerPresence.mode === 'vehicle' ? eng.playerPresence.vehicleUnitId : null;

      for (const u of eng.units) {
        activeUnitIds.add(u.id);
        let meshGroup = unitMeshMap.get(u.id);
        if (!meshGroup) {
          meshGroup = createUnitMesh(u);
          unitMeshMap.set(u.id, meshGroup);
          unitsGroup.add(meshGroup);
        }

        const pos = worldXYToSphere(u.x, u.y);
        orientOnSphere(meshGroup, pos, u.heading);

        const isPiloted = pilotedVehicleId !== null ? u.id === pilotedVehicleId : (!u.isEnemy && u.isSelected);
        const hull = meshGroup.getObjectByName('hull') as THREE.Mesh;
        const turret = meshGroup.getObjectByName('turret') as THREE.Mesh;
        const beam = meshGroup.getObjectByName('beam') as THREE.Mesh;
        const chev = meshGroup.getObjectByName('chevron') as THREE.Mesh;
        const ring = meshGroup.getObjectByName('ring') as THREE.Mesh;

        if (hull) hull.material = isPiloted ? pilotedHullMat : (u.isEnemy ? enemyHullMat : friendlyHullMat);
        if (turret) {
          turret.material = isPiloted ? pilotedTurretMat : (u.isEnemy ? enemyTurretMat : friendlyTurretMat);
          turret.rotation.y = u.turretHeading - u.heading;
        }

        if (beam) beam.visible = isPiloted;
        if (chev) {
          chev.visible = isPiloted;
          if (isPiloted) chev.position.y = 35 + Math.sin(now * 0.004) * 0.8;
        }
        if (ring) ring.visible = u.isSelected && !isPiloted;
      }

      // Remove units that were destroyed
      for (const [id, meshGroup] of unitMeshMap.entries()) {
        if (!activeUnitIds.has(id)) {
          unitsGroup.remove(meshGroup);
          unitMeshMap.delete(id);
        }
      }

      // B. UPDATE FOOT COMMANDER
      if (eng.playerPresence.mode === 'foot' && !eng.playerPresence.isPlayerHidden) {
        footObj.visible = true;
        const foot = eng.playerPresence.footCommander;
        const footPos = worldXYToSphere(foot.x, foot.y);
        orientOnSphere(footObj, footPos, foot.heading);
        footChevron.position.y = 35 + Math.sin(now * 0.004) * 0.8;
      } else {
        footObj.visible = false;
      }

      // C. UPDATE BUILDINGS
      const activeBldgIds = new Set<number>();
      for (const b of eng.buildings) {
        activeBldgIds.add(b.id);
        let bEntry = bldgMeshMap.get(b.id);
        if (!bEntry) {
          bEntry = createBuildingMesh(b);
          bldgMeshMap.set(b.id, bEntry);
          buildingsGroup.add(bEntry.group);
          const pos = worldXYToSphere(b.x, b.y);
          orientOnSphere(bEntry.group, pos, 0);
        }

        const isGarrisoned = eng.playerPresence.mode === 'garrison' && eng.playerPresence.garrisonBuildingId === b.id;
        bEntry.shield.visible = isGarrisoned;
        bEntry.beam.visible = isGarrisoned;
        bEntry.chevron.visible = isGarrisoned;
        if (isGarrisoned) bEntry.chevron.position.y = 35 + Math.sin(now * 0.004) * 0.8;
        bEntry.ring.visible = b.isSelected && !isGarrisoned;
      }

      for (const [id, bEntry] of bldgMeshMap.entries()) {
        if (!activeBldgIds.has(id)) {
          buildingsGroup.remove(bEntry.group);
          bldgMeshMap.delete(id);
        }
      }

      // D. UPDATE PROJECTILES
      const projs = eng.projectiles;
      for (let i = 0; i < projectilePool.length; i++) {
        const pMesh = projectilePool[i];
        if (i < projs.length) {
          const p = projs[i];
          pMesh.visible = true;
          pMesh.material = p.isEnemy ? pMatEnemy : pMatFriendly;

          const startPos = worldXYToSphere(p.startX, p.startY);
          const endPos = worldXYToSphere(p.targetX, p.targetY);
          const arcPos = new THREE.Vector3().copy(startPos).lerp(endPos, p.progress);
          const arcElevation = Math.sin(p.progress * Math.PI) * 12;
          arcPos.normalize().multiplyScalar(GLOBE_RADIUS + 2 + arcElevation);
          pMesh.position.copy(arcPos);
        } else {
          pMesh.visible = false;
        }
      }

      // E. UPDATE VISUAL FX EXPLOSIONS
      const fxList = eng.visualEffects;
      for (let i = 0; i < fxPool.length; i++) {
        const fxm = fxPool[i];
        if (i < fxList.length) {
          const fx = fxList[i];
          fxm.visible = true;
          const pos = worldXYToSphere(fx.x, fx.y);
          const progress = fx.elapsed / fx.duration;
          const currentR = Math.max(1, fx.radius * 0.15 * Math.sin((progress * Math.PI) / 2));
          fxm.scale.set(currentR, currentR, currentR);
          fxm.position.copy(pos);
          fxm.material = fx.type === 'ionBeam' ? fxMatIon : fxMatExplode;
        } else {
          fxm.visible = false;
        }
      }

      // F. Building Placement Ghost
      if (eng.pendingPlacementBuilding && hoverPointRef.current) {
        ghostMesh.visible = true;
        orientOnSphere(ghostMesh, hoverPointRef.current, 0);
      } else {
        ghostMesh.visible = false;
      }

      // G. UPDATE REAL-TIME SUPERSONIC ATMOSPHERIC PLANE (VANGUARD-1)
      const jet = eng.atmosphericPlane;
      const jetSpherePos = worldXYToSphere(jet.x, jet.y);
      const jetElevation = jet.isAirstrike ? GLOBE_RADIUS + 12 : GLOBE_RADIUS + 22;
      const jetWorldPos = jetSpherePos.clone().normalize().multiplyScalar(jetElevation);

      orientOnSphere(planeGroup, jetSpherePos, jet.heading);
      planeGroup.position.copy(jetWorldPos);
      planeGroup.rotation.z += jet.bank;

      // Plane shadow on planetary crust
      orientOnSphere(planeShadowGroup, jetSpherePos, jet.heading);

      // H. UPDATE CYAN NETWORK HOLOGRAPHIC MESH LINES
      const linePositions = cyanNetGeo.attributes.position.array as Float32Array;
      let lineIdx = 0;
      const cc = eng.buildings.find(b => !b.isEnemy && b.defId.includes('command_center'));
      const bunker = eng.buildings.find(b => b.id === eng.playerPresence.garrisonBuildingId) || eng.buildings[0];
      const pLoc = eng.playerLocation;

      if (cc && pLoc) {
        const ccPos = worldXYToSphere(cc.x, cc.y);
        const pPos = worldXYToSphere(pLoc.x, pLoc.y);

        // Command Center -> Player Commander
        linePositions[lineIdx++] = ccPos.x; linePositions[lineIdx++] = ccPos.y; linePositions[lineIdx++] = ccPos.z;
        linePositions[lineIdx++] = pPos.x;  linePositions[lineIdx++] = pPos.y;  linePositions[lineIdx++] = pPos.z;

        // Player Commander -> Vanguard-1
        linePositions[lineIdx++] = pPos.x;        linePositions[lineIdx++] = pPos.y;        linePositions[lineIdx++] = pPos.z;
        linePositions[lineIdx++] = jetWorldPos.x; linePositions[lineIdx++] = jetWorldPos.y; linePositions[lineIdx++] = jetWorldPos.z;

        // Vanguard-1 -> Command Center
        linePositions[lineIdx++] = jetWorldPos.x; linePositions[lineIdx++] = jetWorldPos.y; linePositions[lineIdx++] = jetWorldPos.z;
        linePositions[lineIdx++] = ccPos.x;       linePositions[lineIdx++] = ccPos.y;       linePositions[lineIdx++] = ccPos.z;

        if (bunker) {
          const bPos = worldXYToSphere(bunker.x, bunker.y);
          linePositions[lineIdx++] = ccPos.x; linePositions[lineIdx++] = ccPos.y; linePositions[lineIdx++] = ccPos.z;
          linePositions[lineIdx++] = bPos.x;  linePositions[lineIdx++] = bPos.y;  linePositions[lineIdx++] = bPos.z;
        }

        cyanNetGeo.setDrawRange(0, lineIdx / 3);
        cyanNetGeo.attributes.position.needsUpdate = true;
      } else {
        cyanNetGeo.setDrawRange(0, 0);
      }

      // I. Throttled Player Occlusion Check (Every 300ms)
      if (now - lastOcclusionCheck > 300) {
        lastOcclusionCheck = now;
        if (pLoc) {
          const pPos = worldXYToSphere(pLoc.x, pLoc.y);
          const pNorm = pPos.clone().normalize();
          const cPhi = orbit.phi;
          const cTheta = orbit.theta;
          const cNorm = new THREE.Vector3(
            Math.sin(cPhi) * Math.sin(cTheta),
            Math.cos(cPhi),
            Math.sin(cPhi) * Math.cos(cTheta)
          ).normalize();
          const dot = pNorm.dot(cNorm);
          const occluded = dot < 0.12;
          if (occluded !== isOccludedRef.current) {
            isOccludedRef.current = occluded;
            setIsPlayerOccluded(occluded);
          }
        }
      }

      renderer.render(scene, camera);
    };

    animate();

    // 10. MOUSE & ORBIT HANDLERS
    const dom = renderer.domElement;

    const onMouseDown = (e: MouseEvent) => {
      isMouseDownRef.current = true;
      mouseButtonRef.current = e.button;
      lastMousePosRef.current = { x: e.clientX, y: e.clientY };
      hasDraggedRef.current = false;
    };

    const onMouseMove = (e: MouseEvent) => {
      const rect = dom.getBoundingClientRect();
      const mouse = new THREE.Vector2(
        ((e.clientX - rect.left) / width) * 2 - 1,
        -((e.clientY - rect.top) / height) * 2 + 1
      );

      const raycaster = new THREE.Raycaster();
      raycaster.setFromCamera(mouse, camera);
      const intersects = raycaster.intersectObject(coreMesh);
      if (intersects.length > 0) {
        hoverPointRef.current = intersects[0].point;
      }

      if (isMouseDownRef.current) {
        const dx = e.clientX - lastMousePosRef.current.x;
        const dy = e.clientY - lastMousePosRef.current.y;
        if (Math.hypot(dx, dy) > 3) {
          hasDraggedRef.current = true;
        }

        orbitRef.current.theta -= dx * 0.006;
        orbitRef.current.phi = Math.max(0.12, Math.min(Math.PI - 0.12, orbitRef.current.phi - dy * 0.006));
        lastMousePosRef.current = { x: e.clientX, y: e.clientY };
      }
    };

    const onMouseUp = (e: MouseEvent) => {
      const eng = engineRef.current;
      if (!hasDraggedRef.current && hoverPointRef.current) {
        const worldCoords = sphereToWorldXY(hoverPointRef.current);

        if (e.button === 0) {
          // Left click: placement / selection
          if (eng.pendingPlacementBuilding) {
            eng.confirmPlacement(worldCoords.x, worldCoords.y);
            onRefreshRef.current();
            isMouseDownRef.current = false;
            return;
          }
          if (eng.pendingGeneralPower) {
            eng.activateGeneralPower(eng.pendingGeneralPower, worldCoords.x, worldCoords.y);
            onRefreshRef.current();
            isMouseDownRef.current = false;
            return;
          }

          let clickedUnit: LiveUnit | null = null;
          let minU = 40;
          for (const u of eng.units) {
            const d = Math.hypot(u.x - worldCoords.x, u.y - worldCoords.y);
            if (d < minU) {
              minU = d;
              clickedUnit = u;
            }
          }

          let clickedBldg: LiveBuilding | null = null;
          let minB = 55;
          for (const b of eng.buildings) {
            const d = Math.hypot(b.x - worldCoords.x, b.y - worldCoords.y);
            if (d < minB) {
              minB = d;
              clickedBldg = b;
            }
          }

          // Commander on foot clicks friendly vehicle -> Board
          if (eng.playerPresence.mode === 'foot' && clickedUnit && !clickedUnit.isEnemy) {
            eng.boardVehicle(clickedUnit);
            onRefreshRef.current();
            isMouseDownRef.current = false;
            return;
          }

          // Commander on foot clicks friendly building -> Enter
          if (eng.playerPresence.mode === 'foot' && clickedBldg && !clickedBldg.isEnemy) {
            handleEnterBuilding(clickedBldg);
            isMouseDownRef.current = false;
            return;
          }

          if (clickedUnit) {
            eng.selectUnit(clickedUnit, e.shiftKey);
            onRefreshRef.current();
            isMouseDownRef.current = false;
            return;
          }

          if (clickedBldg) {
            eng.selectBuilding(clickedBldg);
            onRefreshRef.current();
            isMouseDownRef.current = false;
            return;
          }

          if (!e.shiftKey) {
            eng.clearSelection();
            onRefreshRef.current();
          }
        } else if (e.button === 2) {
          // Right click: Move or Attack
          e.preventDefault();
          if (eng.pendingPlacementBuilding) {
            eng.cancelPlacement();
            onRefreshRef.current();
            isMouseDownRef.current = false;
            return;
          }

          if (eng.playerPresence.mode === 'foot') {
            const enemyUnit = eng.units.find(
              u => u.isEnemy && Math.hypot(u.x - worldCoords.x, u.y - worldCoords.y) < 40
            );
            if (enemyUnit) {
              const foot = eng.playerPresence.footCommander;
              const angle = Math.atan2(enemyUnit.y - foot.y, enemyUnit.x - foot.x);
              eng.manualFireInfantry(angle);
            } else {
              eng.moveFootCommander(worldCoords.x, worldCoords.y);
            }
            onRefreshRef.current();
            isMouseDownRef.current = false;
            return;
          }

          // Vehicle / squad order
          const enemyUnit = eng.units.find(
            u => u.isEnemy && Math.hypot(u.x - worldCoords.x, u.y - worldCoords.y) < 45
          );
          if (enemyUnit) {
            eng.issueAttackOrder(enemyUnit);
          } else {
            eng.issueMoveOrder(worldCoords.x, worldCoords.y);
          }
          onRefreshRef.current();
        }
      }
      isMouseDownRef.current = false;
    };

    const onWheel = (e: WheelEvent) => {
      e.preventDefault();
      orbitRef.current.targetDistance = Math.max(140, Math.min(420, orbitRef.current.targetDistance + e.deltaY * 0.25));
    };

    const onResize = () => {
      const w = container.clientWidth || window.innerWidth;
      const h = container.clientHeight || window.innerHeight;
      camera.aspect = w / h;
      camera.updateProjectionMatrix();
      renderer.setSize(w, h);
    };

    dom.addEventListener('mousedown', onMouseDown);
    window.addEventListener('mousemove', onMouseMove);
    window.addEventListener('mouseup', onMouseUp);
    dom.addEventListener('wheel', onWheel, { passive: false });
    window.addEventListener('resize', onResize);

    return () => {
      cancelAnimationFrame(animId);
      dom.removeEventListener('mousedown', onMouseDown);
      window.removeEventListener('mousemove', onMouseMove);
      window.removeEventListener('mouseup', onMouseUp);
      dom.removeEventListener('wheel', onWheel);
      window.removeEventListener('resize', onResize);
      renderer.dispose();
      container.innerHTML = '';
    };
  }, []); // Run ONCE on mount!

  return (
    <div className="relative w-full h-full bg-[#040810] overflow-hidden select-none font-mono">
      {/* 3D WebGL Globe Container */}
      <div
        ref={mountRef}
        className="w-full h-full cursor-grab active:cursor-grabbing block"
        onContextMenu={e => e.preventDefault()}
      />

      {/* Occlusion Warning Banner */}
      {isPlayerOccluded && (
        <div
          onClick={centerOnPlayer}
          className="absolute top-16 left-1/2 -translate-x-1/2 bg-amber-950/90 border-2 border-amber-400 text-amber-200 px-5 py-2 rounded-xl text-xs font-bold shadow-2xl flex items-center space-x-2.5 z-20 pointer-events-auto cursor-pointer animate-pulse"
        >
          <Compass className="w-4 h-4 text-amber-400 animate-spin" />
          <span>COMMANDER IS ON OPPOSITE HEMISPHERE — CLICK TO ROTATE PLANET [SPACE]</span>
        </div>
      )}

      {/* Nearby Structure 'Enter Building' Interaction Prompt */}
      {nearbyStructure && !engine.playerPresence.isPlayerHidden && (
        <div className="absolute top-20 left-1/2 -translate-x-1/2 z-20 pointer-events-auto">
          <button
            onClick={() => handleEnterBuilding(nearbyStructure)}
            className="bg-emerald-950/95 hover:bg-emerald-900 border-2 border-emerald-400 text-emerald-300 px-6 py-2.5 rounded-2xl shadow-2xl flex items-center space-x-3 transition-transform active:scale-95 cursor-pointer animate-pulse"
          >
            <Home className="w-5 h-5 text-emerald-400" />
            <span className="font-black text-sm tracking-wider text-white">
              [PRESS E] ENTER BUILDING:{' '}
              <span className="text-emerald-300">{nearbyStructure.name.toUpperCase()}</span> (BUNKER VIEW)
            </span>
          </button>
        </div>
      )}

      {/* Planetary Orbit HUD Overlay (Top Left) */}
      <div className="absolute top-4 left-4 flex items-center space-x-2.5 z-10 pointer-events-auto">
        <button
          onClick={centerOnPlayer}
          className="bg-emerald-950/90 hover:bg-emerald-900 border border-emerald-400 text-emerald-300 font-bold px-3 py-1.5 rounded-lg text-xs flex items-center gap-1.5 shadow-lg shadow-emerald-950/80 transition-transform active:scale-95 cursor-pointer animate-pulse"
          title="Center Camera on Player Commander [SPACE]"
        >
          <Locate className="w-4 h-4 text-emerald-400" />
          <span>FIND COMMANDER (SPACE)</span>
        </button>

        {/* Cyan Network Grid Telemetry Trigger */}
        <button
          onClick={() => {
            setShowCyanNetModal(true);
            soundManager.playSelect();
          }}
          className="bg-cyan-950/90 hover:bg-cyan-900 border border-cyan-400 text-cyan-300 font-bold px-3 py-1.5 rounded-lg text-xs flex items-center gap-1.5 shadow-lg shadow-cyan-950/80 transition-transform active:scale-95 cursor-pointer animate-pulse"
          title="Demonstrate Cyan Network Planetary Grid Telemetry"
        >
          <Wifi className="w-4 h-4 text-cyan-400" />
          <span>CYAN NETWORK // 48 NODES</span>
        </button>

        <div className="bg-black/75 backdrop-blur-xs border border-cyan-500/30 rounded-lg px-3 py-1.5 text-xs text-cyan-300 font-mono flex items-center space-x-3 pointer-events-none">
          <span>[DRAG] Spin Globe 360°</span>
          <span>[WHEEL] Zoom Surface</span>
          <span className="text-amber-300 font-bold">[V] 3D Cockpit</span>
        </div>
      </div>

      {/* Player Presence & Tactical Action HUD (Bottom Left) */}
      <div className="absolute bottom-4 left-4 z-10 pointer-events-auto flex items-center space-x-2">
        <div className="bg-[#090E16]/90 backdrop-blur-md border border-cyan-500/40 rounded-xl px-4 py-2.5 shadow-2xl flex items-center space-x-3 text-xs">
          <div className="flex items-center space-x-2">
            {engine.playerPresence.mode === 'vehicle' ? (
              <>
                <Car className="w-4 h-4 text-cyan-400" />
                <span className="text-cyan-300 font-bold">
                  {engine.playerVehicle?.name.toUpperCase() || 'TANK'}
                </span>
                <span className="text-gray-400">
                  ({Math.round((engine.playerVehicle?.health || 100) / (engine.playerVehicle?.maxHealth || 100) * 100)}% HULL)
                </span>
              </>
            ) : engine.playerPresence.mode === 'garrison' ? (
              <>
                <Home className="w-4 h-4 text-amber-400" />
                <span className="text-amber-300 font-bold">
                  FORTIFIED IN: {engine.playerBuilding?.name.toUpperCase() || 'BUNKER'}
                </span>
              </>
            ) : (
              <>
                <Footprints className="w-4 h-4 text-emerald-400" />
                <span className="text-emerald-300 font-bold">COMMANDER ON FOOT</span>
                <span className="text-gray-400">
                  ({Math.round(engine.playerPresence.footCommander.health)} HP)
                </span>
              </>
            )}
          </div>

          <div className="h-4 w-px bg-gray-700" />

          {/* Action Buttons */}
          <button
            onClick={() => {
              const hostile = engine.units.find(u => u.isEnemy && u.health > 0) || engine.buildings.find(b => b.isEnemy && b.health > 0);
              const pLoc = engine.playerLocation;
              let angle = 0;
              if (hostile && pLoc) {
                angle = Math.atan2(hostile.y - pLoc.y, hostile.x - pLoc.x);
              }
              const fired = engine.manualFirePrimary(angle);
              if (!fired) soundManager.playCannonShot();
              onRefresh();
            }}
            className="bg-red-950 hover:bg-red-900 border border-red-500 text-red-300 px-3 py-1 rounded text-xs font-bold flex items-center gap-1.5 transition-transform active:scale-95 cursor-pointer shadow-md shadow-red-950/80 animate-pulse"
            title="Fire vehicle cannon, bunker defense battery, or plasma rifle immediately [SPACE / L-CLICK]"
          >
            <Crosshair className="w-3.5 h-3.5 text-red-400" />
            <span>FIRE WEAPONS</span>
          </button>

          {engine.playerPresence.mode === 'vehicle' && (
            <button
              onClick={() => {
                engine.disembarkPlayer();
                onRefresh();
              }}
              className="bg-emerald-950 hover:bg-emerald-900 border border-emerald-400 text-emerald-300 px-3 py-1 rounded text-xs font-bold flex items-center gap-1.5 transition-transform active:scale-95 cursor-pointer animate-pulse"
              title="Step out of tank onto foot [E]"
            >
              <Footprints className="w-3.5 h-3.5" />
              <span>STEP OUT ON FOOT [E]</span>
            </button>
          )}

          {nearbyStructure && !engine.playerPresence.isPlayerHidden && (
            <button
              onClick={() => handleEnterBuilding(nearbyStructure)}
              className="bg-emerald-950 hover:bg-emerald-900 border border-emerald-400 text-emerald-300 px-3 py-1 rounded text-xs font-bold flex items-center gap-1.5 transition-transform active:scale-95 cursor-pointer animate-pulse"
              title="Enter building and switch to internal Bunker View [E]"
            >
              <Home className="w-3.5 h-3.5 text-emerald-400" />
              <span>ENTER {nearbyStructure.name.toUpperCase()} [E]</span>
            </button>
          )}

          {engine.playerPresence.mode === 'garrison' && (
            <>
              <button
                onClick={onEnterBunkerMode}
                className="bg-cyan-950 hover:bg-cyan-900 border border-cyan-400 text-cyan-300 px-3 py-1 rounded text-xs font-bold flex items-center gap-1.5 transition-transform active:scale-95 cursor-pointer animate-pulse"
                title="Switch to internal command Bunker View"
              >
                <Eye className="w-3.5 h-3.5 text-cyan-400" />
                <span>BUNKER VIEW</span>
              </button>

              <button
                onClick={() => {
                  engine.exitGarrison();
                  onRefresh();
                }}
                className="bg-amber-950 hover:bg-amber-900 border border-amber-400 text-amber-300 px-3 py-1 rounded text-xs font-bold flex items-center gap-1.5 transition-transform active:scale-95 cursor-pointer"
                title="Exit fortress onto battlefield [E]"
              >
                <LogOut className="w-3.5 h-3.5" />
                <span>EXIT BUILDING [E]</span>
              </button>
            </>
          )}
        </div>
      </div>

      {/* Real-time Team Comms Transceiver & Supersonic Aircraft Command HUD */}
      <TeamCommsTransceiver engine={engine} onRefresh={onRefresh} />

      {/* Cyan Network Global Tactical Monitor Modal */}
      {showCyanNetModal && (
        <CyanNetworkMonitor
          engine={engine}
          onClose={() => setShowCyanNetModal(false)}
          onRefresh={onRefresh}
        />
      )}

      {/* Planetary Sector Telemetry (Top Right) */}
      <div className="absolute top-4 right-4 bg-black/70 border border-cyan-500/30 rounded-lg px-3 py-1.5 text-xs text-cyan-400/90 font-mono pointer-events-none flex items-center gap-2">
        <Plane className="w-3.5 h-3.5 text-cyan-400" />
        <span>VANGUARD-1 AIR RECON: ACTIVE</span>
      </div>
    </div>
  );
};
