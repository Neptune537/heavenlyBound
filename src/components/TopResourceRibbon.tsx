import React from 'react';
import { CncGameStateEngine } from '../services/gameState';
import { PerspectiveMode } from '../types/game';
import { 
  Shield, 
  Diamond, 
  Cpu, 
  Zap, 
  CloudRain, 
  Sun, 
  Eye, 
  Map, 
  Factory, 
  Menu, 
  Activity, 
  Info, 
  Volume2, 
  VolumeX, 
  Contrast, 
  ZapOff 
} from 'lucide-react';
import { soundManager } from '../services/sound';

interface TopResourceRibbonProps {
  engine: CncGameStateEngine;
  currentMode: PerspectiveMode;
  onModeChange: (mode: PerspectiveMode) => void;
  weatherState: string;
  rainActive: boolean;
  onToggleRain: () => void;
  fps: number;
  showIntel: boolean;
  onToggleIntel: () => void;
  highContrast: boolean;
  onToggleHighContrast: () => void;
  onRefresh: () => void;
  onFocusPlayer?: () => void;
  onOpenCyanNetwork?: () => void;
  onOpenIdleDeck?: () => void;
}

export const TopResourceRibbon: React.FC<TopResourceRibbonProps> = ({
  engine,
  currentMode,
  onModeChange,
  weatherState,
  rainActive,
  onToggleRain,
  fps,
  showIntel,
  onToggleIntel,
  highContrast,
  onToggleHighContrast,
  onRefresh,
  onFocusPlayer,
  onOpenCyanNetwork,
  onOpenIdleDeck,
}) => {
  const [isMuted, setIsMuted] = React.useState(soundManager.getMuted());

  const toggleMute = () => {
    const next = !isMuted;
    setIsMuted(next);
    soundManager.setMuted(next);
  };

  const handleHarvestClick = () => {
    engine.aetherCores += 50;
    engine.naniteAlloy += 30;
    soundManager.playOrder();
    engine.log('[ACTION] Harvesters routed to seismic crystal fissure. +50 Cores');
    onRefresh();
  };

  return (
    <header className="w-full bg-[#0A101A]/95 border-b border-cyan-500/30 px-4 py-2 flex items-center justify-between text-xs select-none backdrop-blur-md z-20 font-mono shadow-md">
      {/* Left: Base Title & Perspective Modes */}
      <div className="flex items-center space-x-4">
        {/* Outpost Title */}
        <div className="flex items-center space-x-2">
          <div className="p-1.5 bg-cyan-950 border border-cyan-500/50 rounded">
            <Shield className="w-4 h-4 text-cyan-400" />
          </div>
          <div>
            <div className="font-black text-white text-xs tracking-wider">
              SANCTUM OUTPOST
            </div>
            <div className="text-[10px] text-cyan-400/80">
              COMMAND DECK 01
            </div>
          </div>
        </div>

        {/* Perspective Mode Switcher */}
        <div className="flex items-center bg-[#101826] p-0.5 rounded-lg border border-[#1E293B] space-x-1">
          <button
            onClick={() => onModeChange('cncMainMenu')}
            className={`px-2.5 py-1 rounded text-[11px] font-bold flex items-center gap-1 transition-colors cursor-pointer ${
              currentMode === 'cncMainMenu'
                ? 'bg-cyan-500 text-black'
                : 'text-gray-300 hover:text-white'
            }`}
          >
            <Menu className="w-3.5 h-3.5" />
            MENU
          </button>

          <button
            onClick={() => onModeChange('cncGeneralsClassic')}
            className={`px-2.5 py-1 rounded text-[11px] font-bold flex items-center gap-1 transition-colors cursor-pointer ${
              currentMode === 'cncGeneralsClassic'
                ? 'bg-cyan-500 text-black'
                : 'text-gray-300 hover:text-white'
            }`}
          >
            <Map className="w-3.5 h-3.5" />
            GLOBE FIELD
          </button>

          {onFocusPlayer && (
            <button
              onClick={onFocusPlayer}
              className="bg-emerald-950/80 hover:bg-emerald-900 border border-emerald-400 text-emerald-300 px-2.5 py-1 rounded text-[11px] font-bold flex items-center gap-1 transition-all cursor-pointer animate-pulse"
              title="Locate commander tank on the globe (SPACE)"
            >
              <Shield className="w-3 h-3 text-emerald-400" />
              FIND YOU (SPACE)
            </button>
          )}

          <button
            onClick={() => onModeChange('firstPersonVisor')}
            className={`px-3 py-1 rounded text-[11px] font-black tracking-wide flex items-center gap-1 transition-all cursor-pointer ${
              currentMode === 'firstPersonVisor'
                ? 'bg-emerald-400 text-black shadow-md shadow-emerald-950'
                : 'bg-emerald-950/60 text-emerald-300 hover:bg-emerald-900 border border-emerald-500/40'
            }`}
          >
            <Eye className="w-3.5 h-3.5" />
            3D COCKPIT (V)
          </button>
        </div>
      </div>

      {/* Center: Live Resource Badges */}
      <div className="flex items-center space-x-4">
        {/* Aether Cores */}
        <div className="flex items-center space-x-1.5 bg-[#121B29] px-2.5 py-1 rounded border border-cyan-500/30">
          <Diamond className="w-3.5 h-3.5 text-cyan-400" />
          <span className="text-[10px] text-gray-400">CORES:</span>
          <span className="font-bold text-cyan-300 text-xs">
            {Math.round(engine.aetherCores)}
          </span>
        </div>

        {/* Nanite Alloy */}
        <div className="flex items-center space-x-1.5 bg-[#121B29] px-2.5 py-1 rounded border border-emerald-500/30">
          <Cpu className="w-3.5 h-3.5 text-emerald-400" />
          <span className="text-[10px] text-gray-400">ALLOY:</span>
          <span className="font-bold text-emerald-300 text-xs">
            {Math.round(engine.naniteAlloy)}
          </span>
        </div>

        {/* Weather Pill */}
        <button
          onClick={onToggleRain}
          className="flex items-center space-x-1.5 bg-[#121B29] hover:bg-[#1A263A] px-2.5 py-1 rounded border border-cyan-500/20 text-gray-300 transition-colors cursor-pointer"
          title="Toggle Atmospheric Ion Storm Simulation"
        >
          {rainActive ? (
            <CloudRain className="w-3.5 h-3.5 text-cyan-400 animate-bounce" />
          ) : (
            <Sun className="w-3.5 h-3.5 text-amber-400" />
          )}
          <span className="text-[10px] text-cyan-300">{weatherState}</span>
        </button>

        {/* Manual Harvest Button */}
        <button
          onClick={handleHarvestClick}
          className="bg-cyan-600 hover:bg-cyan-500 text-black px-2.5 py-1 rounded font-bold text-[11px] flex items-center gap-1 transition-all active:scale-95 cursor-pointer shadow-sm shadow-cyan-950"
        >
          <Zap className="w-3 h-3 fill-black" />
          HARVEST
        </button>
      </div>

      {/* Right: Engine Profiler & Accessibility Controls */}
      <div className="flex items-center space-x-2.5">
        {/* Idle Management & Continuous Automation Deck */}
        {onOpenIdleDeck && (
          <button
            onClick={onOpenIdleDeck}
            className="bg-emerald-950/90 hover:bg-emerald-900 border border-emerald-400 text-emerald-300 px-2.5 py-1 rounded text-[11px] font-black tracking-wide flex items-center gap-1.5 shadow-[0_0_12px_rgba(0,255,157,0.25)] transition-all cursor-pointer"
            title="Open Continuous Idle Management & Incremental Upgrades"
          >
            <span className="w-2 h-2 rounded-full bg-emerald-400" />
            <span>IDLE DECK (+${Math.round(engine.getIncomeRates().creditsPerSec)}/s)</span>
          </button>
        )}

        {/* Cyan Network Tactical Monitor */}
        <button
          onClick={onOpenCyanNetwork}
          className="bg-cyan-950/90 hover:bg-cyan-900 border border-cyan-400 text-cyan-300 px-2.5 py-1 rounded text-[11px] font-black tracking-wide flex items-center gap-1.5 shadow-[0_0_12px_rgba(0,229,255,0.25)] transition-all cursor-pointer animate-pulse"
          title="Open Cyan Network Grid Telemetry"
        >
          <span className="w-2 h-2 rounded-full bg-cyan-400" />
          <span>CYAN NET: 48 NODES</span>
        </button>

        {/* Vulkan Hardware Accelerated Pipeline Status */}
        <div className="hidden lg:flex items-center space-x-1.5 bg-[#0C1524] px-2 py-0.5 rounded border border-cyan-500/30 text-cyan-400/90 text-[10px]">
          <span className="w-1.5 h-1.5 rounded-full bg-emerald-400 animate-ping" />
          <span>VULKAN SPIR-V</span>
        </div>

        {/* Real-time FPS Telemetry */}
        <div className="bg-[#0C1420] px-2 py-0.5 rounded border border-emerald-500/40 text-emerald-400 text-[11px] font-bold flex items-center gap-1">
          <Activity className="w-3 h-3 text-emerald-400" />
          <span>FPS: {fps.toFixed(1)}</span>
        </div>

        {/* Intel Codex Toggle */}
        <button
          onClick={onToggleIntel}
          className={`p-1.5 rounded border transition-colors cursor-pointer ${
            showIntel
              ? 'bg-cyan-900 border-cyan-400 text-white'
              : 'bg-[#101826] border-gray-700 text-gray-300 hover:text-white'
          }`}
          title="Toggle Intel Directives (I)"
        >
          <Info className="w-3.5 h-3.5" />
        </button>

        {/* High Contrast Toggle */}
        <button
          onClick={onToggleHighContrast}
          className={`p-1.5 rounded border transition-colors cursor-pointer ${
            highContrast
              ? 'bg-amber-900 border-amber-400 text-amber-200'
              : 'bg-[#101826] border-gray-700 text-gray-300 hover:text-white'
          }`}
          title="Toggle High Contrast Mode (H)"
        >
          <Contrast className="w-3.5 h-3.5" />
        </button>

        {/* Audio Mute */}
        <button
          onClick={toggleMute}
          className="p-1.5 rounded border border-gray-700 bg-[#101826] text-gray-300 hover:text-white transition-colors cursor-pointer"
          title="Toggle Audio FX"
        >
          {isMuted ? <VolumeX className="w-3.5 h-3.5 text-red-400" /> : <Volume2 className="w-3.5 h-3.5 text-emerald-400" />}
        </button>
      </div>
    </header>
  );
};
