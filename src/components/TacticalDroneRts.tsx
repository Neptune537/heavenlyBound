import React from 'react';
import { CncGameStateEngine } from '../services/gameState';
import { CncBattlefield } from './CncBattlefield';
import { Activity, Shield, Crosshair, Plus } from 'lucide-react';
import { soundManager } from '../services/sound';

interface TacticalDroneRtsProps {
  engine: CncGameStateEngine;
  onRefresh: () => void;
}

export const TacticalDroneRts: React.FC<TacticalDroneRtsProps> = ({ engine, onRefresh }) => {
  const handleDeployQuickTurret = () => {
    const pFaction = engine.playerFaction;
    const turDefId = pFaction === 'usa' ? 'usa_patriot_battery' : pFaction === 'china' ? 'china_gattling_cannon' : 'gla_tunnel_network';
    
    // Deploy near player command center
    const cc = engine.buildings.find(b => !b.isEnemy && b.defId.includes('command_center'));
    const rx = (cc?.x || 250) + 120 + Math.random() * 80;
    const ry = (cc?.y || 200) + Math.random() * 100 - 50;

    const bldg = engine.addBuilding(turDefId, rx, ry, false);
    if (bldg) {
      soundManager.playBuildStart();
      engine.log(`[ORBITAL DEPLOY] Automated defense battery dropped via drop pod at (${Math.round(rx)}, ${Math.round(ry)}).`);
      onRefresh();
    }
  };

  const friendlyCount = engine.units.filter(u => !u.isEnemy).length;
  const enemyCount = engine.units.filter(u => u.isEnemy).length;

  return (
    <div className="relative w-full h-full bg-[#080C14] overflow-hidden select-none font-mono">
      {/* Underlying Interactive Battlefield */}
      <CncBattlefield engine={engine} onRefresh={onRefresh} />

      {/* Orbital Telemetry Scanlines & Vignette */}
      <div className="absolute inset-0 scanlines pointer-events-none" />
      <div className="absolute inset-0 border-2 border-cyan-500/20 pointer-events-none" />

      {/* Orbital Drone Telemetry HUD Card (Top-Right) */}
      <div className="absolute top-4 right-4 bg-black/80 backdrop-blur-md border border-emerald-400/60 rounded-xl p-4 w-80 text-xs shadow-2xl">
        <div className="flex items-center justify-between pb-2 mb-2 border-b border-emerald-900/60">
          <span className="font-bold text-emerald-400 flex items-center gap-1.5">
            <Activity className="w-4 h-4 text-emerald-400 animate-pulse" />
            DRONE TETHER: ORBITAL 450M
          </span>
          <span className="text-[10px] bg-emerald-950 text-emerald-300 px-1.5 py-0.5 rounded font-bold">
            SYNCED
          </span>
        </div>

        <div className="space-y-1.5 text-gray-300">
          <div className="text-cyan-300 font-bold">GRID SECTOR: 07-SANCTUM</div>
          <div className="text-[11px] text-gray-400">ATMOSPHERIC ION DISTURBANCE: MODERATE</div>
          
          <div className="flex justify-between pt-1 border-t border-gray-800 text-[11px]">
            <span>FRIENDLY FORCES:</span>
            <span className="font-bold text-cyan-300">{friendlyCount} ACTIVE UNITS</span>
          </div>

          <div className="flex justify-between text-[11px]">
            <span>HOSTILE SIGNATURES:</span>
            <span className="font-bold text-red-400">{enemyCount} DETECTED</span>
          </div>
        </div>

        <button
          onClick={handleDeployQuickTurret}
          className="mt-3.5 w-full py-2 bg-gradient-to-r from-emerald-600 to-teal-700 hover:from-emerald-500 hover:to-teal-600 text-black font-black rounded-lg text-xs flex items-center justify-center gap-1.5 shadow-md shadow-emerald-950 transition-all cursor-pointer"
        >
          <Plus className="w-4 h-4" />
          DEPLOY DEFENSE BATTERY
        </button>
      </div>
    </div>
  );
};
