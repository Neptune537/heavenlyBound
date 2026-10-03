import React from 'react';
import { Terminal } from 'lucide-react';

interface TacticalCombatLogProps {
  logs: string[];
}

export const TacticalCombatLog: React.FC<TacticalCombatLogProps> = ({ logs }) => {
  return (
    <div className="bg-black/75 backdrop-blur-xs border border-cyan-500/30 rounded-lg p-3 text-xs font-mono shadow-xl flex flex-col h-44 overflow-hidden pointer-events-auto">
      <div className="flex items-center gap-1.5 text-cyan-400 font-bold pb-1.5 mb-1.5 border-b border-cyan-900/60 text-[11px]">
        <Terminal className="w-3.5 h-3.5 text-cyan-400" />
        TACTICAL EVENT LOG
      </div>
      <div className="flex-1 overflow-y-auto space-y-1 pr-1 text-[10px] text-gray-300">
        {logs.slice(0, 15).map((log, index) => {
          const isAlert = log.includes('ALERT') || log.includes('CASUALTY') || log.includes('HOSTILE');
          const isSys = log.includes('SYS') || log.includes('CONSTRUCTION') || log.includes('BATTLEFIELD');
          const isAction = log.includes('ACTION') || log.includes('HARVEST');
          return (
            <div
              key={index}
              className={`leading-tight ${
                isAlert
                  ? 'text-red-300 font-semibold'
                  : isAction
                  ? 'text-emerald-300'
                  : isSys
                  ? 'text-cyan-300'
                  : 'text-gray-300'
              }`}
            >
              {log}
            </div>
          );
        })}
      </div>
    </div>
  );
};
