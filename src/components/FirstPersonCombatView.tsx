import React, { useRef, useEffect, useState, useCallback } from 'react';
import { CncGameStateEngine } from '../services/gameState';
import { VisorVisionMode, LiveUnit, LiveBuilding } from '../types/game';
import { 
  Eye, 
  Target, 
  Shield, 
  ArrowLeft, 
  MousePointer, 
  RotateCw,
  Sliders,
  Footprints,
  Car,
  Home,
  LogOut,
  Crosshair,
  Zap,
  Activity,
  UserCheck
} from 'lucide-react';
import { soundManager } from '../services/sound';
import { TeamCommsTransceiver } from './TeamCommsTransceiver';

interface FirstPersonCombatViewProps {
  engine: CncGameStateEngine;
  onExitToRts: () => void;
  onStateChanged: () => void;
  onEnterBunkerMode?: () => void;
}

export const FirstPersonCombatView: React.FC<FirstPersonCombatViewProps> = ({
  engine,
  onExitToRts,
  onStateChanged,
  onEnterBunkerMode,
}) => {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);

  // Vision mode & targeting
  const [visionMode, setVisionMode] = useState<VisorVisionMode>('standard');
  const [targetLocked, setTargetLocked] = useState<boolean>(false);
  const [lockedTarget, setLockedTarget] = useState<LiveUnit | null>(null);

  // Drive Control Mode (for vehicle)
  const [driveMode, setDriveMode] = useState<'fps' | 'tank'>('fps');
  const [isPointerLocked, setIsPointerLocked] = useState<boolean>(false);
  const [isSniperZoom, setIsSniperZoom] = useState<boolean>(false);
  const [invertY, setInvertY] = useState<boolean>(false);

  // Camera & Aim
  const camYawRef = useRef<number>(0);
  const camPitchRef = useRef<number>(0);
  const [recoil, setRecoil] = useState<number>(0);
  const [muzzleFlash, setMuzzleFlash] = useState<boolean>(false);
  const [radarAngle, setRadarAngle] = useState<number>(0);

  // Mouse drag fallback
  const isDraggingRef = useRef<boolean>(false);
  const lastMousePosRef = useRef<{ x: number; y: number }>({ x: 0, y: 0 });

  // Keyboard input state
  const keysDown = useRef<Set<string>>(new Set());

  // Player state: vehicle, foot, or garrison
  const presenceMode = engine.playerPresence.mode;
  const pilotedVehicle: LiveUnit | null =
    presenceMode === 'vehicle'
      ? engine.units.find(u => u.id === engine.playerPresence.vehicleUnitId) || null
      : null;
  const garrisonedBuilding: LiveBuilding | null =
    presenceMode === 'garrison'
      ? engine.buildings.find(b => b.id === engine.playerPresence.garrisonBuildingId) || null
      : null;
  const footCommander = engine.playerPresence.footCommander;

  // Nearby Interactable Scanner (Vehicle or Building within range when on foot)
  const [nearbyInteractable, setNearbyInteractable] = useState<{
    type: 'vehicle' | 'building';
    name: string;
    entity: LiveUnit | LiveBuilding;
  } | null>(null);

  // Initialize camera yaw to vehicle/foot heading
  useEffect(() => {
    if (pilotedVehicle) {
      camYawRef.current = pilotedVehicle.heading;
    } else if (presenceMode === 'foot') {
      camYawRef.current = footCommander.heading;
    }
  }, [pilotedVehicle, presenceMode, footCommander.heading]);

  // Request Pointer Lock on Canvas Click
  const handleCanvasClick = useCallback(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;

    if (document.pointerLockElement !== canvas) {
      canvas.requestPointerLock().catch(() => {});
    }
  }, []);

  // Pointer Lock Change Listener
  useEffect(() => {
    const handlePointerLockChange = () => {
      setIsPointerLocked(document.pointerLockElement === canvasRef.current);
    };
    document.addEventListener('pointerlockchange', handlePointerLockChange);
    return () => document.removeEventListener('pointerlockchange', handlePointerLockChange);
  }, []);

  // Handle Interaction: [E] key
  const handleInteract = useCallback(() => {
    if (presenceMode === 'vehicle') {
      // Check if nearby a building - if so, can directly enter building!
      const struct = engine.getNearbyStructureForPlayer(75);
      if (struct) {
        engine.enterBuilding(struct);
        onStateChanged();
        onEnterBunkerMode?.();
      } else {
        // Step out of vehicle onto foot
        engine.disembarkPlayer();
        onStateChanged();
      }
    } else if (presenceMode === 'garrison') {
      // Exit fortress onto battlefield
      engine.exitBuilding();
      onStateChanged();
    } else if (presenceMode === 'foot') {
      // Enter nearby vehicle or building
      if (nearbyInteractable) {
        if (nearbyInteractable.type === 'vehicle') {
          engine.boardVehicle(nearbyInteractable.entity as LiveUnit);
          onStateChanged();
        } else {
          engine.enterBuilding(nearbyInteractable.entity as LiveBuilding);
          onStateChanged();
          onEnterBunkerMode?.();
        }
      }
    }
  }, [engine, nearbyInteractable, onEnterBunkerMode, onStateChanged, presenceMode]);

  // Handle Firing (Cannon in vehicle, Plasma Rifle on foot)
  const handleFire = useCallback(() => {
    let aimAngle = camYawRef.current;
    if (targetLocked && lockedTarget && lockedTarget.health > 0) {
      const curX = presenceMode === 'vehicle' && pilotedVehicle ? pilotedVehicle.x : footCommander.x;
      const curY = presenceMode === 'vehicle' && pilotedVehicle ? pilotedVehicle.y : footCommander.y;
      aimAngle = Math.atan2(lockedTarget.y - curY, lockedTarget.x - curX);
    }

    if (presenceMode === 'vehicle' && pilotedVehicle) {
      if (pilotedVehicle.reloadCooldown > 0) return;
      const fired = engine.manualFirePrimary(aimAngle, camPitchRef.current);
      if (fired) {
        setRecoil(22);
        setMuzzleFlash(true);
        setTimeout(() => setMuzzleFlash(false), 80);
        onStateChanged();
      }
    } else if (presenceMode === 'foot') {
      if (footCommander.reloadCooldown > 0) return;
      const fired = engine.manualFireInfantry(aimAngle, camPitchRef.current);
      if (fired) {
        setRecoil(8);
        setMuzzleFlash(true);
        setTimeout(() => setMuzzleFlash(false), 50);
        onStateChanged();
      }
    } else if (presenceMode === 'garrison' && garrisonedBuilding) {
      // Fire bunker defense lasers
      const fired = engine.manualFirePrimary(aimAngle, camPitchRef.current);
      if (fired) {
        setRecoil(14);
        setMuzzleFlash(true);
        setTimeout(() => setMuzzleFlash(false), 70);
        onStateChanged();
      }
    }
  }, [camPitchRef, engine, footCommander.x, footCommander.y, footCommander.reloadCooldown, garrisonedBuilding, lockedTarget, onStateChanged, pilotedVehicle, presenceMode, targetLocked]);

  // Mouse Movement Handler (Standard FPS: mouse down = aim down, mouse up = aim up)
  const handleMouseMove = useCallback((e: React.MouseEvent<HTMLCanvasElement>) => {
    const sensitivity = isSniperZoom ? 0.0012 : presenceMode === 'foot' ? 0.0032 : 0.0028;

    if (document.pointerLockElement === canvasRef.current) {
      camYawRef.current += e.movementX * sensitivity;
      // When invertY is false (standard): moving mouse down (movementY > 0) aims DOWN (negative pitch).
      // When invertY is true: moving mouse down aims UP.
      const pitchDelta = (invertY ? e.movementY : -e.movementY) * sensitivity;
      camPitchRef.current = Math.max(-1.3, Math.min(1.15, camPitchRef.current + pitchDelta));
    } else if (isDraggingRef.current) {
      const dx = e.clientX - lastMousePosRef.current.x;
      const dy = e.clientY - lastMousePosRef.current.y;
      lastMousePosRef.current = { x: e.clientX, y: e.clientY };

      camYawRef.current += dx * sensitivity * 1.5;
      const dragPitchDelta = (invertY ? dy : -dy) * sensitivity * 1.5;
      camPitchRef.current = Math.max(-1.3, Math.min(1.15, camPitchRef.current + dragPitchDelta));
    } else {
      // Smooth edge-steering when cursor is not pointer-locked
      const canvas = canvasRef.current;
      if (canvas) {
        const rect = canvas.getBoundingClientRect();
        const normX = (e.clientX - (rect.left + rect.width / 2)) / (rect.width / 2);
        const normY = (e.clientY - (rect.top + rect.height / 2)) / (rect.height / 2);

        if (Math.abs(normX) > 0.45) {
          camYawRef.current += normX * sensitivity * 1.5;
        }
        // Moving cursor toward bottom of canvas (normY > 0) looks DOWN (negative pitch)
        const targetPitch = (invertY ? normY : -normY) * 0.95;
        camPitchRef.current = Math.max(-1.3, Math.min(1.15, targetPitch));
      }
    }
  }, [invertY, isSniperZoom, presenceMode]);

  const handleMouseDown = useCallback((e: React.MouseEvent<HTMLCanvasElement>) => {
    if (e.button === 2) {
      e.preventDefault();
      setIsSniperZoom(prev => !prev);
      soundManager.playSelect();
      return;
    }

    if (e.button === 0) {
      // Always fire immediately on click!
      handleFire();

      if (document.pointerLockElement !== canvasRef.current) {
        handleCanvasClick();
        isDraggingRef.current = true;
        lastMousePosRef.current = { x: e.clientX, y: e.clientY };
      }
    }
  }, [handleCanvasClick, handleFire]);

  const handleMouseUp = useCallback((e: React.MouseEvent<HTMLCanvasElement>) => {
    if (e.button === 0) isDraggingRef.current = false;
  }, []);

  // Keyboard driving and hotkeys
  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      const key = e.key.toLowerCase();
      keysDown.current.add(key);

      if (key === 'v') {
        if (document.pointerLockElement) document.exitPointerLock();
        onExitToRts();
      } else if (key === 'e') {
        handleInteract();
      } else if (key === 'c') {
        setDriveMode(prev => (prev === 'fps' ? 'tank' : 'fps'));
        soundManager.playSelect();
      } else if (key === 't') {
        setTargetLocked(prev => {
          const next = !prev;
          if (next) soundManager.playTargetLock();
          return next;
        });
      } else if (key === 'n') {
        setVisionMode(prev =>
          prev === 'standard' ? 'nightVision' : prev === 'nightVision' ? 'thermal' : 'standard'
        );
        soundManager.playSelect();
      } else if (key === ' ' || key === 'spacebar') {
        e.preventDefault();
        handleFire();
      } else if (key === 'shift') {
        setIsSniperZoom(prev => !prev);
        soundManager.playSelect();
      } else if (key === 'i') {
        setInvertY(prev => !prev);
        soundManager.playSelect();
      }
    };

    const handleKeyUp = (e: KeyboardEvent) => {
      keysDown.current.delete(e.key.toLowerCase());
    };

    const handleBlur = () => {
      keysDown.current.clear();
    };

    window.addEventListener('keydown', handleKeyDown);
    window.addEventListener('keyup', handleKeyUp);
    window.addEventListener('blur', handleBlur);

    return () => {
      window.removeEventListener('keydown', handleKeyDown);
      window.removeEventListener('keyup', handleKeyUp);
      window.removeEventListener('blur', handleBlur);
    };
  }, [handleFire, handleInteract, onExitToRts]);

  // Main Movement & Interaction Loop (60 FPS)
  useEffect(() => {
    const timer = setInterval(() => {
      const w = keysDown.current.has('w') || keysDown.current.has('arrowup');
      const s = keysDown.current.has('s') || keysDown.current.has('arrowdown');
      const a = keysDown.current.has('a') || keysDown.current.has('arrowleft');
      const d = keysDown.current.has('d') || keysDown.current.has('arrowright');
      const sprint = keysDown.current.has('shift');

      const yaw = camYawRef.current;

      // 1. Vehicle Movement
      if (presenceMode === 'vehicle' && pilotedVehicle) {
        const speed = pilotedVehicle.speed * 0.038;

        if (driveMode === 'tank') {
          // Classic Tank controls:
          // A/D turns tank chassis, W/S drives forward/reverse along chassis heading
          if (a) pilotedVehicle.heading -= 0.045;
          if (d) pilotedVehicle.heading += 0.045;
          if (w) {
            pilotedVehicle.x += Math.cos(pilotedVehicle.heading) * speed;
            pilotedVehicle.y += Math.sin(pilotedVehicle.heading) * speed;
          }
          if (s) {
            pilotedVehicle.x -= Math.cos(pilotedVehicle.heading) * speed * 0.65;
            pilotedVehicle.y -= Math.sin(pilotedVehicle.heading) * speed * 0.65;
          }
          pilotedVehicle.turretHeading = yaw;
        } else {
          // FPS Aim-Steer mode:
          let moveX = 0;
          let moveY = 0;
          if (w) { moveX += Math.cos(yaw) * speed; moveY += Math.sin(yaw) * speed; }
          if (s) { moveX -= Math.cos(yaw) * speed * 0.65; moveY -= Math.sin(yaw) * speed * 0.65; }
          if (a) { moveX += Math.cos(yaw - Math.PI / 2) * speed * 0.75; moveY += Math.sin(yaw - Math.PI / 2) * speed * 0.75; }
          if (d) { moveX += Math.cos(yaw + Math.PI / 2) * speed * 0.75; moveY += Math.sin(yaw + Math.PI / 2) * speed * 0.75; }

          if (moveX !== 0 || moveY !== 0) {
            pilotedVehicle.x += moveX;
            pilotedVehicle.y += moveY;
            if (w) {
              pilotedVehicle.heading = Math.atan2(moveY, moveX);
            }
          }
          pilotedVehicle.turretHeading = yaw;
        }
      }

      // 2. Foot Commander Movement
      if (presenceMode === 'foot') {
        const footSpeed = (footCommander.speed * (sprint ? 1.6 : 1.0)) * 0.035;
        let moveX = 0;
        let moveY = 0;

        if (w) { moveX += Math.cos(yaw) * footSpeed; moveY += Math.sin(yaw) * footSpeed; }
        if (s) { moveX -= Math.cos(yaw) * footSpeed * 0.7; moveY -= Math.sin(yaw) * footSpeed * 0.7; }
        if (a) { moveX += Math.cos(yaw - Math.PI / 2) * footSpeed * 0.8; moveY += Math.sin(yaw - Math.PI / 2) * footSpeed * 0.8; }
        if (d) { moveX += Math.cos(yaw + Math.PI / 2) * footSpeed * 0.8; moveY += Math.sin(yaw + Math.PI / 2) * footSpeed * 0.8; }

        if (moveX !== 0 || moveY !== 0) {
          footCommander.x += moveX;
          footCommander.y += moveY;
          footCommander.heading = Math.atan2(moveY, moveX);
        }

        // Scan for nearby vehicles or buildings to board (Generous detection radius)
        let found: { type: 'vehicle' | 'building'; name: string; entity: LiveUnit | LiveBuilding } | null = null;
        let minVDist = 55;
        for (const u of engine.units) {
          if (u.isEnemy) continue;
          const dist = Math.hypot(u.x - footCommander.x, u.y - footCommander.y);
          if (dist < minVDist) {
            minVDist = dist;
            found = { type: 'vehicle', name: u.name, entity: u };
          }
        }

        if (!found) {
          let minBDist = 70;
          for (const b of engine.buildings) {
            if (b.isEnemy) continue;
            const dist = Math.hypot(b.x - footCommander.x, b.y - footCommander.y);
            if (dist < minBDist) {
              minBDist = dist;
              found = { type: 'building', name: b.name, entity: b };
            }
          }
        }

        setNearbyInteractable(found);
      }

      // Target lock tracking
      if (targetLocked) {
        const curX = presenceMode === 'vehicle' && pilotedVehicle ? pilotedVehicle.x : footCommander.x;
        const curY = presenceMode === 'vehicle' && pilotedVehicle ? pilotedVehicle.y : footCommander.y;

        let closestEnemy: LiveUnit | null = null;
        let minAngleDiff = 0.45;

        for (const u of engine.units) {
          if (u.isEnemy && u.health > 0) {
            const dx = u.x - curX;
            const dy = u.y - curY;
            const angle = Math.atan2(dy, dx);
            let diff = Math.abs(angle - yaw);
            while (diff > Math.PI) diff = Math.abs(diff - Math.PI * 2);

            if (diff < minAngleDiff) {
              minAngleDiff = diff;
              closestEnemy = u;
            }
          }
        }
        setLockedTarget(closestEnemy);
      } else {
        setLockedTarget(null);
      }

      setRecoil(prev => (prev > 0.5 ? prev * 0.8 : 0));
      setRadarAngle(prev => (prev + 0.05) % (Math.PI * 2));
    }, 25);

    return () => clearInterval(timer);
  }, [driveMode, engine.buildings, engine.units, footCommander, pilotedVehicle, presenceMode, targetLocked]);

  // Main 3D Canvas Rendering
  useEffect(() => {
    let animId: number;

    const render = () => {
      const canvas = canvasRef.current;
      if (!canvas) return;
      const ctx = canvas.getContext('2d');
      if (!ctx) return;

      const width = canvas.width;
      const height = canvas.height;
      const centerX = width / 2;
      const centerY = height / 2;
      const fov = isSniperZoom ? 850 : presenceMode === 'foot' ? 440 : 420;
      // Eye level is lower on foot than in a tall tank turret
      const eyeHeightOffset = presenceMode === 'foot' ? 24 : 0;
      const pitch = camPitchRef.current;
      // Standard FPS pitch: looking UP (pitch > 0) drops horizon below centerY
      // Looking DOWN (pitch < 0) raises horizon above centerY, revealing more ground
      const horizonY = centerY + pitch * 240 + recoil * 0.7 + eyeHeightOffset;
      const yaw = camYawRef.current;

      const playerX = presenceMode === 'vehicle' && pilotedVehicle ? pilotedVehicle.x : footCommander.x;
      const playerY = presenceMode === 'vehicle' && pilotedVehicle ? pilotedVehicle.y : footCommander.y;

      // 1. Sky & Atmosphere Background
      if (visionMode === 'nightVision') {
        ctx.fillStyle = '#021B0A';
      } else if (visionMode === 'thermal') {
        ctx.fillStyle = '#05021A';
      } else {
        const skyGrad = ctx.createLinearGradient(0, 0, 0, Math.max(1, horizonY));
        skyGrad.addColorStop(0, '#040711');
        skyGrad.addColorStop(0.65, '#0E1726');
        skyGrad.addColorStop(1, '#202D3D');
        ctx.fillStyle = skyGrad;
      }
      if (horizonY > 0) {
        ctx.fillRect(0, 0, width, Math.min(height, horizonY));
      }

      // Distant Horizon glow
      if (horizonY > -40 && horizonY < height + 40) {
        const horizGrad = ctx.createLinearGradient(0, horizonY - 40, 0, horizonY + 20);
        horizGrad.addColorStop(0, 'rgba(0, 229, 255, 0)');
        horizGrad.addColorStop(
          0.5,
          visionMode === 'nightVision'
            ? 'rgba(0, 255, 157, 0.2)'
            : visionMode === 'thermal'
            ? 'rgba(255, 50, 100, 0.2)'
            : 'rgba(0, 229, 255, 0.15)'
        );
        horizGrad.addColorStop(1, 'rgba(0, 0, 0, 0.4)');
        ctx.fillStyle = horizGrad;
        ctx.fillRect(0, horizonY - 40, width, 60);
      }

      // 2. Ground Plane
      ctx.fillStyle = visionMode === 'nightVision' ? '#041508' : visionMode === 'thermal' ? '#0D0826' : '#0A0F17';
      if (horizonY < height) {
        ctx.fillRect(0, Math.max(0, horizonY), width, Math.max(0, height - horizonY));
      }

      // 3. Ground Depth Grid
      const gridColor = visionMode === 'nightVision' ? 'rgba(0, 255, 100, 0.25)' : 'rgba(0, 229, 255, 0.2)';
      ctx.strokeStyle = gridColor;
      ctx.lineWidth = 1;

      const lineSpacingRad = Math.PI / 16;
      for (let i = -16; i <= 16; i++) {
        const lineAngle = (Math.floor(yaw / lineSpacingRad) + i) * lineSpacingRad;
        let relAngle = lineAngle - yaw;
        while (relAngle > Math.PI) relAngle -= Math.PI * 2;
        while (relAngle < -Math.PI) relAngle += Math.PI * 2;

        if (Math.abs(relAngle) < Math.PI / 2.2) {
          const screenX = centerX + Math.tan(relAngle) * fov;
          ctx.beginPath();
          ctx.moveTo(centerX, horizonY);
          ctx.lineTo(screenX, height);
          ctx.stroke();
        }
      }

      for (let d = 15; d < 800; d += 35) {
        const y = horizonY + (fov * 75) / (d + 75);
        if (y > horizonY && y < height) {
          ctx.beginPath();
          ctx.moveTo(0, y);
          ctx.lineTo(width, y);
          ctx.stroke();
        }
      }

      // Render Vanguard-1 Supersonic Aircraft Flying Overhead in Real Time!
      const jet = engine.atmosphericPlane;
      const jdx = jet.x - playerX;
      const jdy = jet.y - playerY;
      const jdist = Math.hypot(jdx, jdy);
      const jangle = Math.atan2(jdy, jdx);
      let jrelAngle = jangle - yaw;
      while (jrelAngle > Math.PI) jrelAngle -= Math.PI * 2;
      while (jrelAngle < -Math.PI) jrelAngle += Math.PI * 2;

      if (Math.abs(jrelAngle) < Math.PI / 2.1) {
        const jScreenX = centerX + Math.tan(jrelAngle) * fov;
        const jScreenY = horizonY - 140 + pitch * 120 - (fov * 40) / (jdist + 100);
        if (jScreenY < horizonY + 30) {
          ctx.save();
          ctx.translate(jScreenX, jScreenY);
          const jscale = Math.max(0.65, Math.min(2.8, 360 / (jdist + 120)));

          // Twin fluorescent glowing contrails
          ctx.strokeStyle = 'rgba(0, 229, 255, 0.45)';
          ctx.lineWidth = 2.5 * jscale;
          ctx.beginPath();
          ctx.moveTo(-16 * jscale, 0); ctx.lineTo(-120 * jscale, -12 * jscale);
          ctx.moveTo(16 * jscale, 0); ctx.lineTo(-120 * jscale, 12 * jscale);
          ctx.stroke();

          // Jet silhouette & wings
          ctx.fillStyle = '#0F172A';
          ctx.strokeStyle = '#00FF9D';
          ctx.lineWidth = 1.6;
          ctx.beginPath();
          ctx.moveTo(26 * jscale, 0);
          ctx.lineTo(-20 * jscale, -18 * jscale);
          ctx.lineTo(-12 * jscale, 0);
          ctx.lineTo(-20 * jscale, 18 * jscale);
          ctx.closePath();
          ctx.fill();
          ctx.stroke();

          // Afterburners
          ctx.fillStyle = '#00FFFF';
          ctx.beginPath();
          ctx.arc(-13 * jscale, -5 * jscale, 3.5 * jscale, 0, Math.PI * 2);
          ctx.arc(-13 * jscale, 5 * jscale, 3.5 * jscale, 0, Math.PI * 2);
          ctx.fill();

          // Callsign Tag
          ctx.fillStyle = '#A5F3FC';
          ctx.font = 'bold 10px Share Tech Mono, monospace';
          ctx.textAlign = 'center';
          ctx.fillText(`VANGUARD-1 [${Math.round(jdist)}m]`, 0, -22 * jscale);
          ctx.restore();
        }
      }

      // 4. Render 3D World Entities (Tanks, Buildings, and Empty Player Vehicle when on foot!)
      interface Renderable3D {
        dist: number;
        screenX: number;
        scale: number;
        type: 'enemyUnit' | 'friendlyUnit' | 'building';
        entity: any;
      }

      const renderList: Renderable3D[] = [];

      for (const u of engine.units) {
        if (presenceMode === 'vehicle' && pilotedVehicle && u.id === pilotedVehicle.id) continue;

        const dx = u.x - playerX;
        const dy = u.y - playerY;
        const worldDist = Math.hypot(dx, dy);

        const entityAngle = Math.atan2(dy, dx);
        let relativeAngle = entityAngle - yaw;
        while (relativeAngle > Math.PI) relativeAngle -= Math.PI * 2;
        while (relativeAngle < -Math.PI) relativeAngle += Math.PI * 2;

        if (Math.abs(relativeAngle) < Math.PI / 2.3 && worldDist > 8) {
          const screenX = centerX + Math.tan(relativeAngle) * fov;
          const scale = Math.min(4.0, (fov / worldDist) * 0.45);
          renderList.push({
            dist: worldDist,
            screenX,
            scale,
            type: u.isEnemy ? 'enemyUnit' : 'friendlyUnit',
            entity: u,
          });
        }
      }

      for (const b of engine.buildings) {
        const dx = b.x - playerX;
        const dy = b.y - playerY;
        const worldDist = Math.hypot(dx, dy);

        const entityAngle = Math.atan2(dy, dx);
        let relativeAngle = entityAngle - yaw;
        while (relativeAngle > Math.PI) relativeAngle -= Math.PI * 2;
        while (relativeAngle < -Math.PI) relativeAngle += Math.PI * 2;

        if (Math.abs(relativeAngle) < Math.PI / 2.3 && worldDist > 20) {
          const screenX = centerX + Math.tan(relativeAngle) * fov;
          const scale = Math.min(4.0, (fov / worldDist) * 0.55);
          renderList.push({
            dist: worldDist,
            screenX,
            scale,
            type: 'building',
            entity: b,
          });
        }
      }

      renderList.sort((a, b) => b.dist - a.dist);

      for (const item of renderList) {
        const groundY = horizonY + (fov * 75) / (item.dist + 75);
        ctx.save();
        ctx.translate(item.screenX, groundY);

        if (item.type === 'enemyUnit' || item.type === 'friendlyUnit') {
          const u: LiveUnit = item.entity;
          const isEnemy = u.isEnemy;
          const isThisTargetLocked = targetLocked && lockedTarget?.id === u.id;
          const w = 70 * item.scale;
          const h = 40 * item.scale;

          if (isThisTargetLocked) {
            ctx.strokeStyle = '#EF4444';
            ctx.lineWidth = 2.5;
            ctx.strokeRect(-w / 2 - 10, -h - 25, w + 20, h + 35);
            ctx.fillStyle = '#EF4444';
            ctx.font = 'bold 11px Share Tech Mono, monospace';
            ctx.textAlign = 'center';
            ctx.fillText(`LOCKED // ${u.name.toUpperCase()} [${Math.round(item.dist)}m]`, 0, -h - 32);
          }

          // Hull & Turret
          ctx.fillStyle = isEnemy ? '#991B1B' : '#1E40AF';
          ctx.fillRect(-w / 2, -h * 0.6, w, h * 0.6);
          ctx.fillStyle = '#111827';
          ctx.fillRect(-w / 2, -h * 0.28, w, h * 0.28);
          ctx.fillStyle = isEnemy ? '#DC2626' : '#2563EB';
          ctx.fillRect(-w * 0.35, -h, w * 0.7, h * 0.45);
          ctx.fillStyle = '#4B5563';
          ctx.fillRect(-w * 0.08, -h * 0.85, w * 0.16, h * 0.65);

          // Health bar
          const hpRatio = Math.max(0, u.health / u.maxHealth);
          ctx.fillStyle = 'rgba(0,0,0,0.85)';
          ctx.fillRect(-w / 2, -h - 14, w, 4 * item.scale);
          ctx.fillStyle = hpRatio > 0.5 ? '#10B981' : '#EF4444';
          ctx.fillRect(-w / 2, -h - 14, w * hpRatio, 4 * item.scale);

          // Tag
          ctx.fillStyle = '#A5F3FC';
          ctx.font = `${Math.max(9, Math.round(11 * item.scale))}px Share Tech Mono, monospace`;
          ctx.textAlign = 'center';
          ctx.fillText(`${u.name} (${Math.round(item.dist)}m)`, 0, 16 * item.scale);

        } else if (item.type === 'building') {
          const b: LiveBuilding = item.entity;
          const w = 120 * item.scale;
          const h = 90 * item.scale;

          ctx.fillStyle = b.isEnemy ? '#450A0A' : '#0F172A';
          ctx.strokeStyle = b.isEnemy ? '#EF4444' : '#00E5FF';
          ctx.lineWidth = 2 * item.scale;
          ctx.fillRect(-w / 2, -h, w, h);
          ctx.strokeRect(-w / 2, -h, w, h);

          ctx.fillStyle = '#FFFFFF';
          ctx.font = `${Math.max(9, Math.round(10 * item.scale))}px Share Tech Mono, monospace`;
          ctx.textAlign = 'center';
          ctx.fillText(b.name.toUpperCase(), 0, -h * 0.5);
        }

        ctx.restore();
      }

      // 5. Muzzle Flash
      if (muzzleFlash) {
        ctx.fillStyle = 'rgba(255, 235, 120, 0.4)';
        ctx.fillRect(0, 0, width, height);
      }

      // 6. First-Person Infantry Weapon Model in Hands (When on foot!)
      if (presenceMode === 'foot') {
        ctx.save();
        const gunX = width * 0.72 - recoil * 0.5;
        const gunY = height - 120 + recoil * 1.8;

        // Plasma Assault Rifle Body
        ctx.fillStyle = '#1E293B';
        ctx.strokeStyle = '#00E5FF';
        ctx.lineWidth = 2;
        ctx.fillRect(gunX, gunY, 140, 80);
        ctx.strokeRect(gunX, gunY, 140, 80);

        // Barrel & Glow heatsink
        ctx.fillStyle = '#0F172A';
        ctx.fillRect(gunX - 50, gunY + 20, 50, 24);
        ctx.fillStyle = '#00E5FF';
        ctx.fillRect(gunX - 35, gunY + 28, 30, 8);

        // Scope housing
        ctx.fillStyle = '#334155';
        ctx.fillRect(gunX + 30, gunY - 18, 65, 20);

        ctx.restore();
      }

      // 7. Garrison Fortress Blast Shield Overlay (When inside a building!)
      if (presenceMode === 'garrison' && garrisonedBuilding) {
        ctx.save();
        // Reinforced concrete bunker window frame
        ctx.strokeStyle = '#334155';
        ctx.lineWidth = 45;
        ctx.strokeRect(0, 0, width, height);

        // Blast slit glass tint
        ctx.fillStyle = 'rgba(0, 229, 255, 0.06)';
        ctx.fillRect(45, 45, width - 90, height - 90);

        // Heavy window rivets
        ctx.fillStyle = '#64748B';
        ctx.fillRect(40, 40, 16, 16);
        ctx.fillRect(width - 56, 40, 16, 16);
        ctx.fillRect(40, height - 56, 16, 16);
        ctx.fillRect(width - 56, height - 56, 16, 16);

        ctx.restore();
      }

      // 8. Crosshair: Fixed at true screen center for accurate first-person aiming!
      const reticleColor = targetLocked ? '#EF4444' : isSniperZoom ? '#10B981' : '#00E5FF';
      ctx.save();
      ctx.translate(centerX, centerY + recoil * 0.3);

      if (isSniperZoom) {
        ctx.strokeStyle = reticleColor;
        ctx.lineWidth = 1.5;
        ctx.beginPath();
        ctx.arc(0, 0, 90, 0, Math.PI * 2);
        ctx.moveTo(-150, 0); ctx.lineTo(150, 0);
        ctx.moveTo(0, -150); ctx.lineTo(0, 150);
        ctx.stroke();
      } else {
        ctx.strokeStyle = reticleColor;
        ctx.lineWidth = 1.5;
        ctx.beginPath();
        ctx.arc(0, 0, presenceMode === 'foot' ? 22 : 32, 0, Math.PI * 2);
        ctx.moveTo(-36, 0); ctx.lineTo(-16, 0);
        ctx.moveTo(16, 0); ctx.lineTo(36, 0);
        ctx.moveTo(0, -36); ctx.lineTo(0, -16);
        ctx.moveTo(0, 16); ctx.lineTo(0, 36);
        ctx.stroke();

        ctx.fillStyle = reticleColor;
        ctx.beginPath();
        ctx.arc(0, 0, 2, 0, Math.PI * 2);
        ctx.fill();
      }
      ctx.restore();

      // 9. Holographic 360° Tactical Radar (Bottom-Right)
      const radarSize = 60;
      const radarX = width - radarSize - 30;
      const radarY = height - radarSize - 40;

      ctx.save();
      ctx.translate(radarX, radarY);
      ctx.fillStyle = 'rgba(7, 11, 18, 0.88)';
      ctx.strokeStyle = '#00FF9D';
      ctx.lineWidth = 1.5;
      ctx.beginPath();
      ctx.arc(0, 0, radarSize, 0, Math.PI * 2);
      ctx.fill();
      ctx.stroke();

      // Sweep
      ctx.strokeStyle = '#00FF9D';
      ctx.beginPath();
      ctx.moveTo(0, 0);
      ctx.lineTo(Math.cos(radarAngle) * radarSize, Math.sin(radarAngle) * radarSize);
      ctx.stroke();

      // Blips
      for (const u of engine.units) {
        const dx = u.x - playerX;
        const dy = u.y - playerY;
        const dist = Math.hypot(dx, dy);
        if (dist < 600) {
          const blipDist = (dist / 600) * radarSize;
          const blipAngle = Math.atan2(dy, dx) - yaw - Math.PI / 2;
          const bx = Math.cos(blipAngle) * blipDist;
          const by = Math.sin(blipAngle) * blipDist;

          ctx.fillStyle = u.isEnemy ? '#EF4444' : '#00E5FF';
          ctx.beginPath();
          ctx.arc(bx, by, u.isEnemy ? 3.5 : 2.5, 0, Math.PI * 2);
          ctx.fill();
        }
      }
      ctx.restore();

      animId = requestAnimationFrame(render);
    };

    animId = requestAnimationFrame(render);
    return () => cancelAnimationFrame(animId);
  }, [engine, footCommander, garrisonedBuilding, isSniperZoom, muzzleFlash, pilotedVehicle, presenceMode, radarAngle, recoil, targetLocked, lockedTarget, visionMode]);

  // Handle Resize
  useEffect(() => {
    const handleResize = () => {
      const canvas = canvasRef.current;
      if (!canvas) return;
      canvas.width = canvas.parentElement?.clientWidth || window.innerWidth;
      canvas.height = canvas.parentElement?.clientHeight || window.innerHeight;
    };
    handleResize();
    window.addEventListener('resize', handleResize);
    return () => window.removeEventListener('resize', handleResize);
  }, []);

  const healthVal =
    presenceMode === 'vehicle' && pilotedVehicle
      ? pilotedVehicle.health
      : presenceMode === 'garrison' && garrisonedBuilding
      ? garrisonedBuilding.health
      : footCommander.health;

  const maxHealthVal =
    presenceMode === 'vehicle' && pilotedVehicle
      ? pilotedVehicle.maxHealth
      : presenceMode === 'garrison' && garrisonedBuilding
      ? garrisonedBuilding.maxHealth
      : footCommander.maxHealth;

  const hpPercent = Math.round((healthVal / maxHealthVal) * 100);

  return (
    <div className="relative w-full h-full bg-black select-none overflow-hidden font-mono">
      <canvas
        ref={canvasRef}
        className="w-full h-full cursor-crosshair block"
        onMouseMove={handleMouseMove}
        onMouseDown={handleMouseDown}
        onMouseUp={handleMouseUp}
        onContextMenu={e => e.preventDefault()}
      />

      {/* Pointer Lock Notification / Banner */}
      {!isPointerLocked && (
        <div
          className="absolute top-16 left-1/2 -translate-x-1/2 bg-black/85 border border-cyan-400/80 rounded-full px-5 py-2 shadow-2xl flex items-center space-x-3 pointer-events-auto cursor-pointer animate-pulse"
          onClick={handleCanvasClick}
        >
          <MousePointer className="w-4 h-4 text-cyan-400 animate-bounce" />
          <span className="text-cyan-300 font-bold text-xs tracking-wider">
            CLICK TO LOCK 360° MOUSE LOOK [ESC TO UNLOCK]
          </span>
        </div>
      )}

      {/* Central Interactive Prompt (Nearby Vehicle or Building when on Foot) */}
      {presenceMode === 'foot' && nearbyInteractable && (
        <div className="absolute top-2/3 left-1/2 -translate-x-1/2 -translate-y-1/2 pointer-events-auto">
          <button
            onClick={handleInteract}
            className="bg-emerald-950/95 hover:bg-emerald-900 border-2 border-emerald-400 text-emerald-300 px-6 py-3 rounded-2xl shadow-2xl shadow-emerald-950 flex items-center space-x-3 transition-transform active:scale-95 cursor-pointer animate-pulse"
          >
            {nearbyInteractable.type === 'vehicle' ? (
              <Car className="w-5 h-5 text-emerald-400" />
            ) : (
              <Home className="w-5 h-5 text-emerald-400" />
            )}
            <span className="font-black text-sm tracking-wide text-white">
              [PRESS E] {nearbyInteractable.type === 'vehicle' ? 'ENTER VEHICLE' : 'ENTER BUILDING (BUNKER VIEW)'}:{' '}
              <span className="text-emerald-300">{nearbyInteractable.name.toUpperCase()}</span>
            </span>
          </button>
        </div>
      )}

      {/* Top Cockpit HUD */}
      <div className="absolute top-3 left-4 right-4 flex items-center justify-between pointer-events-none">
        {/* Left: Player Status & Presence Mode Badge */}
        <div className="bg-black/85 backdrop-blur-md border border-cyan-500/40 rounded-xl p-3 w-72 pointer-events-auto shadow-lg">
          <div className="flex items-center justify-between mb-1.5">
            <span className="text-cyan-300 font-bold text-xs tracking-wider flex items-center gap-1.5">
              {presenceMode === 'vehicle' ? (
                <>
                  <Car className="w-4 h-4 text-cyan-400" />
                  {pilotedVehicle?.name.toUpperCase() || 'TANK'}
                </>
              ) : presenceMode === 'garrison' ? (
                <>
                  <Home className="w-4 h-4 text-amber-400" />
                  FORTRESS: {garrisonedBuilding?.name.toUpperCase()}
                </>
              ) : (
                <>
                  <Footprints className="w-4 h-4 text-emerald-400" />
                  COMMANDER ON FOOT
                </>
              )}
            </span>
            <span
              className={`text-[10px] px-1.5 py-0.5 rounded font-bold ${
                presenceMode === 'vehicle'
                  ? 'bg-blue-950 text-blue-300'
                  : presenceMode === 'garrison'
                  ? 'bg-amber-950 text-amber-300'
                  : 'bg-emerald-950 text-emerald-300'
              }`}
            >
              {presenceMode.toUpperCase()}
            </span>
          </div>

          <div className="space-y-1">
            <div className="flex justify-between text-[11px] text-gray-300">
              <span>{presenceMode === 'vehicle' ? 'HULL' : presenceMode === 'garrison' ? 'BUNKER HP' : 'VITALS'}</span>
              <span className={hpPercent > 40 ? 'text-emerald-400 font-bold' : 'text-red-400 font-bold animate-pulse'}>
                {Math.round(healthVal)} / {maxHealthVal} ({hpPercent}%)
              </span>
            </div>
            <div className="w-full bg-gray-800 h-1.5 rounded overflow-hidden">
              <div
                className={`h-full transition-all duration-150 ${
                  hpPercent > 50 ? 'bg-emerald-500' : hpPercent > 25 ? 'bg-amber-500' : 'bg-red-500'
                }`}
                style={{ width: `${hpPercent}%` }}
              />
            </div>

            <div className="flex justify-between text-[11px] text-gray-300 pt-0.5">
              <span>WEAPON:</span>
              <span className="text-cyan-400 font-bold">
                {presenceMode === 'vehicle' ? '120MM CANNON' : presenceMode === 'garrison' ? 'BUNKER DEFENSE' : 'PLASMA ASSAULT RIFLE'}
              </span>
            </div>
          </div>
        </div>

        {/* Center: Disembark / Board / Exit Actions */}
        <div className="flex flex-col items-center pointer-events-auto space-y-1.5">
          <div className="flex space-x-2">
            {presenceMode === 'vehicle' && (
              <button
                onClick={handleInteract}
                className="bg-emerald-950 hover:bg-emerald-900 border-2 border-emerald-400 text-emerald-200 px-4 py-1.5 rounded-lg text-xs font-black flex items-center gap-1.5 shadow-lg transition-transform active:scale-95 cursor-pointer animate-pulse"
                title="Step out of the tank on foot [E]"
              >
                <Footprints className="w-4 h-4 text-emerald-400" />
                <span>STEP OUT ON FOOT [E]</span>
              </button>
            )}

            {presenceMode === 'garrison' && (
              <button
                onClick={handleInteract}
                className="bg-amber-950 hover:bg-amber-900 border-2 border-amber-400 text-amber-200 px-4 py-1.5 rounded-lg text-xs font-black flex items-center gap-1.5 shadow-lg transition-transform active:scale-95 cursor-pointer animate-pulse"
                title="Exit fortress onto battlefield [E]"
              >
                <LogOut className="w-4 h-4 text-amber-400" />
                <span>EXIT BUILDING [E]</span>
              </button>
            )}

            {presenceMode === 'vehicle' && (
              <button
                onClick={() => {
                  setDriveMode(prev => (prev === 'fps' ? 'tank' : 'fps'));
                  soundManager.playSelect();
                }}
                className="bg-black/80 hover:bg-[#152336] border border-cyan-500/50 rounded-lg px-3 py-1 text-xs font-bold text-cyan-300 flex items-center gap-1.5 transition-colors cursor-pointer"
                title="Toggle between FPS Aim-Steer and Classic Tank Treads Steering [C]"
              >
                <RotateCw className="w-3.5 h-3.5" />
                <span>{driveMode === 'tank' ? 'STEER: TANK (C)' : 'STEER: FPS (C)'}</span>
              </button>
            )}

            <button
              onClick={() => {
                if (document.pointerLockElement) {
                  document.exitPointerLock();
                } else {
                  handleCanvasClick();
                }
              }}
              className={`border rounded-lg px-3 py-1 text-xs font-bold flex items-center gap-1.5 transition-colors cursor-pointer ${
                isPointerLocked
                  ? 'bg-cyan-950/80 border-cyan-400 text-cyan-300'
                  : 'bg-black/80 border-gray-600 text-gray-300 hover:text-white'
              }`}
            >
              <MousePointer className="w-3.5 h-3.5" />
              <span>{isPointerLocked ? 'MOUSE LOOK: ON' : 'LOCK MOUSE'}</span>
            </button>

            <button
              onClick={() => {
                setInvertY(prev => !prev);
                soundManager.playSelect();
              }}
              className={`border rounded-lg px-3 py-1 text-xs font-bold flex items-center gap-1.5 transition-colors cursor-pointer ${
                invertY
                  ? 'bg-amber-950/80 border-amber-400 text-amber-300'
                  : 'bg-black/80 border-cyan-500/40 text-cyan-300 hover:bg-[#152336]'
              }`}
              title="Toggle Inverted Y-Axis Pitch [I]"
            >
              <span>Y-AXIS: {invertY ? 'INVERTED' : 'STANDARD'} [I]</span>
            </button>

            <button
              onClick={() => {
                setVisionMode(prev =>
                  prev === 'standard' ? 'nightVision' : prev === 'nightVision' ? 'thermal' : 'standard'
                );
                soundManager.playSelect();
              }}
              className="bg-black/80 hover:bg-[#152336] border border-cyan-500/50 rounded-lg px-3 py-1 text-xs font-bold text-cyan-300 flex items-center gap-1.5 transition-colors cursor-pointer"
            >
              <Eye className="w-3.5 h-3.5" />
              <span>VISOR (N)</span>
            </button>
          </div>

          {targetLocked && (
            <div className="bg-red-950/85 border border-red-500 text-red-300 text-xs font-bold px-3 py-0.5 rounded animate-pulse">
              {lockedTarget ? `TARGET ACQUIRED: ${lockedTarget.name.toUpperCase()}` : 'TARGETING CONE ACTIVE'}
            </div>
          )}
        </div>

        {/* Right: Exit to Globe RTS */}
        <div className="flex items-center space-x-2 pointer-events-auto">
          <button
            onClick={() => {
              if (document.pointerLockElement) document.exitPointerLock();
              onExitToRts();
            }}
            className="bg-emerald-600 hover:bg-emerald-500 text-black px-4 py-2 rounded-xl text-xs font-black flex items-center gap-1.5 transition-colors cursor-pointer shadow-lg shadow-emerald-950"
          >
            <ArrowLeft className="w-4 h-4" />
            EXIT TO GLOBE RTS (V)
          </button>
        </div>
      </div>

      {/* Bottom Cockpit Helpers */}
      <div className="absolute bottom-4 left-4 right-4 flex items-center justify-between pointer-events-none text-xs">
        <div className="bg-black/80 backdrop-blur-md border border-cyan-500/30 rounded-lg px-3.5 py-1.5 text-gray-300 space-x-3">
          <span className="text-cyan-300 font-bold">[WASD]</span>
          <span>{presenceMode === 'foot' ? 'Move Soldier (Shift: Sprint)' : 'Drive Vehicle'}</span>
          <span className="text-cyan-300 font-bold">[E]</span>
          <span>
            {presenceMode === 'vehicle'
              ? 'Exit Tank'
              : presenceMode === 'garrison'
              ? 'Exit Fortress'
              : 'Enter Vehicle / Hide Inside Building'}
          </span>
          <span className="text-cyan-300 font-bold">[L-CLICK / SPACE]</span>
          <span>{presenceMode === 'foot' ? 'Fire Assault Rifle' : 'Fire Cannon'}</span>
        </div>

        <div className="text-cyan-400 bg-black/70 px-3 py-1 rounded border border-cyan-500/20">
          PLANETARY HORIZON: 360° SENSORS
        </div>
      </div>

      {/* Real-time Team Comms & Vanguard-1 Transceiver Overlay */}
      <TeamCommsTransceiver engine={engine} onRefresh={onStateChanged} />
    </div>
  );
};
