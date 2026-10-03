import React, { useRef, useEffect, useState, useCallback } from 'react';
import { CncGameStateEngine } from '../services/gameState';
import { LiveUnit, LiveBuilding } from '../types/game';
import { 
  Shield, 
  Crosshair, 
  LogOut, 
  ArrowLeft, 
  Activity, 
  Zap, 
  Eye, 
  AlertTriangle,
  Radio, 
  Sliders, 
  Camera, 
  Wrench,
  ChevronRight
} from 'lucide-react';
import { soundManager } from '../services/sound';

interface BunkerInternalViewProps {
  engine: CncGameStateEngine;
  onExitBunker: () => void;
  onStateChanged: () => void;
}

export const BunkerInternalView: React.FC<BunkerInternalViewProps> = ({
  engine,
  onExitBunker,
  onStateChanged,
}) => {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);

  // Bunker Building reference
  const garrisonBuilding: LiveBuilding | null = engine.playerBuilding ||
    engine.buildings.find(b => b.id === engine.playerPresence.garrisonBuildingId) ||
    engine.buildings.find(b => !b.isEnemy) || null;

  // Aiming through blast window
  const aimAngleRef = useRef<number>(0);
  const aimPitchRef = useRef<number>(0);
  const [recoil, setRecoil] = useState<number>(0);
  const [muzzleFlash, setMuzzleFlash] = useState<boolean>(false);
  const [radarAngle, setRadarAngle] = useState<number>(0);

  // Security CCTV camera cycle
  const [cctvCameraIndex, setCctvCameraIndex] = useState<number>(0);
  const cctvNames = [
    'CAM-01: NORTH EMBRASURE',
    'CAM-02: AETHER FISSURE SECTOR',
    'CAM-03: PERIMETER BATTERY',
    'CAM-04: MAIN OUTPOST GATE'
  ];

  // Mouse aim tracking inside blast slit
  const handleMouseMove = useCallback((e: React.MouseEvent<HTMLCanvasElement>) => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const rect = canvas.getBoundingClientRect();
    const normX = (e.clientX - (rect.left + rect.width / 2)) / (rect.width / 2);
    const normY = (e.clientY - (rect.top + rect.height / 2)) / (rect.height / 2);

    // Aim within panoramic forward window (-65° to +65°)
    aimAngleRef.current = normX * 0.95;
    aimPitchRef.current = Math.max(-0.45, Math.min(0.45, -normY * 0.45));
  }, []);

  // Fire Bunker Defense Cannon through embrasure
  const handleFire = useCallback(() => {
    if (!garrisonBuilding) return;

    const baseAngle = aimAngleRef.current;
    const fired = engine.manualFirePrimary(baseAngle, aimPitchRef.current);
    if (fired) {
      setRecoil(16);
      setMuzzleFlash(true);
      setTimeout(() => setMuzzleFlash(false), 70);
      soundManager.playCannonShot();
      onStateChanged();
    }
  }, [engine, garrisonBuilding, onStateChanged]);

  // Handle Exit Building
  const handleExitBuilding = useCallback(() => {
    engine.exitBuilding();
    onStateChanged();
    onExitBunker();
  }, [engine, onExitBunker, onStateChanged]);

  // Global hotkeys inside bunker
  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      const key = e.key.toLowerCase();
      if (key === 'e' || key === 'escape') {
        handleExitBuilding();
      } else if (key === 'v' || key === 'm') {
        onExitBunker();
      } else if (key === ' ' || key === 'spacebar') {
        e.preventDefault();
        handleFire();
      } else if (key === 'c') {
        setCctvCameraIndex(prev => (prev + 1) % cctvNames.length);
        soundManager.playSelect();
      }
    };

    window.addEventListener('keydown', handleKeyDown);
    return () => window.removeEventListener('keydown', handleKeyDown);
  }, [handleExitBuilding, handleFire, onExitBunker, cctvNames.length]);

  // Render Internal Bunker View with Blast Window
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

      // 1. CLEAR & BACKGROUND
      ctx.fillStyle = '#080C14';
      ctx.fillRect(0, 0, width, height);

      // 2. EXTERIOR BATTLEFIELD VIEW (VISIBLE THROUGH CENTRAL BLAST WINDOW SLIT)
      // The blast slit is a wide horizontal viewport in the middle of the screen
      const slitW = width * 0.72;
      const slitH = height * 0.52;
      const slitX = (width - slitW) / 2;
      const slitY = height * 0.18 + recoil * 0.4;

      ctx.save();
      // Clip rendering exclusively to the reinforced blast slit window
      ctx.beginPath();
      ctx.roundRect(slitX, slitY, slitW, slitH, 12);
      ctx.clip();

      // Outside Sky
      const skyGrad = ctx.createLinearGradient(0, slitY, 0, slitY + slitH * 0.55);
      skyGrad.addColorStop(0, '#040711');
      skyGrad.addColorStop(0.7, '#0C1626');
      skyGrad.addColorStop(1, '#1A293D');
      ctx.fillStyle = skyGrad;
      ctx.fillRect(slitX, slitY, slitW, slitH * 0.55);

      // Outside Ground
      const groundY = slitY + slitH * 0.52 + aimPitchRef.current * 120;
      ctx.fillStyle = '#090F18';
      ctx.fillRect(slitX, groundY, slitW, slitY + slitH - groundY);

      // Outside Horizon Glow
      const horizGrad = ctx.createLinearGradient(0, groundY - 25, 0, groundY + 15);
      horizGrad.addColorStop(0, 'rgba(0, 229, 255, 0)');
      horizGrad.addColorStop(0.5, 'rgba(0, 229, 255, 0.22)');
      horizGrad.addColorStop(1, 'rgba(0, 0, 0, 0)');
      ctx.fillStyle = horizGrad;
      ctx.fillRect(slitX, groundY - 25, slitW, 40);

      // Outside Ground Grid Lines
      ctx.strokeStyle = 'rgba(0, 229, 255, 0.16)';
      ctx.lineWidth = 1;
      const fov = 450;
      for (let i = -10; i <= 10; i++) {
        const lineAngle = i * (Math.PI / 18);
        const relAngle = lineAngle - aimAngleRef.current;
        if (Math.abs(relAngle) < Math.PI / 2.2) {
          const sx = centerX + Math.tan(relAngle) * fov;
          ctx.beginPath();
          ctx.moveTo(centerX, groundY);
          ctx.lineTo(sx, slitY + slitH);
          ctx.stroke();
        }
      }

      // Render Outside Entities visible through blast window
      const bldgX = garrisonBuilding ? garrisonBuilding.x : 400;
      const bldgY = garrisonBuilding ? garrisonBuilding.y : 300;

      for (const u of engine.units) {
        const dx = u.x - bldgX;
        const dy = u.y - bldgY;
        const dist = Math.hypot(dx, dy);

        if (dist > 15 && dist < 700) {
          const entityAngle = Math.atan2(dy, dx);
          let relAngle = entityAngle - aimAngleRef.current;
          while (relAngle > Math.PI) relAngle -= Math.PI * 2;
          while (relAngle < -Math.PI) relAngle += Math.PI * 2;

          if (Math.abs(relAngle) < Math.PI / 2.8) {
            const sx = centerX + Math.tan(relAngle) * fov;
            const sy = groundY + (fov * 40) / (dist + 50);
            const scale = Math.min(3.5, (fov / dist) * 0.45);
            const w = 65 * scale;
            const h = 38 * scale;

            ctx.save();
            ctx.translate(sx, sy);

            // Unit Hull
            ctx.fillStyle = u.isEnemy ? '#DC2626' : '#2563EB';
            ctx.fillRect(-w / 2, -h, w, h * 0.65);
            // Unit Turret
            ctx.fillStyle = u.isEnemy ? '#991B1B' : '#1D4ED8';
            ctx.fillRect(-w * 0.3, -h * 1.35, w * 0.6, h * 0.5);
            // Barrel
            ctx.fillStyle = '#111827';
            ctx.fillRect(-w * 0.08, -h * 1.25, w * 0.16, h * 0.7);

            // Health bar
            const hpRatio = Math.max(0, u.health / u.maxHealth);
            ctx.fillStyle = 'rgba(0,0,0,0.8)';
            ctx.fillRect(-w / 2, -h * 1.6, w, 3.5);
            ctx.fillStyle = hpRatio > 0.4 ? '#10B981' : '#EF4444';
            ctx.fillRect(-w / 2, -h * 1.6, w * hpRatio, 3.5);

            // Hostile Target Tag
            if (u.isEnemy) {
              ctx.strokeStyle = '#EF4444';
              ctx.lineWidth = 1.5;
              ctx.strokeRect(-w / 2 - 4, -h * 1.4 - 2, w + 8, h * 1.4 + 4);
              ctx.fillStyle = '#F87171';
              ctx.font = '10px Share Tech Mono, monospace';
              ctx.textAlign = 'center';
              ctx.fillText(`${u.name.toUpperCase()} [${Math.round(dist)}m]`, 0, -h * 1.75);
            }

            ctx.restore();
          }
        }
      }

      // Outside Glass Tint & Horizon Dust Lines
      ctx.fillStyle = 'rgba(0, 229, 255, 0.05)';
      ctx.fillRect(slitX, slitY, slitW, slitH);

      // Glass reflection diagonal sweep
      const sweepGrad = ctx.createLinearGradient(slitX, slitY, slitX + slitW, slitY + slitH);
      sweepGrad.addColorStop(0, 'rgba(255, 255, 255, 0.08)');
      sweepGrad.addColorStop(0.3, 'rgba(255, 255, 255, 0.01)');
      sweepGrad.addColorStop(0.7, 'rgba(255, 255, 255, 0.05)');
      sweepGrad.addColorStop(1, 'rgba(255, 255, 255, 0.01)');
      ctx.fillStyle = sweepGrad;
      ctx.fillRect(slitX, slitY, slitW, slitH);

      // Crosshair through Blast Window: directly tracks aim angle and pitch inside embrasure slit
      const crosshairX = Math.max(slitX + 30, Math.min(slitX + slitW - 30, centerX + aimAngleRef.current * 180));
      const crosshairY = Math.max(slitY + 30, Math.min(slitY + slitH - 30, (slitY + slitH * 0.5) - aimPitchRef.current * (slitH * 0.4)));
      ctx.strokeStyle = '#00FF9D';
      ctx.lineWidth = 1.5;
      ctx.beginPath();
      ctx.arc(crosshairX, crosshairY, 26, 0, Math.PI * 2);
      ctx.moveTo(crosshairX - 38, crosshairY); ctx.lineTo(crosshairX - 12, crosshairY);
      ctx.moveTo(crosshairX + 12, crosshairY); ctx.lineTo(crosshairX + 38, crosshairY);
      ctx.moveTo(crosshairX, crosshairY - 38); ctx.lineTo(crosshairX, crosshairY - 12);
      ctx.moveTo(crosshairX, crosshairY + 12); ctx.lineTo(crosshairX, crosshairY + 38);
      ctx.stroke();

      ctx.restore(); // Restore outer canvas clipping

      // 3. INTERNAL BUNKER CONCRETE & ARMOR ARCHITECTURE
      // Heavy Reinforced Concrete Casemate Walls surrounding the slit
      ctx.fillStyle = '#18202C';
      // Top wall
      ctx.fillRect(0, 0, width, slitY);
      // Bottom wall
      ctx.fillRect(0, slitY + slitH, width, height - (slitY + slitH));
      // Left wall
      ctx.fillRect(0, slitY, slitX, slitH);
      // Right wall
      ctx.fillRect(slitX + slitW, slitY, width - (slitX + slitW), slitH);

      // Industrial Steel Window Frame & Heavy Armor Bevel
      ctx.strokeStyle = '#384B60';
      ctx.lineWidth = 12;
      ctx.strokeRect(slitX - 6, slitY - 6, slitW + 12, slitH + 12);

      // Warning Hazard Stripes along lower embrasure
      const stripeH = 14;
      const stripeY = slitY + slitH + 6;
      ctx.save();
      ctx.beginPath();
      ctx.rect(slitX, stripeY, slitW, stripeH);
      ctx.clip();
      for (let x = slitX - 40; x < slitX + slitW + 40; x += 28) {
        ctx.fillStyle = '#EAB308';
        ctx.beginPath();
        ctx.moveTo(x, stripeY + stripeH);
        ctx.lineTo(x + 14, stripeY);
        ctx.lineTo(x + 28, stripeY);
        ctx.lineTo(x + 14, stripeY + stripeH);
        ctx.fill();
        ctx.fillStyle = '#111827';
        ctx.beginPath();
        ctx.moveTo(x + 14, stripeY + stripeH);
        ctx.lineTo(x + 28, stripeY);
        ctx.lineTo(x + 42, stripeY);
        ctx.lineTo(x + 28, stripeY + stripeH);
        ctx.fill();
      }
      ctx.restore();

      // Heavy Armor Rivets on Bunker Frame
      ctx.fillStyle = '#64748B';
      for (let x = slitX; x <= slitX + slitW; x += 60) {
        ctx.beginPath();
        ctx.arc(x, slitY - 14, 4, 0, Math.PI * 2);
        ctx.fill();
        ctx.beginPath();
        ctx.arc(x, slitY + slitH + 28, 4, 0, Math.PI * 2);
        ctx.fill();
      }

      // Ceiling Steel I-Beam Girder
      ctx.fillStyle = '#0F172A';
      ctx.fillRect(0, 0, width, 24);
      ctx.fillStyle = '#334155';
      ctx.fillRect(0, 22, width, 3);

      // Red/Amber Emergency Bulkhead Light Bar on top
      ctx.fillStyle = '#EF4444';
      ctx.shadowColor = '#EF4444';
      ctx.shadowBlur = 12;
      ctx.fillRect(centerX - 80, 8, 160, 6);
      ctx.shadowBlur = 0;

      // 4. TWIN-LINKED DEFENSE CANNON TURRET BARRELS IN EMBRASURE
      const barrelX1 = centerX - 65;
      const barrelX2 = centerX + 65;
      const barrelY = slitY + slitH - 10 + recoil * 1.5;

      // Left Heavy Barrel
      ctx.fillStyle = '#1F2937';
      ctx.fillRect(barrelX1 - 12, barrelY, 24, 60);
      ctx.fillStyle = '#00E5FF';
      ctx.fillRect(barrelX1 - 3, barrelY + 10, 6, 40);

      // Right Heavy Barrel
      ctx.fillStyle = '#1F2937';
      ctx.fillRect(barrelX2 - 12, barrelY, 24, 60);
      ctx.fillStyle = '#00E5FF';
      ctx.fillRect(barrelX2 - 3, barrelY + 10, 6, 40);

      // Muzzle Flash Effect
      if (muzzleFlash) {
        ctx.fillStyle = 'rgba(255, 230, 100, 0.45)';
        ctx.fillRect(slitX, slitY, slitW, slitH);
      }

      setRecoil(prev => (prev > 0.5 ? prev * 0.78 : 0));
      setRadarAngle(prev => (prev + 0.04) % (Math.PI * 2));

      animId = requestAnimationFrame(render);
    };

    animId = requestAnimationFrame(render);
    return () => cancelAnimationFrame(animId);
  }, [engine.units, garrisonBuilding, muzzleFlash, recoil]);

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

  const bldgHp = garrisonBuilding?.health || 100;
  const bldgMaxHp = garrisonBuilding?.maxHealth || 100;
  const hpPercent = Math.round((bldgHp / bldgMaxHp) * 100);

  return (
    <div className="relative w-full h-full bg-[#05080E] select-none overflow-hidden font-mono">
      <canvas
        ref={canvasRef}
        className="w-full h-full cursor-crosshair block"
        onMouseMove={handleMouseMove}
        onClick={handleFire}
        onContextMenu={e => e.preventDefault()}
      />

      {/* TOP HEADER: Bunker Status & Actions */}
      <div className="absolute top-4 left-4 right-4 flex items-center justify-between z-20 pointer-events-none">
        {/* Left: Fortification Integrity Matrix */}
        <div className="bg-[#090E16]/95 backdrop-blur-md border border-cyan-500/40 rounded-xl p-3 w-80 shadow-2xl pointer-events-auto">
          <div className="flex items-center justify-between mb-1.5">
            <span className="font-black text-cyan-300 text-xs flex items-center gap-1.5 tracking-wider">
              <Shield className="w-4 h-4 text-cyan-400" />
              BUNKER: {garrisonBuilding?.name.toUpperCase() || 'FORTRESS'}
            </span>
            <span className="bg-emerald-950 text-emerald-300 text-[10px] px-2 py-0.5 rounded font-bold border border-emerald-600 animate-pulse">
              PLAYER CONCEALED
            </span>
          </div>

          <div className="space-y-1">
            <div className="flex justify-between text-[11px] text-gray-300">
              <span>STRUCTURE SHIELD:</span>
              <span className={hpPercent > 35 ? 'text-emerald-400 font-bold' : 'text-red-400 font-bold animate-pulse'}>
                {Math.round(bldgHp)} / {bldgMaxHp} ({hpPercent}%)
              </span>
            </div>
            <div className="w-full bg-gray-800 h-1.5 rounded overflow-hidden">
              <div
                className={`h-full transition-all ${hpPercent > 45 ? 'bg-emerald-500' : 'bg-red-500'}`}
                style={{ width: `${hpPercent}%` }}
              />
            </div>
            <div className="flex justify-between text-[10px] text-gray-400 pt-0.5">
              <span>DEFENSE SYSTEM:</span>
              <span className="text-cyan-400 font-bold">TWIN LASER EMBRASURE</span>
            </div>
          </div>
        </div>

        {/* Center: Instruction Banner */}
        <div className="bg-black/80 backdrop-blur-xs border border-cyan-500/30 rounded-full px-5 py-2 text-xs text-cyan-300 font-bold flex items-center space-x-3 pointer-events-none shadow-xl">
          <Eye className="w-4 h-4 text-cyan-400" />
          <span>INTERNAL BUNKER VIEW // COMMAND EMBRASURE ACTIVE</span>
        </div>

        {/* Right: Exit / RTS Buttons */}
        <div className="flex items-center space-x-2.5 pointer-events-auto">
          <button
            onClick={handleExitBuilding}
            className="bg-amber-950 hover:bg-amber-900 border-2 border-amber-400 text-amber-200 px-5 py-2.5 rounded-xl text-xs font-black flex items-center gap-2 shadow-2xl transition-transform active:scale-95 cursor-pointer animate-pulse"
            title="Step back out onto the battlefield [E]"
          >
            <LogOut className="w-4 h-4 text-amber-400" />
            <span>EXIT BUILDING [E]</span>
          </button>

          <button
            onClick={onExitBunker}
            className="bg-emerald-600 hover:bg-emerald-500 text-black px-4 py-2.5 rounded-xl text-xs font-black flex items-center gap-1.5 shadow-xl transition-colors cursor-pointer"
            title="Switch back to Planetary Globe View [V]"
          >
            <ArrowLeft className="w-4 h-4" />
            <span>GLOBE RTS (V)</span>
          </button>
        </div>
      </div>

      {/* LEFT SIDE PANEL: CCTV External Feeds & Diagnostic Matrix */}
      <div className="absolute left-4 top-28 bottom-16 w-64 bg-[#090E16]/90 backdrop-blur-md border border-[#1E293B] rounded-xl p-3 flex flex-col justify-between z-10 pointer-events-auto shadow-2xl">
        <div>
          <div className="flex items-center justify-between border-b border-[#1E293B] pb-1.5 mb-2.5">
            <span className="text-xs font-bold text-gray-300 flex items-center gap-1.5">
              <Camera className="w-3.5 h-3.5 text-cyan-400" />
              EXTERNAL CCTV FEED
            </span>
            <button
              onClick={() => setCctvCameraIndex(prev => (prev + 1) % cctvNames.length)}
              className="text-[10px] bg-cyan-950 hover:bg-cyan-900 text-cyan-300 px-1.5 py-0.5 rounded border border-cyan-800 flex items-center gap-1 cursor-pointer"
            >
              CYCLE (C)
            </button>
          </div>

          {/* CCTV Feed Screen */}
          <div className="relative w-full h-32 bg-black rounded border border-cyan-500/40 overflow-hidden mb-3">
            <div className="absolute inset-0 bg-[radial-gradient(ellipse_at_center,rgba(0,229,255,0.15)_0%,rgba(0,0,0,0.85)_100%)]" />
            <div className="absolute top-1.5 left-2 text-[9px] text-cyan-400 font-bold tracking-widest">
              LIVE REC ● {cctvNames[cctvCameraIndex]}
            </div>
            <div className="absolute bottom-2 left-2 text-[9px] text-gray-400">
              SECTOR 07 // SENSORS OK
            </div>
            {/* Scanline Overlay */}
            <div className="absolute inset-0 bg-[repeating-linear-gradient(transparent_0px,transparent_2px,rgba(0,229,255,0.06)_2px,rgba(0,229,255,0.06)_4px)] pointer-events-none" />
          </div>

          <div className="space-y-2 text-[11px] text-gray-300">
            <div className="flex justify-between border-b border-[#1E293B]/60 pb-1">
              <span>ATMOSPHERE PURIFIER:</span>
              <span className="text-emerald-400 font-bold">100% NOMINAL</span>
            </div>
            <div className="flex justify-between border-b border-[#1E293B]/60 pb-1">
              <span>BLAST DOORS:</span>
              <span className="text-emerald-400 font-bold">SEALED</span>
            </div>
            <div className="flex justify-between border-b border-[#1E293B]/60 pb-1">
              <span>COMMANDER VITALS:</span>
              <span className="text-emerald-400 font-bold">OPTIMAL (120 HP)</span>
            </div>
          </div>
        </div>

        {/* Quick Nanite Repair in Bunker */}
        <button
          onClick={() => {
            if (garrisonBuilding && engine.credits >= 100 && garrisonBuilding.health < garrisonBuilding.maxHealth) {
              engine.credits -= 100;
              garrisonBuilding.health = Math.min(garrisonBuilding.maxHealth, garrisonBuilding.health + 300);
              soundManager.playSelect();
              engine.log(`[BUNKER REPAIR] Nanites reinforced fortress walls. +300 HP`);
              onStateChanged();
            }
          }}
          className="w-full bg-[#132A1C] hover:bg-[#1C3E2A] text-emerald-300 py-2 rounded-lg text-xs font-bold border border-emerald-600 flex items-center justify-center gap-1.5 transition-colors cursor-pointer"
        >
          <Wrench className="w-3.5 h-3.5" />
          <span>REINFORCE SHIELDS ($100)</span>
        </button>
      </div>

      {/* RIGHT SIDE PANEL: Tactical Sensor Radar */}
      <div className="absolute right-4 top-28 bottom-16 w-64 bg-[#090E16]/90 backdrop-blur-md border border-[#1E293B] rounded-xl p-3 flex flex-col justify-between z-10 pointer-events-auto shadow-2xl">
        <div>
          <div className="flex items-center justify-between border-b border-[#1E293B] pb-1.5 mb-2.5">
            <span className="text-xs font-bold text-gray-300 flex items-center gap-1.5">
              <Radio className="w-3.5 h-3.5 text-cyan-400" />
              TACTICAL RADAR
            </span>
            <span className="text-[10px] text-cyan-400 font-bold">360° SWEEP</span>
          </div>

          {/* Radar Canvas */}
          <div className="relative w-full h-44 bg-black rounded-lg border border-cyan-500/40 flex items-center justify-center overflow-hidden mb-3">
            <svg className="w-full h-full p-2" viewBox="-80 -80 160 160">
              <circle cx="0" cy="0" r="72" fill="#040810" stroke="#00FF9D" strokeWidth="1.5" />
              <circle cx="0" cy="0" r="48" fill="none" stroke="#00FF9D" strokeWidth="0.8" strokeDasharray="3 3" opacity="0.6" />
              <circle cx="0" cy="0" r="24" fill="none" stroke="#00FF9D" strokeWidth="0.8" strokeDasharray="2 2" opacity="0.4" />
              <line x1="-72" y1="0" x2="72" y2="0" stroke="#00FF9D" strokeWidth="0.5" opacity="0.4" />
              <line x1="0" y1="-72" x2="0" y2="72" stroke="#00FF9D" strokeWidth="0.5" opacity="0.4" />

              {/* Radar Sweep Line */}
              <line
                x1="0"
                y1="0"
                x2={Math.cos(radarAngle) * 72}
                y2={Math.sin(radarAngle) * 72}
                stroke="#00FF9D"
                strokeWidth="1.5"
                opacity="0.85"
              />

              {/* Center Bunker Blip */}
              <rect x="-4" y="-4" width="8" height="8" fill="#00E5FF" rx="1" />

              {/* Outside Unit Blips */}
              {engine.units.map(u => {
                const bX = garrisonBuilding ? garrisonBuilding.x : 400;
                const bY = garrisonBuilding ? garrisonBuilding.y : 300;
                const dx = (u.x - bX) * 0.12;
                const dy = (u.y - bY) * 0.12;
                const d = Math.hypot(dx, dy);
                if (d > 70) return null;

                return (
                  <circle
                    key={u.id}
                    cx={dx}
                    cy={dy}
                    r={u.isEnemy ? 3.5 : 2.5}
                    fill={u.isEnemy ? '#EF4444' : '#00E5FF'}
                  />
                );
              })}
            </svg>
          </div>

          <div className="text-[11px] text-gray-400 space-y-1">
            <div className="flex justify-between">
              <span>ACTIVE DEFENSE:</span>
              <span className="text-cyan-300 font-bold">READY TO FIRE</span>
            </div>
            <div className="flex justify-between">
              <span>COMMANDER STATUS:</span>
              <span className="text-emerald-400 font-bold">SAFE INSIDE</span>
            </div>
          </div>
        </div>

        {/* Primary Fire Button */}
        <button
          onClick={handleFire}
          className="w-full bg-cyan-600 hover:bg-cyan-500 text-black py-2.5 rounded-lg text-xs font-black flex items-center justify-center gap-1.5 shadow-lg transition-transform active:scale-95 cursor-pointer"
        >
          <Crosshair className="w-4 h-4" />
          <span>FIRE DEFENSE CANNON (SPACE)</span>
        </button>
      </div>

      {/* BOTTOM CONTROLS HINT BAR */}
      <div className="absolute bottom-3 left-4 right-4 flex items-center justify-between text-xs pointer-events-none">
        <div className="bg-black/85 backdrop-blur-md border border-cyan-500/30 rounded-lg px-4 py-1.5 text-gray-300 space-x-3 pointer-events-auto">
          <span className="text-cyan-300 font-bold">[L-CLICK / SPACE]</span>
          <span>Fire Defense Battery</span>
          <span className="text-cyan-300 font-bold">[MOUSE MOVE]</span>
          <span>Aim Turret</span>
          <span className="text-amber-300 font-bold">[E]</span>
          <span>Exit Building (Back to Battlefield)</span>
          <span className="text-cyan-300 font-bold">[V]</span>
          <span>Globe RTS View</span>
        </div>

        <div className="bg-emerald-950/80 border border-emerald-500/40 text-emerald-300 px-3 py-1 rounded text-xs font-bold">
          CONCEALED IN BUNKER: 100% PROTECTION
        </div>
      </div>
    </div>
  );
};
