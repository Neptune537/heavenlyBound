import React from 'react';
import { CncGameStateEngine } from '../services/gameState';
import { Factory, Cpu, Hammer, Shield, Zap } from 'lucide-react';
import { soundManager } from '../services/sound';

interface FoundryDeckProps {
  engine: CncGameStateEngine;
  onRefresh: () => void;
}

export const FoundryDeck: React.FC<FoundryDeckProps> = ({ engine, onRefresh }) => {
  const handleForgeAutomaton = () => {
    if (engine.aetherCores >= 150) {
      engine.aetherCores -= 150;
      // Spawn heavy titan automaton
      const cc = engine.buildings.find(b => !b.isEnemy && b.defId.includes('command_center'));
      const spawnX = (cc?.x || 250) + 100;
      const spawnY = (cc?.y || 200) + 60;
      engine.spawnUnit('armada_crusader_mech', spawnX, spawnY, false);
      soundManager.playBuildStart();
      engine.log('[NANITE FORGE] Heavy Siege Automaton assembled and deployed to battlefield!');
      onRefresh();
    } else {
      engine.log('[ALERT] Insufficient Aether Cores! 150 Cores required.');
      onRefresh();
    }
  };

  return (
    <div className="relative w-full h-full bg-black overflow-hidden font-mono select-none">
      {/* Background Graphic */}
      <div
        className="absolute inset-0 bg-cover bg-center opacity-60"
        style={{ backgroundImage: `url('/images/automated_foundry_magitech_crafting.png')` }}
      />
      <div className="absolute inset-0 bg-gradient-to-t from-black via-black/40 to-black/80" />

      {/* Center Console */}
      <div className="relative z-10 w-full h-full flex items-center justify-center p-6">
        <div className="w-full max-w-xl bg-black/85 border border-amber-500/50 rounded-2xl p-6 shadow-2xl backdrop-blur-md">
          <div className="flex items-center justify-between pb-3 mb-4 border-b border-amber-500/30">
            <div className="flex items-center gap-2 text-amber-400 font-black text-lg">
              <Factory className="w-5 h-5 text-amber-400" />
              AUTOMATED CORE FOUNDRY
            </div>
            <span className="text-xs bg-amber-950 text-amber-300 px-2 py-0.5 rounded font-bold border border-amber-700">
              NANITE ASSEMBLY READY
            </span>
          </div>

          <p className="text-xs text-gray-300 leading-relaxed mb-6">
            The automated celestial foundry combines compressed Aether crystalline energy with advanced magitech alloy to synthesize high-durability combat mechs and automated siege automatons.
          </p>

          <div className="bg-[#14120C] border border-amber-500/20 rounded-xl p-4 mb-6 space-y-3">
            <div className="flex justify-between text-xs">
              <span className="text-gray-400">STORED AETHER CORES:</span>
              <span className="font-bold text-cyan-300">{Math.round(engine.aetherCores)} CORES</span>
            </div>
            <div className="flex justify-between text-xs">
              <span className="text-gray-400">NANITE ALLOY RESERVES:</span>
              <span className="font-bold text-emerald-300">{Math.round(engine.naniteAlloy)} ALLOY</span>
            </div>
            <div className="flex justify-between text-xs">
              <span className="text-gray-400">ASSEMBLY CYCLE EFFICIENCY:</span>
              <span className="font-bold text-amber-400">99.4% NOMINAL</span>
            </div>
          </div>

          <button
            onClick={handleForgeAutomaton}
            className="w-full py-3 bg-gradient-to-r from-amber-600 to-yellow-600 hover:from-amber-500 hover:to-yellow-500 text-black font-black text-sm tracking-wider rounded-xl shadow-lg shadow-amber-950 flex items-center justify-center gap-2 transition-all active:scale-98 cursor-pointer"
          >
            <Hammer className="w-4 h-4 fill-black" />
            FORGE HEAVY SIEGE AUTOMATON (150 CORES)
          </button>
        </div>
      </div>
    </div>
  );
};
