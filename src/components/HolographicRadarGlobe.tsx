import React, { useRef, useEffect } from 'react';
import * as THREE from 'three';
import { CncGameStateEngine } from '../services/gameState';
import { worldXYToSphere } from '../services/globeUtils';

interface HolographicRadarGlobeProps {
  engine: CncGameStateEngine;
  onJumpCamera?: (worldX: number, worldY: number) => void;
}

export const HolographicRadarGlobe: React.FC<HolographicRadarGlobeProps> = ({
  engine,
  onJumpCamera,
}) => {
  const mountRef = useRef<HTMLDivElement | null>(null);

  // Mutable refs to decouple Three.js render loop from React state changes
  const engineRef = useRef<CncGameStateEngine>(engine);
  engineRef.current = engine;
  const onJumpCameraRef = useRef(onJumpCamera);
  onJumpCameraRef.current = onJumpCamera;

  // Single mount: Persistent WebGL context that NEVER re-creates or disposes during gameplay
  useEffect(() => {
    const container = mountRef.current;
    if (!container) return;

    const width = container.clientWidth || 180;
    const height = container.clientHeight || 110;

    // 1. Scene, Camera, WebGL Renderer
    const scene = new THREE.Scene();
    const camera = new THREE.PerspectiveCamera(45, width / height, 0.1, 1000);
    camera.position.set(0, 0, 160);

    const renderer = new THREE.WebGLRenderer({ antialias: true, alpha: true, powerPreference: 'low-power' });
    renderer.setSize(width, height);
    renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
    container.innerHTML = '';
    container.appendChild(renderer.domElement);

    // 2. Rotatable Globe Group
    const globeGroup = new THREE.Group();
    scene.add(globeGroup);

    // Inner Dark Core Sphere
    const coreGeo = new THREE.SphereGeometry(45, 32, 32);
    const coreMat = new THREE.MeshBasicMaterial({ color: 0x050c18 });
    const coreMesh = new THREE.Mesh(coreGeo, coreMat);
    globeGroup.add(coreMesh);

    // Tactical Wireframe Latitude/Longitude Grid
    const gridGeo = new THREE.SphereGeometry(45.5, 24, 16);
    const gridMat = new THREE.MeshBasicMaterial({
      color: 0x00e5ff,
      wireframe: true,
      transparent: true,
      opacity: 0.32,
    });
    const gridMesh = new THREE.Mesh(gridGeo, gridMat);
    globeGroup.add(gridMesh);

    // Outer Atmospheric Glow Rim
    const glowGeo = new THREE.SphereGeometry(48, 32, 32);
    const glowMat = new THREE.ShaderMaterial({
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
          float intensity = pow(0.65 - dot(vNormal, vec3(0, 0, 1.0)), 2.0);
          gl_FragColor = vec4(0.0, 0.9, 1.0, 1.0) * intensity;
        }
      `,
      side: THREE.BackSide,
      blending: THREE.AdditiveBlending,
      transparent: true,
    });
    const glowMesh = new THREE.Mesh(glowGeo, glowMat);
    scene.add(glowMesh);

    // Persistent Blips Group
    const blipsGroup = new THREE.Group();
    globeGroup.add(blipsGroup);

    // 3. ZERO-ALLOCATION BLIP POOLS (Pre-created once, never garbage collected)
    const radarScale = 45 / 120; // Scale from world radius 120 to radar radius 45

    const friendlyBlipGeo = new THREE.SphereGeometry(1.6, 8, 8);
    const friendlyBlipMat = new THREE.MeshBasicMaterial({ color: 0x00ff9d });
    const enemyBlipGeo = new THREE.SphereGeometry(1.6, 8, 8);
    const enemyBlipMat = new THREE.MeshBasicMaterial({ color: 0xff3366 });
    const commanderBlipGeo = new THREE.SphereGeometry(2.6, 8, 8);
    const commanderBlipMat = new THREE.MeshBasicMaterial({ color: 0x00e5ff });
    const planeBlipGeo = new THREE.ConeGeometry(2.0, 4.0, 4);
    const planeBlipMat = new THREE.MeshBasicMaterial({ color: 0x00ffff });

    const bldgBlipGeo = new THREE.BoxGeometry(2.6, 2.6, 2.6);
    const friendlyBldgMat = new THREE.MeshBasicMaterial({ color: 0x0099ff });
    const enemyBldgMat = new THREE.MeshBasicMaterial({ color: 0xcc2244 });

    // Unit Blips Pool (25 reusable meshes)
    const unitBlipPool: THREE.Mesh[] = [];
    for (let i = 0; i < 25; i++) {
      const m = new THREE.Mesh(friendlyBlipGeo, friendlyBlipMat);
      m.visible = false;
      blipsGroup.add(m);
      unitBlipPool.push(m);
    }

    // Building Blips Pool (20 reusable meshes)
    const bldgBlipPool: THREE.Mesh[] = [];
    for (let i = 0; i < 20; i++) {
      const m = new THREE.Mesh(bldgBlipGeo, friendlyBldgMat);
      m.visible = false;
      blipsGroup.add(m);
      bldgBlipPool.push(m);
    }

    // Dedicated Commander Blip
    const commanderBlip = new THREE.Mesh(commanderBlipGeo, commanderBlipMat);
    commanderBlip.visible = false;
    blipsGroup.add(commanderBlip);

    // Dedicated Vanguard-1 Plane Blip
    const planeBlip = new THREE.Mesh(planeBlipGeo, planeBlipMat);
    planeBlip.visible = false;
    blipsGroup.add(planeBlip);

    // 4. MOUSE DRAG & TOUCH ROTATION CONTROLS (Pointer capture for smooth 360° rotation)
    let isDragging = false;
    let previousMouseX = 0;
    let previousMouseY = 0;
    let dragDistance = 0;

    const onPointerDown = (e: PointerEvent) => {
      isDragging = true;
      previousMouseX = e.clientX;
      previousMouseY = e.clientY;
      dragDistance = 0;
      renderer.domElement.setPointerCapture(e.pointerId);
    };

    const onPointerMove = (e: PointerEvent) => {
      if (!isDragging) return;
      const deltaX = e.clientX - previousMouseX;
      const deltaY = e.clientY - previousMouseY;
      dragDistance += Math.hypot(deltaX, deltaY);

      globeGroup.rotation.y += deltaX * 0.02;
      globeGroup.rotation.x += deltaY * 0.02;

      previousMouseX = e.clientX;
      previousMouseY = e.clientY;
    };

    const onPointerUp = (e: PointerEvent) => {
      if (!isDragging) return;
      try {
        renderer.domElement.releasePointerCapture(e.pointerId);
      } catch {
        // ignore pointer capture release if already released
      }

      // If minimal drag (< 6px), treat as tap/click to jump camera to sector
      if (dragDistance < 6) {
        const rect = container.getBoundingClientRect();
        const mouse = new THREE.Vector2(
          ((e.clientX - rect.left) / width) * 2 - 1,
          -((e.clientY - rect.top) / height) * 2 + 1
        );
        const raycaster = new THREE.Raycaster();
        raycaster.setFromCamera(mouse, camera);
        const intersects = raycaster.intersectObject(coreMesh);
        if (intersects.length > 0) {
          const localPoint = intersects[0].point.clone().applyMatrix4(globeGroup.matrixWorld.clone().invert());
          const norm = localPoint.normalize();
          const phi = -Math.asin(Math.max(-1, Math.min(1, norm.y)));
          const theta = Math.atan2(norm.x, norm.z);
          const wx = ((theta + Math.PI) / (Math.PI * 2)) * 1600;
          const wy = (phi / (Math.PI * 0.84) + 0.5) * 1000;
          onJumpCameraRef.current?.(wx, wy);
        }
      }
      isDragging = false;
    };

    const dom = renderer.domElement;
    dom.addEventListener('pointerdown', onPointerDown);
    dom.addEventListener('pointermove', onPointerMove);
    dom.addEventListener('pointerup', onPointerUp);
    dom.addEventListener('pointercancel', onPointerUp);

    // 5. RADAR ANIMATION LOOP (Runs at 60 FPS without allocations)
    let animId: number;

    const animate = () => {
      animId = requestAnimationFrame(animate);
      const eng = engineRef.current;

      // Slow passive idle spin when not actively dragging
      if (!isDragging) {
        globeGroup.rotation.y += 0.003;
      }

      // A. Update Building Blips
      const bldgs = eng.buildings;
      for (let i = 0; i < bldgBlipPool.length; i++) {
        const bm = bldgBlipPool[i];
        if (i < bldgs.length) {
          const b = bldgs[i];
          bm.visible = true;
          bm.material = b.isEnemy ? enemyBldgMat : friendlyBldgMat;
          const pos = worldXYToSphere(b.x, b.y).multiplyScalar(radarScale);
          bm.position.copy(pos);
        } else {
          bm.visible = false;
        }
      }

      // B. Update Unit Blips
      const units = eng.units;
      const pilotedId = eng.playerPresence.mode === 'vehicle' ? eng.playerPresence.vehicleUnitId : null;

      for (let i = 0; i < unitBlipPool.length; i++) {
        const um = unitBlipPool[i];
        if (i < units.length) {
          const u = units[i];
          const isCommanderUnit = pilotedId !== null && u.id === pilotedId;
          // Commander is rendered with dedicated pulse blip
          if (isCommanderUnit) {
            um.visible = false;
          } else {
            um.visible = true;
            um.material = u.isEnemy ? enemyBlipMat : friendlyBlipMat;
            const pos = worldXYToSphere(u.x, u.y).multiplyScalar(radarScale);
            um.position.copy(pos);
          }
        } else {
          um.visible = false;
        }
      }

      // C. Update Player Commander Blip
      const pLoc = eng.playerLocation;
      if (pLoc) {
        commanderBlip.visible = true;
        const pos = worldXYToSphere(pLoc.x, pLoc.y).multiplyScalar(radarScale * 1.02);
        commanderBlip.position.copy(pos);
        const pulse = 1 + Math.sin(performance.now() * 0.008) * 0.25;
        commanderBlip.scale.set(pulse, pulse, pulse);
      } else {
        commanderBlip.visible = false;
      }

      // D. Update Vanguard-1 Plane Blip on Radar
      const jet = eng.atmosphericPlane;
      if (jet) {
        planeBlip.visible = true;
        const jetSphere = worldXYToSphere(jet.x, jet.y).multiplyScalar(radarScale * 1.15);
        planeBlip.position.copy(jetSphere);
      } else {
        planeBlip.visible = false;
      }

      renderer.render(scene, camera);
    };

    animate();

    return () => {
      cancelAnimationFrame(animId);
      dom.removeEventListener('pointerdown', onPointerDown);
      dom.removeEventListener('pointermove', onPointerMove);
      dom.removeEventListener('pointerup', onPointerUp);
      dom.removeEventListener('pointercancel', onPointerUp);
      renderer.dispose();
      container.innerHTML = '';
    };
  }, []); // Run ONCE on mount! Zero re-creation of WebGL context

  return (
    <div
      ref={mountRef}
      className="w-full h-28 rounded bg-[#060b12] border border-cyan-500/40 cursor-grab active:cursor-grabbing overflow-hidden shadow-inner flex items-center justify-center relative touch-none select-none"
      title="3D Holographic Globe Radar: Drag in any direction to rotate 360°, tap to jump camera"
    />
  );
};
