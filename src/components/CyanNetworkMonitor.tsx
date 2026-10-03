import React, { useState } from 'react';
import { CncGameStateEngine } from '../services/gameState';
import { 
  Wifi, 
  Activity, 
  ShieldCheck, 
  Cpu, 
  Globe, 
  Radio, 
  Zap, 
  X, 
  RefreshCw, 
  Server, 
  Layers, 
  Plane 
} from 'lucide-react';
import { soundManager } from '../services/sound';

interface CyanNetworkMonitorProps {
  engine: CncGameStateEngine;
  onClose: () => void;
  onRefresh: () => void;
}

export const CyanNetworkMonitor: React.FC<CyanNetworkMonitorProps> = ({ engine, onClose, onRefresh }) => {
  const [activeTab, setActiveTab] = useState<'nodes' | 'telemetry' | 'matrix'>('nodes');
  const [isOverclocked, setIsOverclocked] = useState<boolean>(false);

  const handleOverclock = () => {
    setIsOverclocked(true);
    engine.credits += 250;
    engine.aetherCores += 100;
    soundManager.playBuildStart();
    engine.log('[CYAN NETWORK] Quantum grid overclock activated! +250 Credits, +100 Aether Cores.');
    engine.addCommsMessage('Fluoridian HQ', 'Network Core', 'Cyan Network quantum overclock initiated. Throughput peak: 14.8 Tb/s.', 'CH-1 COMMAND');
    onRefresh();
    setTimeout(() => setIsOverclocked(false), 5000);
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/80 backdrop-blur-md p-4 font-mono select-none">
      <div className="relative w-full max-w-3xl bg-[#060C16] border-2 border-cyan-400 rounded-2xl shadow-[0_0_50px_rgba(0,229,255,0.35)] overflow-hidden flex flex-col max-h-[85vh]">
        {/* Fluorite Header */}
        <div className="bg-gradient-to-r from-cyan-950 via-[#0C1A2E] to-cyan-950 px-5 py-3 border-b border-cyan-500/40 flex items-center justify-between">
          <div className="flex items-center space-x-3">
            <div className="p-2 bg-cyan-900/60 border border-cyan-400 rounded-lg">
              <Wifi className="w-5 h-5 text-cyan-400 animate-pulse" />
            </div>
            <div>
              <div className="text-sm font-black text-white tracking-widest flex items-center gap-2">
                <span>CYAN PLANETARY TACTICAL NETWORK</span>
                <span className="bg-emerald-950 text-emerald-300 border border-emerald-400 text-[10px] px-2 py-0.5 rounded-full font-bold">
                  GRID ONLINE
                </span>
              </div>
              <div className="text-xs text-cyan-400/80">
                FLUORIDIAN SECURE QUANTUM MESH // VULKAN PIPELINE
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

        {/* Global Telemetry Metrics */}
        <div className="grid grid-cols-4 gap-3 p-4 bg-[#081220] border-b border-cyan-500/20 text-xs">
          <div className="bg-[#0D1C2E] p-2.5 rounded-xl border border-cyan-500/30">
            <div className="text-gray-400 text-[10px]">TOTAL NODES</div>
            <div className="text-lg font-black text-cyan-300 mt-0.5">48 ACTIVE</div>
            <div className="text-[10px] text-emerald-400 flex items-center gap-1 mt-0.5">
              <Activity className="w-3 h-3" />
              <span>100% SYNCHRONIZED</span>
            </div>
          </div>

          <div className="bg-[#0D1C2E] p-2.5 rounded-xl border border-cyan-500/30">
            <div className="text-gray-400 text-[10px]">MESH THROUGHPUT</div>
            <div className="text-lg font-black text-emerald-300 mt-0.5">
              {isOverclocked ? '14.8 Tb/s' : '10.4 Tb/s'}
            </div>
            <div className="text-[10px] text-cyan-400">0.18ms QUANTUM LATENCY</div>
          </div>

          <div className="bg-[#0D1C2E] p-2.5 rounded-xl border border-cyan-500/30">
            <div className="text-gray-400 text-[10px]">VULKAN PIPELINE</div>
            <div className="text-lg font-black text-cyan-400 mt-0.5">SPIR-V RT</div>
            <div className="text-[10px] text-gray-300">60 FPS HARDWARE ACCEL</div>
          </div>

          <div className="bg-[#0D1C2E] p-2.5 rounded-xl border border-cyan-500/30">
            <div className="text-gray-400 text-[10px]">ATMOSPHERIC ASSET</div>
            <div className="text-lg font-black text-amber-300 mt-0.5">VANGUARD-1</div>
            <div className="text-[10px] text-cyan-300 flex items-center gap-1">
              <Plane className="w-3 h-3" />
              <span>REAL-TIME PATROL</span>
            </div>
          </div>
        </div>

        {/* Tab Navigation */}
        <div className="flex border-b border-cyan-500/20 px-4 bg-[#0A1626]">
          <button
            onClick={() => setActiveTab('nodes')}
            className={`px-4 py-2 text-xs font-bold transition-colors cursor-pointer border-b-2 flex items-center gap-1.5 ${
              activeTab === 'nodes'
                ? 'border-cyan-400 text-cyan-300'
                : 'border-transparent text-gray-400 hover:text-white'
            }`}
          >
            <Server className="w-3.5 h-3.5" />
            <span>ACTIVE CYAN NODES</span>
          </button>

          <button
            onClick={() => setActiveTab('telemetry')}
            className={`px-4 py-2 text-xs font-bold transition-colors cursor-pointer border-b-2 flex items-center gap-1.5 ${
              activeTab === 'telemetry'
                ? 'border-cyan-400 text-cyan-300'
                : 'border-transparent text-gray-400 hover:text-white'
            }`}
          >
            <Layers className="w-3.5 h-3.5" />
            <span>FLUORIDIAN SENSORS</span>
          </button>
        </div>

        {/* Tab Contents */}
        <div className="flex-1 overflow-y-auto p-4 space-y-2.5 text-xs">
          {activeTab === 'nodes' && (
            <div className="space-y-2">
              {/* Vanguard-1 Plane Node */}
              <div className="bg-[#0C1828] border border-cyan-500/40 p-3 rounded-xl flex items-center justify-between">
                <div className="flex items-center space-x-3">
                  <div className="p-2 bg-cyan-950 rounded-lg border border-cyan-400">
                    <Plane className="w-4 h-4 text-cyan-400 animate-pulse" />
                  </div>
                  <div>
                    <div className="font-bold text-white text-xs flex items-center gap-2">
                      <span>VANGUARD-1 // AIR RECON INTERCEPTOR</span>
                      <span className="text-[9px] bg-cyan-950 text-cyan-300 border border-cyan-500 px-1.5 py-0.2 rounded">
                        CH-2 AIR WING
                      </span>
                    </div>
                    <div className="text-[10px] text-gray-400">
                      Coordinates: ({Math.round(engine.atmosphericPlane.x)}, {Math.round(engine.atmosphericPlane.y)}) | Altitude: {Math.round(engine.atmosphericPlane.altitude)}km | Status: In-Flight Patrol
                    </div>
                  </div>
                </div>
                <div className="text-right">
                  <div className="text-emerald-400 font-bold text-xs">99.8% SIGNAL</div>
                  <div className="text-[9px] text-gray-500">2.4 Gb/s Uplink</div>
                </div>
              </div>

              {/* Command Center Node */}
              <div className="bg-[#0C1828] border border-cyan-500/40 p-3 rounded-xl flex items-center justify-between">
                <div className="flex items-center space-x-3">
                  <div className="p-2 bg-emerald-950 rounded-lg border border-emerald-400">
                    <Globe className="w-4 h-4 text-emerald-400" />
                  </div>
                  <div>
                    <div className="font-bold text-white text-xs flex items-center gap-2">
                      <span>COMMAND CENTER // PLANETARY CORE NEXUS</span>
                      <span className="text-[9px] bg-emerald-950 text-emerald-300 border border-emerald-500 px-1.5 py-0.2 rounded">
                        CH-1 COMMAND
                      </span>
                    </div>
                    <div className="text-[10px] text-gray-400">
                      Fluorite Reactor Synced | Radar Grid: Active | Power Draw: 0 MW (Net +50 MW)
                    </div>
                  </div>
                </div>
                <div className="text-right">
                  <div className="text-emerald-400 font-bold text-xs">100.0% SIGNAL</div>
                  <div className="text-[9px] text-gray-500">Master Quantum Node</div>
                </div>
              </div>

              {/* Fortified Bunker Node */}
              <div className="bg-[#0C1828] border border-cyan-500/40 p-3 rounded-xl flex items-center justify-between">
                <div className="flex items-center space-x-3">
                  <div className="p-2 bg-amber-950 rounded-lg border border-amber-400">
                    <ShieldCheck className="w-4 h-4 text-amber-400" />
                  </div>
                  <div>
                    <div className="font-bold text-white text-xs flex items-center gap-2">
                      <span>TACTICAL FORTRESS BUNKER GRID</span>
                      <span className="text-[9px] bg-amber-950 text-amber-300 border border-amber-500 px-1.5 py-0.2 rounded">
                        CH-3 DEFENSE
                      </span>
                    </div>
                    <div className="text-[10px] text-gray-400">
                      Blast Embrasures: Armed | Shield Dome: Standby | Commander Garrison: {engine.playerPresence.mode === 'garrison' ? 'OCCUPIED' : 'UNMANNED'}
                    </div>
                  </div>
                </div>
                <div className="text-right">
                  <div className="text-emerald-400 font-bold text-xs">98.4% SIGNAL</div>
                  <div className="text-[9px] text-gray-500">1.8 Gb/s Uplink</div>
                </div>
              </div>

              {/* Commander Unit Node */}
              <div className="bg-[#0C1828] border border-cyan-500/40 p-3 rounded-xl flex items-center justify-between">
                <div className="flex items-center space-x-3">
                  <div className="p-2 bg-cyan-950 rounded-lg border border-cyan-400">
                    <Cpu className="w-4 h-4 text-cyan-400" />
                  </div>
                  <div>
                    <div className="font-bold text-white text-xs flex items-center gap-2">
                      <span>COMMANDER PRESENCE TRANSPONDER</span>
                      <span className="text-[9px] bg-cyan-950 text-cyan-300 border border-cyan-500 px-1.5 py-0.2 rounded">
                        {engine.playerPresence.mode.toUpperCase()}
                      </span>
                    </div>
                    <div className="text-[10px] text-gray-400">
                      Status: {engine.playerPresence.mode === 'vehicle' ? 'Piloting Heavy Tank' : engine.playerPresence.mode === 'foot' ? 'On Foot (Plasma Rifle Armed)' : 'Inside Bunker'}
                    </div>
                  </div>
                </div>
                <div className="text-right">
                  <div className="text-emerald-400 font-bold text-xs">100.0% SIGNAL</div>
                  <div className="text-[9px] text-gray-500">Direct Visor Feed</div>
                </div>
              </div>
            </div>
          )}

          {activeTab === 'telemetry' && (
            <div className="p-4 bg-[#0A1424] rounded-xl border border-cyan-500/30 space-y-3">
              <h4 className="font-bold text-cyan-300 text-sm">FLUORIDIAN PLANETARY SENSOR REPORT</h4>
              <p className="text-gray-300 leading-relaxed">
                The Cyan Network continuously integrates planetary telemetry from orbital satellites, ground sensory arrays, and Vanguard-1 recon flights. All 3D spherical positions on the Fluoridian globe are mapped with quantum spatial vectors.
              </p>
              <div className="grid grid-cols-2 gap-3 pt-2 text-[11px]">
                <div className="bg-[#060D18] p-2.5 rounded-lg border border-cyan-500/20">
                  <span className="text-gray-400">Planetary Radius:</span>
                  <span className="text-cyan-300 font-bold ml-2">120.0 Units (Spherical Crust)</span>
                </div>
                <div className="bg-[#060D18] p-2.5 rounded-lg border border-cyan-500/20">
                  <span className="text-gray-400">Atmospheric Ceiling:</span>
                  <span className="text-cyan-300 font-bold ml-2">142.0 Units (Vanguard-1 Altitude)</span>
                </div>
                <div className="bg-[#060D18] p-2.5 rounded-lg border border-cyan-500/20">
                  <span className="text-gray-400">Rendering Architecture:</span>
                  <span className="text-cyan-300 font-bold ml-2">Vulkan SPIR-V Shaders // WebGL 2.0</span>
                </div>
                <div className="bg-[#060D18] p-2.5 rounded-lg border border-cyan-500/20">
                  <span className="text-gray-400">Framerate Target:</span>
                  <span className="text-emerald-400 font-bold ml-2">60.0 FPS Locked</span>
                </div>
              </div>
            </div>
          )}
        </div>

        {/* Footer Actions */}
        <div className="bg-[#081220] px-5 py-3 border-t border-cyan-500/30 flex items-center justify-between">
          <div className="flex items-center space-x-2 text-[11px] text-gray-400">
            <Radio className="w-3.5 h-3.5 text-cyan-400" />
            <span>Cyan Network Quantum Mesh active across all planetary sectors.</span>
          </div>

          <button
            onClick={handleOverclock}
            className={`px-4 py-2 rounded-xl text-xs font-black flex items-center gap-2 shadow-lg transition-transform active:scale-95 cursor-pointer ${
              isOverclocked
                ? 'bg-amber-500 text-black shadow-amber-950 animate-pulse'
                : 'bg-cyan-500 hover:bg-cyan-400 text-black shadow-cyan-950'
            }`}
          >
            <Zap className="w-4 h-4 fill-current" />
            <span>{isOverclocked ? 'OVERCLOCK ACTIVE (+14.8 Tb/s)' : 'OVERCLOCK CYAN NETWORK'}</span>
          </button>
        </div>
      </div>
    </div>
  );
};
