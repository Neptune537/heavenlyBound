import React, { useState } from 'react';
import { CncFaction } from '../types/game';
import { Shield, Star, Skull, Cpu, Play, Settings, BookOpen, Volume2, VolumeX, Sparkles } from 'lucide-react';
import { soundManager } from '../services/sound';

interface CncMainMenuProps {
  hasActiveGame: boolean;
  onResumeGame: () => void;
  onStartNewGame: (faction: CncFaction, credits: number, map: string) => void;
}

export const CncMainMenu: React.FC<CncMainMenuProps> = ({
  hasActiveGame,
  onResumeGame,
  onStartNewGame,
}) => {
  const [selectedFaction, setSelectedFaction] = useState<CncFaction>('usa');
  const [startingCredits, setStartingCredits] = useState<number>(10000);
  const [aiDifficulty, setAiDifficulty] = useState<'normal' | 'hard' | 'brutal'>('hard');
  const [selectedMap, setSelectedMap] = useState<string>('Purple Sanctum');
  const [showSkirmishModal, setShowSkirmishModal] = useState<boolean>(false);
  const [isMuted, setIsMuted] = useState<boolean>(soundManager.getMuted());

  const handleToggleMute = () => {
    const next = !isMuted;
    setIsMuted(next);
    soundManager.setMuted(next);
  };

  const handleLaunch = () => {
    soundManager.playOrder();
    onStartNewGame(selectedFaction, startingCredits, selectedMap);
  };

  return (
    <div className="relative w-full h-full bg-[#070A0F] text-gray-100 flex items-center justify-center font-mono overflow-hidden select-none">
      {/* Background Graphic */}
      <div 
        className="absolute inset-0 bg-cover bg-center opacity-30 mix-blend-luminosity scale-105 transition-transform duration-1000"
        style={{ backgroundImage: `url('/images/classic_command_conquer_rts_isometric_bird_s_eye_high_angle_perspective_of_a.png')` }}
      />

      {/* Atmospheric Vignette & Grid */}
      <div className="absolute inset-0 bg-gradient-to-t from-[#070A0F] via-[#070A0F]/60 to-[#070A0F] pointer-events-none" />
      <div className="absolute inset-0 bg-[radial-gradient(#00E5FF_1px,transparent_1px)] [background-size:32px_32px] opacity-15 pointer-events-none" />

      {/* Main Container */}
      <div className="relative z-10 w-full max-w-4xl p-8 flex flex-col items-center">
        {/* Title Badge */}
        <div className="text-center mb-10">
          <div className="inline-flex items-center gap-2 px-3 py-1 bg-cyan-950/80 border border-cyan-500/50 rounded-full text-cyan-300 text-xs font-bold tracking-widest uppercase mb-3 shadow-lg shadow-cyan-950/50">
            <Sparkles className="w-3.5 h-3.5 text-cyan-400" />
            Fluoridian SAGE Engine 2026
          </div>
          <h1 className="text-5xl font-black tracking-widest text-transparent bg-clip-text bg-gradient-to-r from-cyan-400 via-white to-cyan-200 drop-shadow-md">
            COMMAND & CONQUER
          </h1>
          <div className="text-lg tracking-widest text-cyan-400 font-bold mt-1">
            GENERALS: FLUORIDIAN CORE
          </div>
        </div>

        {/* Menu Buttons */}
        {!showSkirmishModal ? (
          <div className="w-80 space-y-3.5">
            {hasActiveGame && (
              <button
                onClick={() => {
                  soundManager.playSelect();
                  onResumeGame();
                }}
                className="w-full py-3.5 bg-gradient-to-r from-emerald-600 to-teal-600 hover:from-emerald-500 hover:to-teal-500 text-black font-black text-sm tracking-wider rounded-lg shadow-lg shadow-emerald-950/80 flex items-center justify-center gap-2 transition-transform active:scale-98 cursor-pointer"
              >
                <Play className="w-4 h-4 fill-black" />
                RESUME ACTIVE SKIRMISH
              </button>
            )}

            <button
              onClick={() => {
                soundManager.playSelect();
                setShowSkirmishModal(true);
              }}
              className="w-full py-3.5 bg-[#121A28] hover:bg-[#1C293E] border border-cyan-500/50 text-cyan-300 font-bold text-sm tracking-wider rounded-lg shadow-lg flex items-center justify-center gap-2 transition-all active:scale-98 cursor-pointer"
            >
              <Shield className="w-4 h-4 text-cyan-400" />
              NEW SKIRMISH BATTLE
            </button>

            <button
              onClick={handleToggleMute}
              className="w-full py-2.5 bg-[#0C121D] hover:bg-[#141E2F] border border-gray-700 text-gray-300 font-bold text-xs tracking-wider rounded-lg flex items-center justify-center gap-2 transition-colors cursor-pointer"
            >
              {isMuted ? <VolumeX className="w-4 h-4 text-red-400" /> : <Volume2 className="w-4 h-4 text-emerald-400" />}
              {isMuted ? 'AUDIO FX: MUTED' : 'AUDIO FX: ACTIVE'}
            </button>
          </div>
        ) : (
          /* Skirmish Battle Setup Modal */
          <div className="w-full max-w-2xl bg-[#0B1017]/95 border border-cyan-500/40 rounded-xl p-6 shadow-2xl backdrop-blur-md">
            <h2 className="text-xl font-black text-cyan-300 tracking-wider mb-5 pb-2 border-b border-cyan-900/60 flex items-center justify-between">
              <span>SKIRMISH DEPLOYMENT CONFIG</span>
              <span className="text-xs text-cyan-500 font-normal">CLASSIFIED DIRECTIVE</span>
            </h2>

            {/* Faction Selection */}
            <div className="mb-5">
              <label className="block text-xs text-gray-400 font-bold mb-2">
                SELECT COMMAND FACTION:
              </label>
              <div className="grid grid-cols-4 gap-3">
                {[
                  { id: 'usa', name: 'USA', desc: 'Laser Tech & A-10s', icon: Shield, color: 'border-blue-500 text-blue-400' },
                  { id: 'china', name: 'CHINA', desc: 'Overlord & Nukes', icon: Star, color: 'border-red-500 text-red-400' },
                  { id: 'gla', name: 'GLA', desc: 'Guerrilla & SCUD', icon: Skull, color: 'border-amber-500 text-amber-400' },
                  { id: 'armada', name: 'ARMADA', desc: 'BAR Mech Nanites', icon: Cpu, color: 'border-purple-500 text-purple-400' },
                ].map(f => {
                  const Icon = f.icon;
                  const isSelected = selectedFaction === f.id;
                  return (
                    <button
                      key={f.id}
                      onClick={() => {
                        soundManager.playSelect();
                        setSelectedFaction(f.id as CncFaction);
                      }}
                      className={`p-3 rounded-lg border text-left transition-all cursor-pointer ${
                        isSelected
                          ? `bg-[#132238] border-cyan-400 shadow-md shadow-cyan-950`
                          : 'bg-[#0E1520] border-gray-800 hover:border-gray-600'
                      }`}
                    >
                      <Icon className={`w-5 h-5 mb-1.5 ${f.color}`} />
                      <div className="font-bold text-sm text-gray-200">{f.name}</div>
                      <div className="text-[10px] text-gray-400">{f.desc}</div>
                    </button>
                  );
                })}
              </div>
            </div>

            {/* Starting Credits & AI Difficulty */}
            <div className="grid grid-cols-2 gap-4 mb-5">
              <div>
                <label className="block text-xs text-gray-400 font-bold mb-2">
                  STARTING CREDITS:
                </label>
                <div className="grid grid-cols-3 gap-2">
                  {[5000, 10000, 25000].map(amt => (
                    <button
                      key={amt}
                      onClick={() => setStartingCredits(amt)}
                      className={`py-1.5 rounded text-xs font-bold border transition-colors cursor-pointer ${
                        startingCredits === amt
                          ? 'bg-cyan-500 text-black border-cyan-400'
                          : 'bg-[#0E1520] text-gray-300 border-gray-800 hover:border-gray-600'
                      }`}
                    >
                      ${amt.toLocaleString()}
                    </button>
                  ))}
                </div>
              </div>

              <div>
                <label className="block text-xs text-gray-400 font-bold mb-2">
                  TACTICAL MAP:
                </label>
                <select
                  value={selectedMap}
                  onChange={e => setSelectedMap(e.target.value)}
                  className="w-full bg-[#0E1520] border border-gray-700 rounded p-2 text-xs text-cyan-300 font-bold focus:outline-hidden focus:border-cyan-400"
                >
                  <option value="Purple Sanctum">Purple Sanctum (Crystalline Outpost)</option>
                  <option value="Sandstorm Oasis">Sandstorm Oasis (Desert Chokepoint)</option>
                  <option value="Iron River Basin">Iron River Basin (Heavy Armor Theatre)</option>
                </select>
              </div>
            </div>

            {/* Modal Action Buttons */}
            <div className="flex space-x-3 pt-3 border-t border-[#1E293B]">
              <button
                onClick={() => setShowSkirmishModal(false)}
                className="flex-1 py-2.5 bg-[#121822] hover:bg-[#1A2433] text-gray-300 text-xs font-bold rounded-lg border border-gray-700 transition-colors cursor-pointer"
              >
                CANCEL
              </button>
              <button
                onClick={handleLaunch}
                className="flex-1 py-2.5 bg-gradient-to-r from-cyan-500 to-blue-600 hover:from-cyan-400 hover:to-blue-500 text-black font-black text-xs tracking-wider rounded-lg shadow-lg shadow-cyan-950 flex items-center justify-center gap-2 transition-transform active:scale-98 cursor-pointer"
              >
                <Play className="w-4 h-4 fill-black" />
                COMMENCE BATTLE
              </button>
            </div>
          </div>
        )}
      </div>

      {/* Footer Info */}
      <div className="absolute bottom-4 left-6 right-6 flex items-center justify-between text-xs text-gray-500 font-mono">
        <div>AUTONOMOUS SAGE RTS // FLUORIDIAN VULKAN COMPILATION</div>
        <div>V3.2.0-STABLE</div>
      </div>
    </div>
  );
};
