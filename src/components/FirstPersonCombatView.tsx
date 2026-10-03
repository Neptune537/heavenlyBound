import React, { useRef, useEffect, useState, useCallback } from 'react';
import { CncGameStateEngine } from '../services/gameState';
import { VisorVisionMode, LiveUnit, LiveBuilding } from '../types/game';
import { Eye, Target, Crosshair, Shield, Zap, ArrowLeft, Volume2, VolumeX } from 'lucide-react';
import { soundManager } from '../services/sound';

interface FirstPersonCombatViewProps {
  engine: CncGameStateEngine;
  onExitToRts: () => void;
  onStateChanged: () => void;
}

export const FirstPersonCombatView: React.FC<FirstPersonCombatViewProps> = ({
  engine,
  onExitToRts,
  onStateChanged,
}) => {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);

  // Vision mode & targeting
  const [visionMode, setVisionMode] = useState<VisorVisionMode>('standard');
  const [targetLocked, setTargetLocked] = useState<boolean>(false);
  const [lockedTargetId, setLockedTargetId] = useState<number | null>(null);

  // Piloted vehicle camera & controls
  const [yawOffset, setYawOffset] = useState<number>(0); // Relative turret yaw in radians
  const [pitchOffset, setPitchOffset] = useState<number>(0); // Vertical pitch in radians
  const [recoil, setRecoil] = useState<number>(0);
  const [muzzleFlash, setMuzzleFlash] = useState<boolean>(false);
  const [radarAngle, setRadarAngle] = useState<number>(0);

  // Keyboard driving state
  const keysDown = useRef<Set<string>>(new Set());

  // Piloted unit
  const pilotedUnit: LiveUnit | null = engine.primarySelectedUnit || engine.units.find(u => !u.isEnemy) || null;

  // Handle Mouse movement for turret aiming
  const handleMouseMove = useCallback((e: React.MouseEvent<HTMLCanvasElement>) => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const rect = canvas.getBoundingClientRect();
    const centerX = rect.width / 2;
    const centerY = rect.height / 2;

    const mouseX = e.clientX - rect.left;
    const mouseY = e.clientY - rect.top;

    // Turret aiming angles (-45 to +45 deg yaw, -20 to +20 deg pitch)
    const normalizedX = (mouseX - centerX) / (rect.width / 2);
    const normalizedY = (mouseY - centerY) / (rect.height / 2);

    setYawOffset(normalizedX * 0.7);
    setPitchOffset(-normalizedY * 0.35);
  }, []);

  // Handle Cannon Firing
  const handleFire = useCallback(() => {
    if (!pilotedUnit) return;
    if (pilotedUnit.reloadCooldown > 0) return;

    const aimAngle = pilotedUnit.heading + yawOffset;
    const fired = engine.manualFirePrimary(aimAngle, pitchOffset);
    if (fired) {
      setRecoil(18);
      setMuzzleFlash(true);
      setTimeout(() => setMuzzleFlash(false), 90);
      onStateChanged();
    }
  }, [engine, onStateChanged, pitchOffset, pilotedUnit, yawOffset]);

  // Keyboard driving and hotkeys
  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      const key = e.key.toLowerCase();
      keysDown.current.add(key);

      if (key === 'v') {
        onExitToRts();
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
        handleFire();
      }
    };

    const handleKeyUp = (e: KeyboardEvent) => {
      keysDown.current.delete(e.key.toLowerCase());
    };

    window.addEventListener('keydown', handleKeyDown);
    window.addEventListener('keyup', handleKeyUp);

    return () => {
      window.removeEventListener('keydown', handleKeyDown);
      window.removeEventListener('keyup', handleKeyUp);
    };
  }, [handleFire, onExitToRts]);

  // Vehicle Physics & Driving Loop (60 FPS)
  useEffect(() => {
    const timer = setInterval(() => {
      const w = keysDown.current.has('w') || keysDown.current.has('arrowup');
      const s = keysDown.current.has('s') || keysDown.current.has('arrowdown');
      const a = keysDown.current.has('a') || keysDown.current.has('arrowleft');
      const d = keysDown.current.has('d') || keysDown.current.has('arrowright');

      if (pilotedUnit) {
        // Vehicle steering
        if (a) pilotedUnit.heading -= 0.045;
        if (d) pilotedUnit.heading += 0.045;

        // Vehicle forward / backward acceleration
        if (w) {
          pilotedUnit.x += Math.cos(pilotedUnit.heading) * pilotedUnit.speed * 0.035;
          pilotedUnit.y += Math.sin(pilotedUnit.heading) * pilotedUnit.speed * 0.035;
        }
        if (s) {
          pilotedUnit.x -= Math.cos(pilotedUnit.heading) * pilotedUnit.speed * 0.02;
          pilotedUnit.y -= Math.sin(pilotedUnit.heading) * pilotedUnit.speed * 0.02;
        }

        pilotedUnit.turretHeading = pilotedUnit.heading + yawOffset;
      }

      // Decay recoil
      setRecoil(prev => (prev > 0.5 ? prev * 0.85 : 0));
      setRadarAngle(prev => (prev + 0.05) % (Math.PI * 2));
    }, 25);

    return () => clearInterval(timer);
  }, [pilotedUnit, yawOffset]);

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
      const horizonY = height * 0.48 + pitchOffset * 180 + recoil * 0.8;
      const fov = 420;

      // 1. Sky & Atmosphere Background
      if (visionMode === 'nightVision') {
        ctx.fillStyle = '#021B0A';
      } else if (visionMode === 'thermal') {
        ctx.fillStyle = '#05021A';
      } else {
        const skyGrad = ctx.createLinearGradient(0, 0, 0, horizonY);
        skyGrad.addColorStop(0, '#040711');
        skyGrad.addColorStop(0.65, '#0E1726');
        skyGrad.addColorStop(1, '#202D3D');
        ctx.fillStyle = skyGrad;
      }
      ctx.fillRect(0, 0, width, horizonY);

      // Distant Horizon glow
      const horizGrad = ctx.createLinearGradient(0, horizonY - 40, 0, horizonY + 20);
      horizGrad.addColorStop(0, 'rgba(0, 229, 255, 0)');
      horizGrad.addColorStop(0.5, visionMode === 'nightVision' ? 'rgba(0, 255, 157, 0.2)' : 'rgba(0, 229, 255, 0.15)');
      horizGrad.addColorStop(1, 'rgba(0, 0, 0, 0.4)');
      ctx.fillStyle = horizGrad;
      ctx.fillRect(0, horizonY - 40, width, 60);

      // 2. Ground Plane with 3D Perspective Grid
      if (visionMode === 'nightVision') {
        ctx.fillStyle = '#041508';
      } else if (visionMode === 'thermal') {
        ctx.fillStyle = '#0D0826';
      } else {
        ctx.fillStyle = '#0A0F17';
      }
      ctx.fillRect(0, horizonY, width, height - horizonY);

      // Perspective Grid Lines
      const gridColor = visionMode === 'nightVision' ? 'rgba(0, 255, 100, 0.25)' : visionMode === 'thermal' ? 'rgba(180, 50, 255, 0.25)' : 'rgba(0, 229, 255, 0.2)';
      ctx.strokeStyle = gridColor;
      ctx.lineWidth = 1;

      // Depth lines radiating from center
      const centerX = width / 2;
      for (let x = -width; x <= width * 2; x += 90) {
        ctx.beginPath();
        ctx.moveTo(centerX, horizonY);
        ctx.lineTo(x, height);
        ctx.stroke();
      }

      // Horizontal lines spaced exponentially for 3D depth
      for (let d = 10; d < 800; d += 35) {
        const y = horizonY + (fov * 80) / (d + 80);
        if (y > horizonY && y < height) {
          ctx.beginPath();
          ctx.moveTo(0, y);
          ctx.lineTo(width, y);
          ctx.stroke();
        }
      }

      // 3. Render 3D World Entities (Tanks, Buildings, Crystals)
      if (pilotedUnit) {
        const playerX = pilotedUnit.x;
        const playerY = pilotedUnit.y;
        const playerAngle = pilotedUnit.heading + yawOffset;

        // Gather all visible entities and sort by distance from back to front
        interface Renderable3D {
          dist: number;
          screenX: number;
          scale: number;
          type: 'enemyUnit' | 'friendlyUnit' | 'building' | 'crystal';
          entity: any;
        }

        const renderList: Renderable3D[] = [];

        // Other units
        for (const u of engine.units) {
          if (u.id === pilotedUnit.id) continue;
          const dx = u.x - playerX;
          const dy = u.y - playerY;
          const worldDist = Math.hypot(dx, dy);

          // Angle relative to player view
          const entityAngle = Math.atan2(dy, dx);
          let relativeAngle = entityAngle - playerAngle;
          while (relativeAngle > Math.PI) relativeAngle -= Math.PI * 2;
          while (relativeAngle < -Math.PI) relativeAngle += Math.PI * 2;

          // Check if in front of player (-60 to +60 deg)
          if (Math.abs(relativeAngle) < Math.PI / 2.4 && worldDist > 20) {
            const screenX = centerX + Math.tan(relativeAngle) * fov;
            const scale = Math.min(3.5, (fov / worldDist) * 0.45);
            renderList.push({
              dist: worldDist,
              screenX,
              scale,
              type: u.isEnemy ? 'enemyUnit' : 'friendlyUnit',
              entity: u,
            });
          }
        }

        // Buildings
        for (const b of engine.buildings) {
          const dx = b.x - playerX;
          const dy = b.y - playerY;
          const worldDist = Math.hypot(dx, dy);
          const entityAngle = Math.atan2(dy, dx);
          let relativeAngle = entityAngle - playerAngle;
          while (relativeAngle > Math.PI) relativeAngle -= Math.PI * 2;
          while (relativeAngle < -Math.PI) relativeAngle += Math.PI * 2;

          if (Math.abs(relativeAngle) < Math.PI / 2.4 && worldDist > 30) {
            const screenX = centerX + Math.tan(relativeAngle) * fov;
            const scale = Math.min(3.5, (fov / worldDist) * 0.55);
            renderList.push({
              dist: worldDist,
              screenX,
              scale,
              type: 'building',
              entity: b,
            });
          }
        }

        // Sort descending by distance (painter's algorithm)
        renderList.sort((a, b) => b.dist - a.dist);

        // Render each 3D entity
        for (const item of renderList) {
          const groundY = horizonY + (fov * 80) / (item.dist + 80);

          ctx.save();
          ctx.translate(item.screenX, groundY);

          if (item.type === 'enemyUnit' || item.type === 'friendlyUnit') {
            const u: LiveUnit = item.entity;
            const isEnemy = u.isEnemy;
            const w = 70 * item.scale;
            const h = 40 * item.scale;

            // Target lock box
            if (targetLocked && isEnemy && Math.abs(item.screenX - centerX) < 90) {
              ctx.strokeStyle = '#EF4444';
              ctx.lineWidth = 2;
              ctx.strokeRect(-w / 2 - 10, -h - 25, w + 20, h + 35);
              ctx.fillStyle = '#EF4444';
              ctx.font = '10px Share Tech Mono, monospace';
              ctx.textAlign = 'center';
              ctx.fillText(`LOCK: ${u.name.toUpperCase()} [${Math.round(item.dist)}m]`, 0, -h - 32);
            }

            // Tank Body 3D Wireframe / Shading
            if (visionMode === 'thermal') {
              ctx.fillStyle = isEnemy ? '#FF1144' : '#00E5FF';
            } else if (visionMode === 'nightVision') {
              ctx.fillStyle = isEnemy ? '#99FF33' : '#33FF99';
            } else {
              ctx.fillStyle = isEnemy ? '#991B1B' : '#1E40AF';
            }

            // Lower Hull & Treads
            ctx.fillRect(-w / 2, -h * 0.6, w, h * 0.6);
            ctx.fillStyle = '#111827';
            ctx.fillRect(-w / 2, -h * 0.3, w, h * 0.3);

            // Upper Turret
            ctx.fillStyle = isEnemy ? '#DC2626' : '#2563EB';
            ctx.fillRect(-w * 0.35, -h, w * 0.7, h * 0.45);

            // Gun Barrel pointing forward
            ctx.fillStyle = '#4B5563';
            ctx.fillRect(-w * 0.08, -h * 0.85, w * 0.16, h * 0.65);

            // Health bar over 3D unit
            const hpRatio = Math.max(0, u.health / u.maxHealth);
            ctx.fillStyle = 'rgba(0,0,0,0.8)';
            ctx.fillRect(-w / 2, -h - 14, w, 4 * item.scale);
            ctx.fillStyle = hpRatio > 0.5 ? '#10B981' : '#EF4444';
            ctx.fillRect(-w / 2, -h - 14, w * hpRatio, 4 * item.scale);

            // Distance Tag
            ctx.fillStyle = '#A5F3FC';
            ctx.font = `${Math.max(9, Math.round(11 * item.scale))}px Share Tech Mono, monospace`;
            ctx.textAlign = 'center';
            ctx.fillText(`${Math.round(item.dist)}m`, 0, 16 * item.scale);

          } else if (item.type === 'building') {
            const b: LiveBuilding = item.entity;
            const w = 120 * item.scale;
            const h = 90 * item.scale;

            ctx.fillStyle = b.isEnemy ? '#450A0A' : '#0F172A';
            ctx.strokeStyle = b.isEnemy ? '#EF4444' : '#00E5FF';
            ctx.lineWidth = 2 * item.scale;
            ctx.fillRect(-w / 2, -h, w, h);
            ctx.strokeRect(-w / 2, -h, w, h);

            // Roof tech
            ctx.fillStyle = '#1E293B';
            ctx.fillRect(-w * 0.35, -h * 1.25, w * 0.7, h * 0.25);

            ctx.fillStyle = '#FFFFFF';
            ctx.font = `${Math.max(9, Math.round(10 * item.scale))}px Share Tech Mono, monospace`;
            ctx.textAlign = 'center';
            ctx.fillText(b.name.toUpperCase(), 0, -h * 0.5);
          }

          ctx.restore();
        }
      }

      // 4. Recoil & Muzzle Flash FX
      if (muzzleFlash) {
        ctx.fillStyle = 'rgba(255, 235, 120, 0.45)';
        ctx.fillRect(0, 0, width, height);

        // Flash burst from cannon barrel center-bottom
        const flashGrad = ctx.createRadialGradient(centerX, height - 120, 10, centerX, height - 120, 300);
        flashGrad.addColorStop(0, '#FFFFFF');
        flashGrad.addColorStop(0.3, '#FBBF24');
        flashGrad.addColorStop(1, 'rgba(0,0,0,0)');
        ctx.fillStyle = flashGrad;
        ctx.beginPath();
        ctx.arc(centerX, height - 120, 300, 0, Math.PI * 2);
        ctx.fill();
      }

      // 5. Cockpit Glass Frame & Visor Overlay
      ctx.save();
      // Outer armored canopy frame
      ctx.lineWidth = 28;
      ctx.strokeStyle = '#0B111A';
      ctx.strokeRect(0, 0, width, height);

      // Corner rivets & tactical brackets
      ctx.fillStyle = '#1E293B';
      ctx.fillRect(0, 0, 90, 40);
      ctx.fillRect(width - 90, 0, 90, 40);
      ctx.fillRect(0, height - 40, 90, 40);
      ctx.fillRect(width - 90, height - 40, 90, 40);

      // Glass tinting based on vision mode
      if (visionMode === 'nightVision') {
        ctx.fillStyle = 'rgba(0, 255, 100, 0.08)';
        ctx.fillRect(0, 0, width, height);
      } else if (visionMode === 'thermal') {
        ctx.fillStyle = 'rgba(150, 0, 255, 0.08)';
        ctx.fillRect(0, 0, width, height);
      } else {
        ctx.fillStyle = 'rgba(0, 229, 255, 0.04)';
        ctx.fillRect(0, 0, width, height);
      }
      ctx.restore();

      // 6. Dynamic Targeting Reticle & Ballistic Lead
      const reticleColor = targetLocked ? '#EF4444' : '#00E5FF';
      ctx.save();
      ctx.translate(centerX, horizonY - 10 + recoil * 0.4);

      // Center crosshair
      ctx.strokeStyle = reticleColor;
      ctx.lineWidth = 1.5;
      ctx.beginPath();
      // Outer circle
      ctx.arc(0, 0, 36, 0, Math.PI * 2);
      ctx.stroke();

      // Tick marks
      ctx.beginPath();
      ctx.moveTo(-45, 0);
      ctx.lineTo(-24, 0);
      ctx.moveTo(24, 0);
      ctx.lineTo(45, 0);
      ctx.moveTo(0, -45);
      ctx.lineTo(0, -24);
      ctx.moveTo(0, 24);
      ctx.lineTo(0, 45);
      ctx.stroke();

      // Ballistic Lead Dot
      if (targetLocked) {
        ctx.fillStyle = '#EF4444';
        ctx.beginPath();
        ctx.arc(Math.sin(radarAngle * 2) * 12, -4, 4, 0, Math.PI * 2);
        ctx.fill();
        ctx.font = '10px Share Tech Mono, monospace';
        ctx.fillText('LEAD SOLVED', 48, -12);
      } else {
        ctx.fillStyle = reticleColor;
        ctx.beginPath();
        ctx.arc(0, 0, 2, 0, Math.PI * 2);
        ctx.fill();
      }
      ctx.restore();

      // 7. Holographic 360° Tactical Radar (Bottom-Right)
      const radarSize = 65;
      const radarX = width - radarSize - 40;
      const radarY = height - radarSize - 60;

      ctx.save();
      ctx.translate(radarX, radarY);

      // Radar background circle
      ctx.fillStyle = 'rgba(0, 15, 25, 0.85)';
      ctx.strokeStyle = '#00FF9D';
      ctx.lineWidth = 1.5;
      ctx.beginPath();
      ctx.arc(0, 0, radarSize, 0, Math.PI * 2);
      ctx.fill();
      ctx.stroke();

      // Radar rings
      ctx.strokeStyle = 'rgba(0, 255, 157, 0.3)';
      ctx.beginPath();
      ctx.arc(0, 0, radarSize * 0.5, 0, Math.PI * 2);
      ctx.stroke();

      // Crosshairs
      ctx.beginPath();
      ctx.moveTo(-radarSize, 0);
      ctx.lineTo(radarSize, 0);
      ctx.moveTo(0, -radarSize);
      ctx.lineTo(0, radarSize);
      ctx.stroke();

      // Sweep line
      ctx.strokeStyle = '#00FF9D';
      ctx.lineWidth = 2;
      ctx.beginPath();
      ctx.moveTo(0, 0);
      ctx.lineTo(Math.cos(radarAngle) * radarSize, Math.sin(radarAngle) * radarSize);
      ctx.stroke();

      // Unit blips on radar
      if (pilotedUnit) {
        for (const u of engine.units) {
          const dx = u.x - pilotedUnit.x;
          const dy = u.y - pilotedUnit.y;
          const dist = Math.hypot(dx, dy);
          if (dist < 600) {
            const blipDist = (dist / 600) * radarSize;
            const blipAngle = Math.atan2(dy, dx) - (pilotedUnit.heading + yawOffset) - Math.PI / 2;
            const bx = Math.cos(blipAngle) * blipDist;
            const by = Math.sin(blipAngle) * blipDist;

            ctx.fillStyle = u.isEnemy ? '#EF4444' : '#00E5FF';
            ctx.beginPath();
            ctx.arc(bx, by, u.isEnemy ? 3.5 : 2.5, 0, Math.PI * 2);
            ctx.fill();
          }
        }
      }

      ctx.restore();

      animId = requestAnimationFrame(render);
    };

    animId = requestAnimationFrame(render);
    return () => cancelAnimationFrame(animId);
  }, [engine, muzzleFlash, pitchOffset, pilotedUnit, radarAngle, recoil, targetLocked, visionMode, yawOffset]);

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

  const hpPercent = pilotedUnit ? Math.round((pilotedUnit.health / pilotedUnit.maxHealth) * 100) : 100;
  const reloadPercent = pilotedUnit ? Math.round((1 - pilotedUnit.reloadCooldown / pilotedUnit.reloadTime) * 100) : 100;

  return (
    <div className="relative w-full h-full bg-black select-none overflow-hidden font-mono">
      <canvas
        ref={canvasRef}
        className="w-full h-full cursor-crosshair block"
        onMouseMove={handleMouseMove}
        onClick={handleFire}
        onContextMenu={e => e.preventDefault()}
      />

      {/* Top Cockpit HUD */}
      <div className="absolute top-4 left-6 right-6 flex items-center justify-between pointer-events-none">
        {/* Left: Unit Identity & Hull Status */}
        <div className="bg-black/75 backdrop-blur-xs border border-cyan-500/40 rounded-lg p-3 w-72 pointer-events-auto shadow-lg shadow-cyan-950/40">
          <div className="flex items-center justify-between mb-1.5">
            <span className="text-cyan-300 font-bold text-sm tracking-wider flex items-center gap-1.5">
              <Shield className="w-4 h-4 text-cyan-400" />
              {pilotedUnit?.name.toUpperCase() || 'COMMAND BATTLE TANK'}
            </span>
            <span className="text-xs text-emerald-400 font-bold">ONLINE</span>
          </div>

          <div className="space-y-1.5">
            <div className="flex justify-between text-xs text-gray-300">
              <span>HULL INTEGRITY</span>
              <span className={hpPercent > 40 ? 'text-emerald-400 font-bold' : 'text-red-400 font-bold animate-pulse'}>
                {hpPercent}%
              </span>
            </div>
            <div className="w-full bg-gray-800 h-2 rounded overflow-hidden">
              <div
                className={`h-full transition-all duration-150 ${
                  hpPercent > 50 ? 'bg-emerald-500' : hpPercent > 25 ? 'bg-amber-500' : 'bg-red-500'
                }`}
                style={{ width: `${hpPercent}%` }}
              />
            </div>

            <div className="flex justify-between text-xs text-gray-300 pt-1">
              <span>MAIN CANNON RELOAD</span>
              <span className={reloadPercent >= 100 ? 'text-cyan-400 font-bold' : 'text-amber-400'}>
                {reloadPercent >= 100 ? 'READY' : `${reloadPercent}%`}
              </span>
            </div>
            <div className="w-full bg-gray-800 h-1.5 rounded overflow-hidden">
              <div
                className="h-full bg-cyan-400 transition-all duration-75"
                style={{ width: `${reloadPercent}%` }}
              />
            </div>
          </div>
        </div>

        {/* Center: Visor Mode & Reticle Notification */}
        <div className="flex flex-col items-center">
          <div className="bg-black/80 border border-cyan-500/50 rounded-full px-5 py-1 text-xs font-bold tracking-widest text-cyan-300 flex items-center space-x-2">
            <Eye className="w-3.5 h-3.5 text-cyan-400" />
            <span>VISOR SENSOR: {visionMode.toUpperCase()} [N]</span>
          </div>
          {targetLocked && (
            <div className="mt-2 bg-red-950/80 border border-red-500 text-red-300 text-xs font-bold px-4 py-0.5 rounded animate-pulse">
              HOSTILE LOCK ENGAGED [T]
            </div>
          )}
        </div>

        {/* Right: Quick Action Controls */}
        <div className="flex items-center space-x-3 pointer-events-auto">
          <button
            onClick={() => {
              setVisionMode(prev =>
                prev === 'standard' ? 'nightVision' : prev === 'nightVision' ? 'thermal' : 'standard'
              );
              soundManager.playSelect();
            }}
            className="bg-[#121E2E] hover:bg-cyan-950 border border-cyan-500/50 text-cyan-300 px-3.5 py-1.5 rounded-lg text-xs font-bold flex items-center gap-1.5 transition-colors cursor-pointer"
          >
            <Eye className="w-4 h-4" />
            SENSOR (N)
          </button>

          <button
            onClick={() => {
              setTargetLocked(prev => {
                const next = !prev;
                if (next) soundManager.playTargetLock();
                return next;
              });
            }}
            className={`border px-3.5 py-1.5 rounded-lg text-xs font-bold flex items-center gap-1.5 transition-colors cursor-pointer ${
              targetLocked
                ? 'bg-red-900 border-red-400 text-white'
                : 'bg-[#121E2E] hover:bg-red-950 border-cyan-500/50 text-cyan-300'
            }`}
          >
            <Target className="w-4 h-4" />
            TARGET LOCK (T)
          </button>

          <button
            onClick={onExitToRts}
            className="bg-emerald-600 hover:bg-emerald-500 text-black px-4 py-1.5 rounded-lg text-xs font-bold flex items-center gap-1.5 transition-colors cursor-pointer shadow-md shadow-emerald-950"
          >
            <ArrowLeft className="w-4 h-4" />
            EXIT TO RTS (V)
          </button>
        </div>
      </div>

      {/* Bottom Cockpit Status Bar */}
      <div className="absolute bottom-5 left-6 right-6 flex items-center justify-between pointer-events-none">
        <div className="bg-black/80 backdrop-blur-xs border border-cyan-500/30 rounded-lg px-4 py-2 text-xs text-gray-300 font-mono space-y-1">
          <div>[WASD] Drive Tank & Rotate Hull</div>
          <div>[MOUSE] Aim Turret Cannon</div>
          <div>[L-CLICK / SPACE] Fire 120mm Gun</div>
        </div>

        <div className="text-right text-xs text-cyan-400/80 bg-black/60 px-3 py-1.5 rounded border border-cyan-500/20">
          RADAR ACTIVE: 360° SECTOR DETECTION
        </div>
      </div>
    </div>
  );
};
