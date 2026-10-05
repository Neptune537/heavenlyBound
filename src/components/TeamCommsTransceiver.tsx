import React, { useState, useEffect, useRef } from 'react';
import { CncGameStateEngine, RadioTransmission } from '../services/gameState';
import { 
  Radio, 
  Send, 
  Plane, 
  Crosshair, 
  Activity, 
  Volume2, 
  Minimize2, 
  Maximize2, 
  ShieldCheck, 
  Wifi, 
  Flame,
  ChevronDown,
  RotateCcw
} from 'lucide-react';
import { soundManager } from '../services/sound';

interface TeamCommsTransceiverProps {
  engine: CncGameStateEngine;
  onRefresh: () => void;
}

export const TeamCommsTransceiver: React.FC<TeamCommsTransceiverProps> = ({ engine, onRefresh }) => {
  const [isOpen, setIsOpen] = useState<boolean>(false);
  const [activeChannel, setActiveChannel] = useState<string>('CH-2 AIR WING');
  const [customInput, setCustomInput] = useState<string>('');
  const [isAudioTransmitting, setIsAudioTransmitting] = useState<boolean>(false);
  const canvasRef = useRef<HTMLCanvasElement | null>(null);

  // Animated Audio Spectrum Waveform
  useEffect(() => {
    let animId: number;
    let tick = 0;

    const render = () => {
      const canvas = canvasRef.current;
      if (canvas) {
        const ctx = canvas.getContext('2d');
        if (ctx) {
          ctx.clearRect(0, 0, canvas.width, canvas.height);
          const barCount = 18;
          const barWidth = canvas.width / barCount - 2;

          for (let i = 0; i < barCount; i++) {
            const h = Math.abs(Math.sin(tick * 0.12 + i * 0.45)) * (canvas.height * 0.8) + 4;
            const x = i * (barWidth + 2);
            const y = canvas.height - h;

            // Fluorescent gradient
            const grad = ctx.createLinearGradient(0, y, 0, canvas.height);
            grad.addColorStop(0, '#00FF9D');
            grad.addColorStop(0.6, '#00E5FF');
            grad.addColorStop(1, '#0284C7');

            ctx.fillStyle = grad;
            ctx.fillRect(x, y, barWidth, h);
          }
        }
      }
      tick++;
      animId = requestAnimationFrame(render);
    };

    render();
    return () => cancelAnimationFrame(animId);
  }, []);

  const handleSendCustomMessage = (e: React.FormEvent) => {
    e.preventDefault();
    if (!customInput.trim()) return;

    engine.addCommsMessage('COMMANDER', 'Field Commander', customInput.trim(), activeChannel, 'outgoing');
    setCustomInput('');
    setIsAudioTransmitting(true);
    setTimeout(() => setIsAudioTransmitting(false), 800);
    onRefresh();
  };

  const handleRequestFlyby = () => {
    engine.triggerJetFlyby();
    setIsAudioTransmitting(true);
    setTimeout(() => setIsAudioTransmitting(false), 1200);
    onRefresh();
  };

  const handleCallAirstrike = () => {
    // Find closest hostile unit or building, or strike center of battlefield
    const hostile = engine.units.find(u => u.isEnemy && u.health > 0) || 
                    engine.buildings.find(b => b.isEnemy && b.health > 0);
    const targetX = hostile ? hostile.x : 900;
    const targetY = hostile ? hostile.y : 450;

    engine.triggerAirstrike(targetX, targetY);
    setIsAudioTransmitting(true);
    setTimeout(() => setIsAudioTransmitting(false), 1400);
    onRefresh();
  };

  const handleSitrepPing = () => {
    engine.addCommsMessage(
      'COMMANDER',
      'Field Commander',
      'All squads check in on Cyan Network. Transmit immediate sitrep.',
      activeChannel,
      'outgoing'
    );
    soundManager.playCommsChirp();

    setTimeout(() => {
      engine.addCommsMessage(
        'Vanguard-1',
        'Flight Lead',
        'Vanguard-1 airborne and fully armed. Fluorite avionics reporting 100% telemetry.',
        'CH-2 AIR WING',
        'incoming'
      );
      onRefresh();
    }, 600);

    setTimeout(() => {
      engine.addCommsMessage(
        'Bunker-Alpha',
        'Fortress Commander',
        'Bunker embrasures fully reinforced. Cyan Network shield generator at full power.',
        'CH-3 DEFENSE',
        'incoming'
      );
      onRefresh();
    }, 1200);

    onRefresh();
  };

  if (!isOpen) {
    return (
      <div className="absolute bottom-16 right-4 z-20 pointer-events-auto">
        <button
          onClick={() => {
            setIsOpen(true);
            soundManager.playCommsChirp();
          }}
          className="bg-[#09111C]/95 hover:bg-[#0F1B2B] border-2 border-cyan-400 text-cyan-300 px-4 py-2 rounded-xl shadow-[0_0_20px_rgba(0,229,255,0.3)] flex items-center space-x-2.5 transition-transform active:scale-95 cursor-pointer font-mono"
        >
          <Radio className="w-4 h-4 text-cyan-400 animate-pulse" />
          <span className="font-bold text-xs">CYAN NET COMMS (ACTIVE)</span>
          <span className="w-2 h-2 rounded-full bg-emerald-400 animate-ping" />
        </button>
      </div>
    );
  }

  return (
    <div className="absolute bottom-16 right-4 w-96 max-h-[440px] flex flex-col bg-[#070D18]/95 backdrop-blur-md border-2 border-cyan-500/70 rounded-2xl shadow-[0_0_30px_rgba(0,229,255,0.25)] z-20 font-mono select-none overflow-hidden">
      {/* Fluorite Tactical Header */}
      <div className="bg-gradient-to-r from-cyan-950/80 via-[#0A1626] to-cyan-950/80 border-b border-cyan-500/40 px-3.5 py-2 flex items-center justify-between">
        <div className="flex items-center space-x-2">
          <div className="p-1 bg-cyan-950 border border-cyan-400 rounded-md">
            <Radio className="w-3.5 h-3.5 text-cyan-400 animate-pulse" />
          </div>
          <div>
            <div className="text-xs font-black tracking-wider text-cyan-300 flex items-center gap-1.5">
              <span>CYAN NETWORK // TEAM COMMS</span>
              <span className="text-[9px] bg-emerald-950 border border-emerald-400 text-emerald-300 px-1 py-0.2 rounded font-mono">
                156.4 MHz
              </span>
            </div>
            <div className="text-[9px] text-gray-400">
              VULKAN SPIR-V ACCELERATED TRANSCEIVER
            </div>
          </div>
        </div>

        <div className="flex items-center space-x-1.5">
          {/* Audio Waveform Spectrum */}
          <canvas ref={canvasRef} width={65} height={18} className="rounded opacity-90" />
          <button
            onClick={() => {
              setIsOpen(false);
              soundManager.playSelect();
            }}
            className="p-1 text-gray-400 hover:text-cyan-300 rounded hover:bg-cyan-950 transition-colors cursor-pointer"
            title="Minimize Comms Panel"
          >
            <Minimize2 className="w-3.5 h-3.5" />
          </button>
        </div>
      </div>

      {/* Real-Time Aircraft Telemetry Ribbon */}
      <div className="bg-[#050A14] border-b border-cyan-500/20 px-3 py-1.5 flex items-center justify-between text-[10px]">
        <div className="flex items-center space-x-2 text-cyan-300">
          <Plane className="w-3 h-3 text-cyan-400 animate-pulse" />
          <span className="font-bold">{engine.atmosphericPlane.callsign.toUpperCase()}</span>
          <span className="text-gray-400">
            ALT: {Math.round(engine.atmosphericPlane.altitude)}km | SPEED: {Math.round(engine.atmosphericPlane.speed)} knots
          </span>
        </div>
        <span className={`px-1.5 py-0.5 rounded text-[9px] font-bold ${
          engine.atmosphericPlane.isAirstrike 
            ? 'bg-red-950 border border-red-500 text-red-300 animate-pulse' 
            : 'bg-cyan-950 text-cyan-400'
        }`}>
          {engine.atmosphericPlane.isAirstrike ? 'STRAFING RUN' : 'AIR PATROL'}
        </span>
      </div>

      {/* Channel Selector */}
      <div className="bg-[#091220] px-3 py-1 flex items-center justify-between text-[10px] border-b border-cyan-500/20">
        <span className="text-gray-400">FREQUENCY NET:</span>
        <div className="flex space-x-1">
          {['CH-1 COMMAND', 'CH-2 AIR WING', 'CH-3 DEFENSE'].map(ch => (
            <button
              key={ch}
              onClick={() => {
                setActiveChannel(ch);
                soundManager.playSelect();
              }}
              className={`px-1.5 py-0.5 rounded text-[9px] font-bold transition-colors cursor-pointer ${
                activeChannel === ch
                  ? 'bg-cyan-500 text-black shadow-xs'
                  : 'text-gray-400 hover:text-cyan-300 bg-black/40'
              }`}
            >
              {ch.split(' ')[0]}
            </button>
          ))}
        </div>
      </div>

      {/* Live Radio Chatter Log */}
      <div className="flex-1 overflow-y-auto p-3 space-y-2 max-h-48 text-xs scrollbar-thin scrollbar-thumb-cyan-500/30">
        {engine.commsFeed.map(msg => (
          <div
            key={msg.id}
            className={`p-2 rounded-lg border text-[11px] leading-relaxed transition-all ${
              msg.type === 'outgoing'
                ? 'bg-cyan-950/40 border-cyan-500/50 text-cyan-200 ml-4'
                : msg.callsign.includes('Vanguard')
                ? 'bg-[#0E2038]/80 border-cyan-400/40 text-cyan-100 mr-2'
                : 'bg-[#091424]/70 border-emerald-500/30 text-gray-200 mr-2'
            }`}
          >
            <div className="flex justify-between items-center text-[9px] mb-1 opacity-80">
              <span className="font-bold text-cyan-400 tracking-wide">
                [{msg.callsign}] <span className="text-gray-400 font-normal">{msg.sender}</span>
              </span>
              <span className="text-gray-500">{msg.timestamp}</span>
            </div>
            <p className="text-gray-200">{msg.message}</p>
          </div>
        ))}
      </div>

      {/* Tactical Quick Order Transmitters */}
      <div className="p-2.5 bg-[#091322] border-t border-cyan-500/30 grid grid-cols-3 gap-1.5">
        <button
          onClick={handleRequestFlyby}
          className="bg-cyan-950 hover:bg-cyan-900 border border-cyan-400 text-cyan-300 py-1.5 px-2 rounded-lg text-[10px] font-bold flex items-center justify-center gap-1 shadow-sm transition-transform active:scale-95 cursor-pointer"
          title="Order Vanguard-1 to execute a supersonic low-altitude flyby over player"
        >
          <Plane className="w-3 h-3 text-cyan-400" />
          <span>JET FLYBY</span>
        </button>

        <button
          onClick={handleCallAirstrike}
          className="bg-red-950 hover:bg-red-900 border border-red-500 text-red-300 py-1.5 px-2 rounded-lg text-[10px] font-bold flex items-center justify-center gap-1 shadow-sm transition-transform active:scale-95 cursor-pointer animate-pulse"
          title="Direct Vanguard-1 to drop precision kinetic bombs on closest enemy target"
        >
          <Crosshair className="w-3 h-3 text-red-400" />
          <span>AIRSTRIKE</span>
        </button>

        <button
          onClick={handleSitrepPing}
          className="bg-[#0F2236] hover:bg-[#163352] border border-cyan-500/40 text-cyan-200 py-1.5 px-2 rounded-lg text-[10px] font-bold flex items-center justify-center gap-1 shadow-sm transition-transform active:scale-95 cursor-pointer"
          title="Broadcast status ping across the Cyan Network"
        >
          <Activity className="w-3 h-3 text-emerald-400" />
          <span>SITREP PING</span>
        </button>
      </div>

      {/* Manual Transmission Input Form */}
      <form onSubmit={handleSendCustomMessage} className="p-2 bg-[#050A14] border-t border-cyan-500/20 flex space-x-1.5">
        <input
          type="text"
          value={customInput}
          onChange={e => setCustomInput(e.target.value)}
          placeholder="Transmit order to team..."
          className="flex-1 bg-[#0A1320] border border-cyan-500/40 rounded-lg px-2.5 py-1 text-xs text-cyan-200 placeholder-gray-500 focus:outline-hidden focus:border-cyan-400 font-mono"
        />
        <button
          type="submit"
          className="bg-cyan-500 hover:bg-cyan-400 text-black px-3 py-1 rounded-lg text-xs font-bold flex items-center gap-1 transition-transform active:scale-95 cursor-pointer shadow-xs shadow-cyan-950"
        >
          <Send className="w-3 h-3 fill-black" />
          <span>SEND</span>
        </button>
      </form>
    </div>
  );
};
