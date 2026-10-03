import React, { useRef, useEffect, useState, useCallback } from 'react';
import { CncGameStateEngine } from '../services/gameState';
import { LiveUnit, LiveBuilding } from '../types/game';

interface CncBattlefieldProps {
  engine: CncGameStateEngine;
  onRefresh: () => void;
}

export const CncBattlefield: React.FC<CncBattlefieldProps> = ({ engine, onRefresh }) => {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);

  // Camera & view state
  const [camera, setCamera] = useState<{ x: number; y: number; zoom: number }>({
    x: 0,
    y: 0,
    zoom: 1.0,
  });

  // Mouse interaction state
  const [isMouseDown, setIsMouseDown] = useState(false);
  const [dragStart, setDragStart] = useState<{ x: number; y: number } | null>(null);
  const [dragCurrent, setDragCurrent] = useState<{ x: number; y: number } | null>(null);
  const [mouseWorldPos, setMouseWorldPos] = useState<{ x: number; y: number }>({ x: 0, y: 0 });

  // Convert screen coordinates to world coordinates
  const screenToWorld = useCallback((screenX: number, screenY: number) => {
    return {
      x: (screenX - camera.x) / camera.zoom,
      y: (screenY - camera.y) / camera.zoom,
    };
  }, [camera]);

  // Handle WASD & Keyboard inputs
  useEffect(() => {
    const keysDown = new Set<string>();

    const handleKeyDown = (e: KeyboardEvent) => {
      keysDown.add(e.key.toLowerCase());
    };

    const handleKeyUp = (e: KeyboardEvent) => {
      keysDown.delete(e.key.toLowerCase());
    };

    window.addEventListener('keydown', handleKeyDown);
    window.addEventListener('keyup', handleKeyUp);

    const interval = setInterval(() => {
      const w = keysDown.has('w') || keysDown.has('arrowup');
      const s = keysDown.has('s') || keysDown.has('arrowdown');
      const a = keysDown.has('a') || keysDown.has('arrowleft');
      const d = keysDown.has('d') || keysDown.has('arrowright');

      if (!w && !s && !a && !d) return;

      const selectedUnits = engine.units.filter(u => u.isSelected && !u.isEnemy);
      if (selectedUnits.length > 0) {
        // Direct unit WASD drive
        let dx = 0;
        let dy = 0;
        if (w) dy -= 1;
        if (s) dy += 1;
        if (a) dx -= 1;
        if (d) dx += 1;
        engine.manualDriveSelected(dx, dy, 0.03);
        onRefresh();
      } else {
        // Pan camera
        setCamera(prev => ({
          ...prev,
          x: prev.x + (a ? 18 : d ? -18 : 0),
          y: prev.y + (w ? 18 : s ? -18 : 0),
        }));
      }
    }, 30);

    return () => {
      window.removeEventListener('keydown', handleKeyDown);
      window.removeEventListener('keyup', handleKeyUp);
      clearInterval(interval);
    };
  }, [engine, onRefresh]);

  // Main Canvas Rendering Loop
  useEffect(() => {
    let animId: number;

    const render = () => {
      const canvas = canvasRef.current;
      if (!canvas) return;
      const ctx = canvas.getContext('2d');
      if (!ctx) return;

      const width = canvas.width;
      const height = canvas.height;

      // Clear background
      ctx.fillStyle = '#080C14';
      ctx.fillRect(0, 0, width, height);

      ctx.save();
      // Apply Camera Transform
      ctx.translate(camera.x, camera.y);
      ctx.scale(camera.zoom, camera.zoom);

      // 1. Draw Grid Ground
      const gridSize = 60;
      ctx.lineWidth = 1;
      ctx.strokeStyle = '#121A28';
      const startX = -camera.x / camera.zoom - 100;
      const endX = startX + width / camera.zoom + 200;
      const startY = -camera.y / camera.zoom - 100;
      const endY = startY + height / camera.zoom + 200;

      for (let x = Math.floor(startX / gridSize) * gridSize; x < endX; x += gridSize) {
        ctx.beginPath();
        ctx.moveTo(x, startY);
        ctx.lineTo(x, endY);
        ctx.stroke();
      }
      for (let y = Math.floor(startY / gridSize) * gridSize; y < endY; y += gridSize) {
        ctx.beginPath();
        ctx.moveTo(startX, y);
        ctx.lineTo(endX, y);
        ctx.stroke();
      }

      // 2. Draw Metal / Aether Crystal Resource Fissures
      for (const spot of engine.metalSpots) {
        ctx.save();
        ctx.translate(spot.x, spot.y);

        // Glow ring
        const grad = ctx.createRadialGradient(0, 0, 10, 0, 0, 50);
        grad.addColorStop(0, 'rgba(0, 229, 255, 0.45)');
        grad.addColorStop(0.7, 'rgba(0, 255, 157, 0.15)');
        grad.addColorStop(1, 'rgba(0, 229, 255, 0)');
        ctx.fillStyle = grad;
        ctx.beginPath();
        ctx.arc(0, 0, 50, 0, Math.PI * 2);
        ctx.fill();

        // Crystal spikes
        ctx.fillStyle = '#00FF9D';
        ctx.strokeStyle = '#00E5FF';
        ctx.lineWidth = 2;
        for (let i = 0; i < 6; i++) {
          const angle = (i * Math.PI) / 3;
          ctx.beginPath();
          ctx.moveTo(Math.cos(angle) * 8, Math.sin(angle) * 8);
          ctx.lineTo(Math.cos(angle + 0.2) * 26, Math.sin(angle + 0.2) * 26);
          ctx.lineTo(Math.cos(angle + 0.4) * 12, Math.sin(angle + 0.4) * 12);
          ctx.closePath();
          ctx.fill();
          ctx.stroke();
        }

        // Label
        ctx.fillStyle = '#00E5FF';
        ctx.font = '10px Share Tech Mono, monospace';
        ctx.textAlign = 'center';
        ctx.fillText('AETHER CRYSTAL', 0, 36);
        ctx.restore();
      }

      // 3. Draw Buildings
      for (const b of engine.buildings) {
        ctx.save();
        ctx.translate(b.x, b.y);

        const isFriendly = !b.isEnemy;
        const baseColor = isFriendly
          ? b.faction === 'usa' ? '#1E3A8A' : b.faction === 'china' ? '#B91C1C' : '#047857'
          : '#7F1D1D';
        const trimColor = isFriendly ? '#00E5FF' : '#EF4444';

        // Selection ring
        if (b.isSelected) {
          ctx.strokeStyle = '#00FF9D';
          ctx.lineWidth = 2;
          ctx.setLineDash([6, 4]);
          ctx.strokeRect(-b.width / 2 - 8, -b.height / 2 - 8, b.width + 16, b.height + 16);
          ctx.setLineDash([]);
        }

        // Shadow
        ctx.fillStyle = 'rgba(0,0,0,0.5)';
        ctx.fillRect(-b.width / 2 + 6, -b.height / 2 + 8, b.width, b.height);

        // Main Structure Body
        ctx.fillStyle = baseColor;
        ctx.strokeStyle = trimColor;
        ctx.lineWidth = 2.5;
        ctx.fillRect(-b.width / 2, -b.height / 2, b.width, b.height);
        ctx.strokeRect(-b.width / 2, -b.height / 2, b.width, b.height);

        // Tech Details / Roof Armor
        ctx.fillStyle = '#111827';
        ctx.fillRect(-b.width / 2 + 10, -b.height / 2 + 10, b.width - 20, b.height - 20);

        // Turret or Power Core Detail
        if (b.defId.includes('battery') || b.defId.includes('cannon')) {
          // Defense turret gun
          ctx.fillStyle = '#374151';
          ctx.beginPath();
          ctx.arc(0, 0, 16, 0, Math.PI * 2);
          ctx.fill();
          ctx.stroke();
          // Gun barrel
          ctx.fillStyle = '#6B7280';
          ctx.fillRect(4, -4, 22, 8);
        } else if (b.defId.includes('power') || b.defId.includes('nuclear') || b.defId.includes('solar')) {
          // Glowing reactor core
          const coreGrad = ctx.createRadialGradient(0, 0, 2, 0, 0, 15);
          coreGrad.addColorStop(0, '#FFFFFF');
          coreGrad.addColorStop(0.5, isFriendly ? '#00E5FF' : '#F59E0B');
          coreGrad.addColorStop(1, 'rgba(0,0,0,0)');
          ctx.fillStyle = coreGrad;
          ctx.beginPath();
          ctx.arc(0, 0, 15, 0, Math.PI * 2);
          ctx.fill();
        }

        // Construction Scaffolding Overlay if constructing
        if (b.isConstructing) {
          ctx.fillStyle = 'rgba(245, 158, 11, 0.4)';
          ctx.fillRect(-b.width / 2, -b.height / 2, b.width, b.height * (1 - b.constructionProgress));
          ctx.fillStyle = '#F59E0B';
          ctx.font = '10px Share Tech Mono, monospace';
          ctx.textAlign = 'center';
          ctx.fillText(`BUILDING: ${Math.round(b.constructionProgress * 100)}%`, 0, 0);
        }

        // Health Bar
        const barWidth = b.width;
        const hpPercent = Math.max(0, b.health / b.maxHealth);
        ctx.fillStyle = 'rgba(0, 0, 0, 0.7)';
        ctx.fillRect(-barWidth / 2, -b.height / 2 - 14, barWidth, 6);
        ctx.fillStyle = hpPercent > 0.5 ? '#10B981' : hpPercent > 0.25 ? '#F59E0B' : '#EF4444';
        ctx.fillRect(-barWidth / 2, -b.height / 2 - 14, barWidth * hpPercent, 6);

        // Building Name Tag
        ctx.fillStyle = '#E5E7EB';
        ctx.font = '10px Share Tech Mono, monospace';
        ctx.textAlign = 'center';
        ctx.fillText(b.name.toUpperCase(), 0, b.height / 2 + 14);

        ctx.restore();
      }

      // 4. Draw Units
      for (const unit of engine.units) {
        ctx.save();
        ctx.translate(unit.x, unit.y);

        const isFriendly = !unit.isEnemy;

        // Selection ring
        if (unit.isSelected) {
          ctx.strokeStyle = '#00FF9D';
          ctx.lineWidth = 2;
          ctx.beginPath();
          ctx.ellipse(0, 0, 24, 18, 0, 0, Math.PI * 2);
          ctx.stroke();

          // Heading line
          ctx.beginPath();
          ctx.moveTo(0, 0);
          ctx.lineTo(Math.cos(unit.heading) * 28, Math.sin(unit.heading) * 28);
          ctx.stroke();
        }

        // Vehicle Hull (Rotated by hull heading)
        ctx.save();
        ctx.rotate(unit.heading);

        // Hull Shadow
        ctx.fillStyle = 'rgba(0,0,0,0.4)';
        ctx.fillRect(-18 + 3, -12 + 3, 36, 24);

        // Treads
        ctx.fillStyle = '#1F2937';
        ctx.fillRect(-18, -13, 36, 5);
        ctx.fillRect(-18, 8, 36, 5);

        // Main Hull
        ctx.fillStyle = isFriendly
          ? unit.faction === 'usa' ? '#2563EB' : unit.faction === 'china' ? '#DC2626' : '#059669'
          : '#B91C1C';
        ctx.strokeStyle = isFriendly ? '#67E8F9' : '#FCA5A5';
        ctx.lineWidth = 1.5;
        ctx.fillRect(-14, -8, 28, 16);
        ctx.strokeRect(-14, -8, 28, 16);
        ctx.restore();

        // Vehicle Turret (Rotated by turretHeading)
        ctx.save();
        ctx.rotate(unit.turretHeading);

        // Cannon barrel(s)
        ctx.fillStyle = '#4B5563';
        ctx.strokeStyle = '#1F2937';
        ctx.lineWidth = 1;

        if (unit.name.includes('Overlord')) {
          // Twin barrels for Overlord Tank
          ctx.fillRect(0, -5, 26, 4);
          ctx.strokeRect(0, -5, 26, 4);
          ctx.fillRect(0, 1, 26, 4);
          ctx.strokeRect(0, 1, 26, 4);
        } else {
          // Single barrel
          ctx.fillRect(0, -3, 22, 6);
          ctx.strokeRect(0, -3, 22, 6);
        }

        // Turret Dome
        ctx.fillStyle = isFriendly ? '#1E40AF' : '#991B1B';
        ctx.beginPath();
        ctx.arc(0, 0, 9, 0, Math.PI * 2);
        ctx.fill();
        ctx.stroke();
        ctx.restore();

        // Health Bar & Rank
        const hpPercent = Math.max(0, unit.health / unit.maxHealth);
        ctx.fillStyle = 'rgba(0, 0, 0, 0.75)';
        ctx.fillRect(-16, -24, 32, 4);
        ctx.fillStyle = hpPercent > 0.5 ? '#10B981' : hpPercent > 0.25 ? '#F59E0B' : '#EF4444';
        ctx.fillRect(-16, -24, 32 * hpPercent, 4);

        ctx.restore();
      }

      // 5. Draw Projectiles
      for (const p of engine.projectiles) {
        ctx.save();
        if (p.type === 'laser') {
          ctx.strokeStyle = '#00E5FF';
          ctx.lineWidth = 3;
          ctx.shadowColor = '#00E5FF';
          ctx.shadowBlur = 8;
          ctx.beginPath();
          ctx.moveTo(p.startX, p.startY);
          ctx.lineTo(p.currentX, p.currentY);
          ctx.stroke();
        } else {
          // Cannon bullet / missile
          ctx.fillStyle = p.isEnemy ? '#FF3366' : '#FBBF24';
          ctx.shadowColor = '#F59E0B';
          ctx.shadowBlur = 6;
          ctx.beginPath();
          ctx.arc(p.currentX, p.currentY, 4, 0, Math.PI * 2);
          ctx.fill();
        }
        ctx.restore();
      }

      // 6. Draw Visual FX (Explosions, Beams, Sparks)
      for (const fx of engine.visualEffects) {
        ctx.save();
        ctx.translate(fx.x, fx.y);
        const progress = fx.elapsed / fx.duration;

        if (fx.type === 'explosion' || fx.type === 'nuke') {
          const currentRadius = fx.radius * Math.sin((progress * Math.PI) / 2);
          const alpha = 1 - progress;

          const grad = ctx.createRadialGradient(0, 0, 2, 0, 0, currentRadius);
          grad.addColorStop(0, `rgba(255, 255, 255, ${alpha})`);
          grad.addColorStop(0.3, `rgba(251, 191, 36, ${alpha})`);
          grad.addColorStop(0.7, `rgba(239, 68, 68, ${alpha * 0.8})`);
          grad.addColorStop(1, `rgba(0, 0, 0, 0)`);

          ctx.fillStyle = grad;
          ctx.beginPath();
          ctx.arc(0, 0, currentRadius, 0, Math.PI * 2);
          ctx.fill();
        } else if (fx.type === 'muzzle') {
          ctx.fillStyle = 'rgba(254, 240, 138, 0.8)';
          ctx.beginPath();
          ctx.arc(0, 0, fx.radius, 0, Math.PI * 2);
          ctx.fill();
        } else if (fx.type === 'sparks') {
          ctx.strokeStyle = fx.color || '#00FF9D';
          ctx.lineWidth = 2;
          ctx.beginPath();
          ctx.arc(0, 0, fx.radius * (1 + progress), 0, Math.PI * 2);
          ctx.stroke();
        } else if (fx.type === 'ionBeam') {
          // Orbital particle beam
          ctx.strokeStyle = 'rgba(0, 229, 255, 0.9)';
          ctx.lineWidth = 14;
          ctx.shadowColor = '#00E5FF';
          ctx.shadowBlur = 20;
          ctx.beginPath();
          ctx.moveTo(0, -600);
          ctx.lineTo(0, 0);
          ctx.stroke();

          // Blast ring
          ctx.strokeStyle = '#00FF9D';
          ctx.lineWidth = 4;
          ctx.beginPath();
          ctx.arc(0, 0, fx.radius * progress, 0, Math.PI * 2);
          ctx.stroke();
        }

        ctx.restore();
      }

      // 7. Building Placement Blueprint Ghost
      if (engine.pendingPlacementBuilding) {
        const bldg = engine.pendingPlacementBuilding;
        const wx = mouseWorldPos.x;
        const wy = mouseWorldPos.y;

        ctx.save();
        ctx.translate(wx, wy);

        // Check placement validity
        const isValid = engine.credits >= bldg.cost;
        ctx.fillStyle = isValid ? 'rgba(16, 185, 129, 0.35)' : 'rgba(239, 68, 68, 0.35)';
        ctx.strokeStyle = isValid ? '#10B981' : '#EF4444';
        ctx.lineWidth = 2;
        ctx.setLineDash([5, 5]);

        ctx.fillRect(-bldg.width / 2, -bldg.height / 2, bldg.width, bldg.height);
        ctx.strokeRect(-bldg.width / 2, -bldg.height / 2, bldg.width, bldg.height);

        ctx.fillStyle = '#FFFFFF';
        ctx.font = '11px Share Tech Mono, monospace';
        ctx.textAlign = 'center';
        ctx.fillText(bldg.displayName.toUpperCase(), 0, 0);
        ctx.fillText(`$${bldg.cost}`, 0, 16);

        ctx.restore();
      }

      // 8. General Power Targeting Reticle Ghost
      if (engine.pendingGeneralPower) {
        const power = engine.pendingGeneralPower;
        const wx = mouseWorldPos.x;
        const wy = mouseWorldPos.y;

        ctx.save();
        ctx.translate(wx, wy);
        ctx.strokeStyle = '#FF3366';
        ctx.lineWidth = 2;
        ctx.beginPath();
        ctx.arc(0, 0, 80, 0, Math.PI * 2);
        ctx.stroke();

        ctx.beginPath();
        ctx.moveTo(-100, 0);
        ctx.lineTo(100, 0);
        ctx.moveTo(0, -100);
        ctx.lineTo(0, 100);
        ctx.stroke();

        ctx.fillStyle = '#FF3366';
        ctx.font = '12px Share Tech Mono, monospace';
        ctx.textAlign = 'center';
        ctx.fillText(`TARGET: ${power.name.toUpperCase()}`, 0, -90);
        ctx.restore();
      }

      // 9. Box Selection Marquee
      if (isMouseDown && dragStart && dragCurrent) {
        const x1 = Math.min(dragStart.x, dragCurrent.x);
        const y1 = Math.min(dragStart.y, dragCurrent.y);
        const w = Math.abs(dragCurrent.x - dragStart.x);
        const h = Math.abs(dragCurrent.y - dragStart.y);

        ctx.fillStyle = 'rgba(0, 229, 255, 0.15)';
        ctx.strokeStyle = '#00E5FF';
        ctx.lineWidth = 1.5;
        ctx.fillRect(x1, y1, w, h);
        ctx.strokeRect(x1, y1, w, h);
      }

      ctx.restore();

      animId = requestAnimationFrame(render);
    };

    animId = requestAnimationFrame(render);
    return () => cancelAnimationFrame(animId);
  }, [camera, dragCurrent, dragStart, engine, isMouseDown, mouseWorldPos]);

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

  // Mouse Down Event
  const handleMouseDown = (e: React.MouseEvent<HTMLCanvasElement>) => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const rect = canvas.getBoundingClientRect();
    const screenX = e.clientX - rect.left;
    const screenY = e.clientY - rect.top;
    const world = screenToWorld(screenX, screenY);

    if (e.button === 2) {
      // Right Click: Move/Attack order or cancel placement
      e.preventDefault();
      if (engine.pendingPlacementBuilding) {
        engine.cancelPlacement();
        onRefresh();
        return;
      }
      if (engine.pendingGeneralPower) {
        engine.pendingGeneralPower = null;
        onRefresh();
        return;
      }

      // Check if clicking on enemy entity for attack
      const enemyUnit = engine.units.find(
        u => u.isEnemy && Math.hypot(u.x - world.x, u.y - world.y) < 26
      );
      if (enemyUnit) {
        engine.issueAttackOrder(enemyUnit);
        onRefresh();
        return;
      }

      const enemyBuilding = engine.buildings.find(
        b => b.isEnemy && Math.abs(b.x - world.x) < b.width / 2 && Math.abs(b.y - world.y) < b.height / 2
      );
      if (enemyBuilding) {
        engine.issueAttackOrder(enemyBuilding);
        onRefresh();
        return;
      }

      // Otherwise issue move order
      engine.issueMoveOrder(world.x, world.y);
      onRefresh();
      return;
    }

    if (e.button === 0) {
      // Left Click
      if (engine.pendingPlacementBuilding) {
        engine.confirmPlacement(world.x, world.y);
        onRefresh();
        return;
      }
      if (engine.pendingGeneralPower) {
        engine.activateGeneralPower(engine.pendingGeneralPower, world.x, world.y);
        onRefresh();
        return;
      }

      // Start drag select or single click select
      setIsMouseDown(true);
      setDragStart(world);
      setDragCurrent(world);

      // Check if clicking directly on a unit
      const clickedUnit = engine.units.find(
        u => Math.hypot(u.x - world.x, u.y - world.y) < 22
      );
      if (clickedUnit) {
        engine.selectUnit(clickedUnit, e.shiftKey);
        onRefresh();
        return;
      }

      // Check if clicking directly on a building
      const clickedBuilding = engine.buildings.find(
        b => Math.abs(b.x - world.x) < b.width / 2 && Math.abs(b.y - world.y) < b.height / 2
      );
      if (clickedBuilding) {
        engine.selectBuilding(clickedBuilding);
        onRefresh();
        return;
      }

      // Clear selection if clicking empty ground without shift
      if (!e.shiftKey) {
        engine.clearSelection();
        onRefresh();
      }
    }
  };

  // Mouse Move Event
  const handleMouseMove = (e: React.MouseEvent<HTMLCanvasElement>) => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const rect = canvas.getBoundingClientRect();
    const screenX = e.clientX - rect.left;
    const screenY = e.clientY - rect.top;
    const world = screenToWorld(screenX, screenY);
    setMouseWorldPos(world);

    if (isMouseDown && dragStart) {
      setDragCurrent(world);
    }
  };

  // Mouse Up Event
  const handleMouseUp = () => {
    if (isMouseDown && dragStart && dragCurrent) {
      const minX = Math.min(dragStart.x, dragCurrent.x);
      const maxX = Math.max(dragStart.x, dragCurrent.x);
      const minY = Math.min(dragStart.y, dragCurrent.y);
      const maxY = Math.max(dragStart.y, dragCurrent.y);

      // Only perform box select if dragged beyond threshold
      if (Math.abs(maxX - minX) > 10 || Math.abs(maxY - minY) > 10) {
        engine.selectInBox(minX, minY, maxX, maxY);
        onRefresh();
      }
    }

    setIsMouseDown(false);
    setDragStart(null);
    setDragCurrent(null);
  };

  // Wheel Zoom
  const handleWheel = (e: React.WheelEvent<HTMLCanvasElement>) => {
    e.preventDefault();
    setCamera(prev => {
      const delta = e.deltaY < 0 ? 1.12 : 0.89;
      const newZoom = Math.min(2.5, Math.max(0.45, prev.zoom * delta));
      return { ...prev, zoom: newZoom };
    });
  };

  return (
    <div className="relative w-full h-full overflow-hidden bg-[#080C14]">
      <canvas
        ref={canvasRef}
        className="w-full h-full cursor-crosshair block"
        onMouseDown={handleMouseDown}
        onMouseMove={handleMouseMove}
        onMouseUp={handleMouseUp}
        onWheel={handleWheel}
        onContextMenu={e => e.preventDefault()}
      />

      {/* Battlefield Control Helper Overlay */}
      <div className="absolute top-4 left-4 bg-black/60 backdrop-blur-xs border border-cyan-500/30 rounded px-3 py-1.5 pointer-events-none text-xs text-cyan-300 font-mono flex items-center space-x-3">
        <span>[L-CLICK] Select / Build</span>
        <span>[R-CLICK] Move / Attack</span>
        <span>[WASD] Drive Unit / Pan</span>
        <span>[WHEEL] Zoom</span>
        <span className="text-amber-300 font-bold">[V] 3D Cockpit Mode</span>
      </div>
    </div>
  );
};
