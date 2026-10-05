import React, { useState } from 'react';
import { CncGameStateEngine, IncrementalUpgrade } from '../services/gameState';
import { 
  Zap, 
  TrendingUp, 
  Layers, 
  Cpu, 
  Bot, 
  Plane, 
  Shield, 
  DollarSign, 
  Diamond, 
  X, 
  Activity, 
  Award, 
  RotateCcw,
  Sparkles
} from 'lucide-react';
import { soundManager } from '../services/sound';
import { fluoridianNotifier, fluorescentNotifier, PhosphorTheme } from '../fluoderpod';

interface IdleManagementDeckProps {
  engine: CncGameStateEngine;
  isOpen: boolean;
  onClose: () => void;
  onRefresh: () => void;
}

export const IdleManagementDeck: React.FC<IdleManagementDeckProps> = ({
  engine,
  isOpen,
  onClose,
  onRefresh,
}) => {
  const [activeTab, setActiveTab] = useState<'upgrades' | 'automation' | 'prestige'>('upgrades');

  if (!isOpen) return null;

  const rates = engine.getIncomeRates();
  const theme = PhosphorTheme.getColorForPalette(fluorescentNotifier.getState().palette);

  const getUpgradeIcon = (iconName: string) => {
    switch (iconName) {
      case 'Diamond': return <Diamond className="w-4 h-4 text-cyan-400" />;
      case 'DollarSign': return <DollarSign className="w-4 h-4 text-emerald-400" />;
      case 'Layers': return <Layers className="w-4 h-4 text-blue-400" />;
      case 'Cpu': return <Cpu className="w-4 h-4 text-purple-400" />;
      case 'Bot': return <Bot className="w-4 h-4 text-amber-400" />;
      case 'Plane': return <Plane className="w-4 h-4 text-cyan-300" />;
      case 'Shield': return <Shield className="w-4 h-4 text-emerald-300" />;
      case 'Zap': return <Zap className="w-4 h-4 text-amber-400" />;
      default: return <Sparkles className="w-4 h-4 text-cyan-400" />;
    }
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/80 backdrop-blur-md p-4 font-mono select-none">
      <div 
        className="relative w-full max-w-3xl bg-[#060D18] border-2 rounded-2xl shadow-[0_0_50px_rgba(0,229,255,0.3)] overflow-hidden flex flex-col max-h-[85vh]"
        style={{ borderColor: theme.borderHex }}
      >
        {/* Header */}
        <div className="bg-gradient-to-r from-cyan-950 via-[#0C1A2E] to-cyan-950 px-5 py-3 border-b border-cyan-500/40 flex items-center justify-between">
          <div className="flex items-center space-x-3">
            <div className="p-2 bg-cyan-950 border border-cyan-400 rounded-lg">
              <TrendingUp className="w-5 h-5 text-cyan-400 animate-pulse" />
            </div>
            <div>
              <div className="text-sm font-black text-white tracking-widest flex items-center gap-2">
                <span>FLUODERPOD // CONTINUOUS IDLE MANAGEMENT</span>
                <span className="bg-emerald-950 text-emerald-300 border border-emerald-400 text-[10px] px-2 py-0.5 rounded-full font-bold">
                  AUTO-TICKING
                </span>
              </div>
              <div className="text-xs text-cyan-400/80">
                PLANETARY BASE AUTOMATION & INCREMENTAL UPGRADES
              </div>
            </div>
          </div>

          <button
            onClick={() => {
              soundManager.playSelect();
              onClose();
            }}
            className="p-1.5 text-gray-400 hover:text-white rounded-lg hover:bg-cyan-950 border border-transparent hover:border-cyan-500 transition-colors cursor-pointer"
          >
            <X className="w-5 h-5" />
          </button>
        </div>

        {/* Live Continuous Passive Rates Ribbon */}
        <div className="grid grid-cols-4 gap-2.5 p-3.5 bg-[#081220] border-b border-cyan-500/20 text-xs">
          <div className="bg-[#0D1C2E] p-2.5 rounded-xl border border-cyan-500/30">
            <div className="text-gray-400 text-[10px] flex items-center gap-1">
              <DollarSign className="w-3 h-3 text-emerald-400" />
              <span>CREDITS / SEC</span>
            </div>
            <div className="text-base font-black text-emerald-400 mt-0.5">
              +${Math.round(rates.creditsPerSec)}/s
            </div>
          </div>

          <div className="bg-[#0D1C2E] p-2.5 rounded-xl border border-cyan-500/30">
            <div className="text-gray-400 text-[10px] flex items-center gap-1">
              <Diamond className="w-3 h-3 text-cyan-400" />
              <span>AETHER / SEC</span>
            </div>
            <div className="text-base font-black text-cyan-300 mt-0.5">
              +{Math.round(rates.aetherPerSec)}/s
            </div>
          </div>

          <div className="bg-[#0D1C2E] p-2.5 rounded-xl border border-cyan-500/30">
            <div className="text-gray-400 text-[10px] flex items-center gap-1">
              <Layers className="w-3 h-3 text-blue-400" />
              <span>ALLOY / SEC</span>
            </div>
            <div className="text-base font-black text-blue-300 mt-0.5">
              +{Math.round(rates.nanitePerSec)}/s
            </div>
          </div>

          <div className="bg-[#0D1C2E] p-2.5 rounded-xl border border-cyan-500/30">
            <div className="text-gray-400 text-[10px] flex items-center gap-1">
              <Cpu className="w-3 h-3 text-purple-400" />
              <span>XP / SEC</span>
            </div>
            <div className="text-base font-black text-purple-300 mt-0.5">
              +{Math.round(rates.xpPerSec)}/s
            </div>
          </div>
        </div>

        {/* Tab Buttons */}
        <div className="flex border-b border-cyan-500/20 px-4 bg-[#0A1626]">
          <button
            onClick={() => setActiveTab('upgrades')}
            className={`px-4 py-2 text-xs font-bold transition-colors cursor-pointer border-b-2 flex items-center gap-1.5 ${
              activeTab === 'upgrades'
                ? 'border-cyan-400 text-cyan-300'
                : 'border-transparent text-gray-400 hover:text-white'
            }`}
          >
            <Sparkles className="w-3.5 h-3.5" />
            <span>INCREMENTAL UPGRADES ({engine.incrementalUpgrades.length})</span>
          </button>

          <button
            onClick={() => setActiveTab('automation')}
            className={`px-4 py-2 text-xs font-bold transition-colors cursor-pointer border-b-2 flex items-center gap-1.5 ${
              activeTab === 'automation'
                ? 'border-cyan-400 text-cyan-300'
                : 'border-transparent text-gray-400 hover:text-white'
            }`}
          >
            <Bot className="w-3.5 h-3.5" />
            <span>CONTINUOUS AUTOMATION</span>
          </button>

          <button
            onClick={() => setActiveTab('prestige')}
            className={`px-4 py-2 text-xs font-bold transition-colors cursor-pointer border-b-2 flex items-center gap-1.5 ${
              activeTab === 'prestige'
                ? 'border-cyan-400 text-cyan-300'
                : 'border-transparent text-gray-400 hover:text-white'
            }`}
          >
            <Award className="w-3.5 h-3.5" />
            <span>CORE OVERCLOCK (PRESTIGE)</span>
          </button>
        </div>

        {/* Content Body */}
        <div className="flex-1 overflow-y-auto p-4 space-y-2.5 text-xs scrollbar-thin scrollbar-thumb-cyan-500/30">
          {activeTab === 'upgrades' && (
            <div className="grid grid-cols-1 md:grid-cols-2 gap-2.5">
              {engine.incrementalUpgrades.map(up => {
                const cost = engine.getUpgradeCost(up);
                const canAfford = engine.credits >= cost.credits && engine.aetherCores >= cost.cores;
                const isMax = up.level >= up.maxLevel;

                return (
                  <div
                    key={up.id}
                    className="p-3 bg-[#0B1524] border border-cyan-500/30 rounded-xl flex flex-col justify-between hover:border-cyan-400 transition-colors"
                  >
                    <div>
                      <div className="flex items-center justify-between mb-1">
                        <div className="flex items-center space-x-2">
                          <div className="p-1.5 bg-black/40 border border-cyan-500/40 rounded-lg">
                            {getUpgradeIcon(up.iconName)}
                          </div>
                          <span className="font-bold text-white text-xs">{up.name}</span>
                        </div>
                        <span className="text-[10px] bg-cyan-950 border border-cyan-500 text-cyan-300 px-1.5 py-0.5 rounded font-bold">
                          LVL {up.level}
                        </span>
                      </div>
                      <p className="text-[11px] text-gray-400 mt-1">{up.description}</p>
                      <div className="text-[10px] text-emerald-400 font-bold mt-1.5">
                        {up.benefitDescription}
                      </div>
                    </div>

                    <div className="mt-3 pt-2 border-t border-cyan-500/20 flex items-center justify-between">
                      <div className="text-[10px] space-x-2 text-gray-300">
                        <span>Cost:</span>
                        <span className={engine.credits >= cost.credits ? 'text-emerald-400 font-bold' : 'text-red-400'}>
                          ${cost.credits.toLocaleString()}
                        </span>
                        <span>•</span>
                        <span className={engine.aetherCores >= cost.cores ? 'text-cyan-400 font-bold' : 'text-red-400'}>
                          {cost.cores} Cores
                        </span>
                      </div>

                      <button
                        disabled={!canAfford || isMax}
                        onClick={() => {
                          engine.buyUpgrade(up.id);
                          onRefresh();
                        }}
                        className={`px-3 py-1 rounded-lg text-xs font-bold transition-all cursor-pointer ${
                          isMax
                            ? 'bg-gray-800 text-gray-500 cursor-not-allowed'
                            : canAfford
                            ? 'bg-cyan-500 hover:bg-cyan-400 text-black shadow-md shadow-cyan-950'
                            : 'bg-gray-800 text-gray-500 border border-gray-700 cursor-not-allowed'
                        }`}
                      >
                        {isMax ? 'MAX' : 'UPGRADE'}
                      </button>
                    </div>
                  </div>
                );
              })}
            </div>
          )}

          {activeTab === 'automation' && (
            <div className="space-y-3">
              <div className="p-3 bg-[#0B1524] border border-cyan-500/30 rounded-xl space-y-3">
                <h4 className="font-bold text-cyan-300 text-xs">CONTINUOUS AUTONOMOUS SYSTEMS</h4>
                <p className="text-gray-300 text-xs">
                  Fluoderpod state containers drive continuous automation, allowing your base to harvest, build, recruit, and conduct airstrikes autonomously without micro-management.
                </p>

                <div className="space-y-2 pt-1">
                  {[
                    { key: 'autoHarvest', label: 'Autonomous Harvester Drones', desc: 'Automatically extract from crystal fissures and transfer yields to depots.' },
                    { key: 'autoBuildBase', label: 'Autonomous Base Expansion', desc: 'Automatically constructs power reactors and war factories when funds permit.' },
                    { key: 'autoProduceUnits', label: 'Continuous Unit Assembly', desc: 'War factories automatically recruit patrol armor to reinforce your front.' },
                    { key: 'autoRepair', label: 'Regenerative Nanite Repair', desc: 'Passively restores hit points to all friendly buildings and armor.' },
                    { key: 'autoAirstrike', label: 'Vanguard-1 Autonomous Patrol Striking', desc: 'Supersonic aircraft automatically executes kinetic bomb runs on hostile waves.' },
                  ].map(item => {
                    const active = (engine.automationSettings as any)[item.key];
                    return (
                      <div
                        key={item.key}
                        className="p-2.5 bg-[#070D18] border border-cyan-500/20 rounded-lg flex items-center justify-between"
                      >
                        <div>
                          <div className="font-bold text-white text-xs">{item.label}</div>
                          <div className="text-[10px] text-gray-400">{item.desc}</div>
                        </div>

                        <button
                          onClick={() => {
                            (engine.automationSettings as any)[item.key] = !active;
                            soundManager.playSelect();
                            onRefresh();
                          }}
                          className={`px-3 py-1 rounded text-xs font-bold cursor-pointer transition-colors ${
                            active
                              ? 'bg-emerald-500 text-black shadow-emerald-950 shadow-sm'
                              : 'bg-gray-800 text-gray-400 hover:text-white'
                          }`}
                        >
                          {active ? 'ENABLED' : 'DISABLED'}
                        </button>
                      </div>
                    );
                  })}
                </div>
              </div>
            </div>
          )}

          {activeTab === 'prestige' && (
            <div className="p-4 bg-[#0B1524] border border-amber-500/40 rounded-xl space-y-4">
              <div className="flex items-center space-x-3">
                <div className="p-2.5 bg-amber-950 border border-amber-400 rounded-xl">
                  <Award className="w-6 h-6 text-amber-400 animate-pulse" />
                </div>
                <div>
                  <h4 className="font-black text-amber-300 text-sm">FLUORIDIAN CORE ASCENSION</h4>
                  <div className="text-gray-400 text-xs">
                    Current Prestige Level: <span className="text-white font-bold">{engine.prestigeLevel}</span> | Multiplier: <span className="text-emerald-400 font-bold">x{engine.prestigeMultiplier.toFixed(2)}</span>
                  </div>
                </div>
              </div>

              <p className="text-gray-300 text-xs leading-relaxed">
                Ascending overclocks the planetary core. You will receive an immediate grant of <strong className="text-emerald-400">+$25,000 Credits</strong>, <strong className="text-cyan-400">+1,500 Aether Cores</strong>, and a permanent <strong className="text-amber-300">+75% multiplier</strong> to all future passive income rates!
              </p>

              <div className="pt-2">
                <button
                  onClick={() => {
                    engine.prestigeOverclock();
                    onRefresh();
                  }}
                  className="w-full py-2.5 rounded-xl bg-amber-500 hover:bg-amber-400 text-black font-black text-xs tracking-wider flex items-center justify-center gap-2 shadow-lg shadow-amber-950 cursor-pointer transition-transform active:scale-95"
                >
                  <RotateCcw className="w-4 h-4 fill-black" />
                  <span>OVERCLOCK CORE & ASCEND (TIER {engine.prestigeLevel + 1})</span>
                </button>
              </div>
            </div>
          )}
        </div>
      </div>
    </div>
  );
};
