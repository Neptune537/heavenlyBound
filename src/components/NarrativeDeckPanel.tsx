import React from 'react';
import { BookOpen, X, CheckCircle2, ShieldAlert } from 'lucide-react';

interface NarrativeDeckPanelProps {
  onClose: () => void;
  logs: string[];
}

export const NarrativeDeckPanel: React.FC<NarrativeDeckPanelProps> = ({ onClose, logs }) => {
  return (
    <div className="w-80 bg-black/90 backdrop-blur-md border border-cyan-500/50 rounded-xl p-4 text-xs font-mono shadow-2xl text-gray-200 pointer-events-auto">
      <div className="flex items-center justify-between pb-2 mb-3 border-b border-cyan-800/60">
        <span className="font-bold text-cyan-300 flex items-center gap-1.5">
          <BookOpen className="w-4 h-4 text-cyan-400" />
          INTEL DIRECTIVES & CODEX
        </span>
        <button
          onClick={onClose}
          className="text-gray-400 hover:text-white p-0.5 rounded cursor-pointer"
        >
          <X className="w-4 h-4" />
        </button>
      </div>

      <div className="space-y-3">
        {/* Active Directives */}
        <div>
          <div className="text-[10px] text-cyan-400 font-bold uppercase tracking-wider mb-1.5">
            PRIMARY MISSION DIRECTIVE
          </div>
          <div className="bg-[#0C1522] border border-cyan-500/20 rounded p-2.5 text-[11px] leading-relaxed">
            Eliminate hostile armored vanguard siege scouts and secure the central Aether crystal fissures in sector 07. Prevent enemy construction of orbital superweapons.
          </div>
        </div>

        {/* Secondary Objectives */}
        <div className="space-y-1.5 text-[11px]">
          <div className="flex items-center gap-2 text-emerald-400">
            <CheckCircle2 className="w-3.5 h-3.5" />
            <span>Establish War Factory & Power Grid</span>
          </div>
          <div className="flex items-center gap-2 text-cyan-300">
            <ShieldAlert className="w-3.5 h-3.5 text-amber-400" />
            <span>Pilot Combat Tank in 3D Cockpit (Press 'V')</span>
          </div>
          <div className="flex items-center gap-2 text-cyan-300">
            <ShieldAlert className="w-3.5 h-3.5 text-amber-400" />
            <span>Deploy Particle Cannon / Nuke Silo</span>
          </div>
        </div>

        {/* Tactical Archives */}
        <div className="pt-2 border-t border-gray-800">
          <div className="text-[10px] text-gray-400 font-bold uppercase tracking-wider mb-1">
            ATMOSPHERIC REPORT
          </div>
          <div className="text-[10px] text-gray-400 leading-normal">
            Ion precipitation elevates ambient plasma conductivity, increasing crystal harvest yield by 15% while reducing optical sensor range.
          </div>
        </div>
      </div>
    </div>
  );
};
