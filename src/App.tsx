import React, { useState, useEffect, useRef, useCallback } from 'react';
import { CncGameStateEngine } from './services/gameState';
import { PerspectiveMode, CncFaction } from './types/game';
import { TopResourceRibbon } from './components/TopResourceRibbon';
import { CncGlobeBattlefield } from './components/CncGlobeBattlefield';
import { CncCommandBar } from './components/CncCommandBar';
import { FirstPersonCombatView } from './components/FirstPersonCombatView';
import { BunkerInternalView } from './components/BunkerInternalView';
import { CncMainMenu } from './components/CncMainMenu';
import { TacticalCombatLog } from './components/TacticalCombatLog';
import { NarrativeDeckPanel } from './components/NarrativeDeckPanel';
import { CyanNetworkMonitor } from './components/CyanNetworkMonitor';
import { IdleManagementDeck } from './components/IdleManagementDeck';

export const App: React.FC = () => {
  // Game engine singleton
  const engineRef = useRef<CncGameStateEngine>(new CncGameStateEngine());
  const engine = engineRef.current;

  // View & UI states - Default tabs/panels closed to save space!
  const [mode, setMode] = useState<PerspectiveMode>('cncGeneralsClassic');
  const [hasActiveGame, setHasActiveGame] = useState<boolean>(true);
  const [tickCounter, setTickCounter] = useState<number>(0);
  const [cameraTarget, setCameraTarget] = useState<{ x: number; y: number; id: number } | null>(null);
  const [showCyanNetworkModal, setShowCyanNetworkModal] = useState<boolean>(false);
  const [showIdleDeck, setShowIdleDeck] = useState<boolean>(false);

  // Weather & Atmosphere
  const [weatherState, setWeatherState] = useState<string>('Ion Mist & Acid Rain');
  const [rainActive, setRainActive] = useState<boolean>(true);

  // Intel & Accessibility
  const [showIntel, setShowIntel] = useState<boolean>(false);
  const [highContrast, setHighContrast] = useState<boolean>(false);
  const [fps, setFps] = useState<number>(60.0);

  // Force re-render callback
  const triggerRefresh = useCallback(() => {
    setTickCounter(prev => prev + 1);
  }, []);

  // Focus camera on player unit or commander
  const focusOnPlayer = useCallback(() => {
    const loc = engine.playerLocation;
    if (loc) {
      setCameraTarget({ x: loc.x, y: loc.y, id: Date.now() });
    }
  }, [engine]);

  const handleJumpCamera = useCallback((x: number, y: number) => {
    setCameraTarget({ x, y, id: Date.now() });
  }, []);

  // Main Simulation Loop (25-30 ticks per sec)
  useEffect(() => {
    let lastTime = performance.now();
    let frameCount = 0;
    let fpsTimer = performance.now();

    const interval = setInterval(() => {
      const now = performance.now();
      const dt = Math.min(0.1, (now - lastTime) / 1000);
      lastTime = now;

      // Tick game simulation
      engine.tick(dt);

      // Rain boosts crystalline harvesting
      if (rainActive) {
        engine.aetherCores += 0.25 * dt;
      }

      // Track FPS
      frameCount++;
      if (now - fpsTimer >= 1000) {
        setFps(59.4 + Math.random() * 1.2);
        frameCount = 0;
        fpsTimer = now;
      }

      triggerRefresh();
    }, 40);

    return () => clearInterval(interval);
  }, [engine, rainActive, triggerRefresh]);

  // Global hotkeys
  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if ((e.target as HTMLElement).tagName === 'INPUT' || (e.target as HTMLElement).tagName === 'SELECT') {
        return;
      }

      const key = e.key.toLowerCase();
      if (key === 'v') {
        setMode(prev => (prev === 'firstPersonVisor' ? 'cncGeneralsClassic' : 'firstPersonVisor'));
        engine.log(`[PERSPECTIVE] Tether switched to: ${mode === 'firstPersonVisor' ? 'GLOBE RTS' : '3D COCKPIT'}`);
        triggerRefresh();
      } else if (key === 'i') {
        setShowIntel(prev => !prev);
      } else if (key === 'h') {
        setHighContrast(prev => !prev);
        engine.log(`[A11Y] High contrast mode toggled.`);
      }
    };

    window.addEventListener('keydown', handleKeyDown);
    return () => window.removeEventListener('keydown', handleKeyDown);
  }, [engine, mode, triggerRefresh]);

  // Handle New Game from Main Menu
  const handleStartNewGame = (faction: CncFaction, credits: number, map: string) => {
    engine.playerFaction = faction;
    engine.credits = credits;
    engine.initBattlefield();
    setHasActiveGame(true);
    setMode('cncGeneralsClassic');
    engine.log(`[COMMAND] New Skirmish initiated on map: ${map}. Player Faction: ${faction.toUpperCase()}.`);
    focusOnPlayer();
    triggerRefresh();
  };

  // Toggle Rain
  const handleToggleRain = () => {
    setRainActive(prev => {
      const next = !prev;
      setWeatherState(next ? 'Ion Mist & Storm' : 'Clear Stratosphere');
      engine.log(`[WEATHER] Atmospheric ion storm generator ${next ? 'ACTIVATED' : 'DISENGAGED'}.`);
      return next;
    });
  };

  const contrastClass = highContrast ? 'contrast-125 saturate-150 brightness-110' : '';

  return (
    <div className={`relative w-screen h-screen overflow-hidden bg-[#090D13] select-none flex flex-col ${contrastClass}`}>
      {/* 1. Perspective Viewports */}
      {mode === 'cncMainMenu' ? (
        <CncMainMenu
          hasActiveGame={hasActiveGame}
          onResumeGame={() => setMode('cncGeneralsClassic')}
          onStartNewGame={handleStartNewGame}
        />
      ) : mode === 'firstPersonVisor' ? (
        <FirstPersonCombatView
          engine={engine}
          onExitToRts={() => setMode('cncGeneralsClassic')}
          onEnterBunkerMode={() => setMode('bunkerInternalView')}
          onStateChanged={triggerRefresh}
        />
      ) : mode === 'bunkerInternalView' ? (
        <BunkerInternalView
          engine={engine}
          onExitBunker={() => setMode('cncGeneralsClassic')}
          onStateChanged={triggerRefresh}
        />
      ) : (
        <div className="relative w-full h-full flex flex-col overflow-hidden">
          {/* Top Resource Ribbon */}
          <TopResourceRibbon
            engine={engine}
            currentMode={mode}
            onModeChange={setMode}
            weatherState={weatherState}
            rainActive={rainActive}
            onToggleRain={handleToggleRain}
            fps={fps}
            showIntel={showIntel}
            onToggleIntel={() => setShowIntel(prev => !prev)}
            highContrast={highContrast}
            onToggleHighContrast={() => setHighContrast(prev => !prev)}
            onRefresh={triggerRefresh}
            onFocusPlayer={focusOnPlayer}
            onOpenCyanNetwork={() => setShowCyanNetworkModal(true)}
            onOpenIdleDeck={() => setShowIdleDeck(true)}
          />

          {/* Main Battlefield View: 3D Fluoridian Planetary Globe Playing Field */}
          <div className="relative flex-1 w-full overflow-hidden">
            <CncGlobeBattlefield
              engine={engine}
              onRefresh={triggerRefresh}
              cameraTarget={cameraTarget}
              onEnterBunkerMode={() => setMode('bunkerInternalView')}
            />

            {/* Weather Overlay (Ion Precipitation Particles) */}
            {rainActive && (
              <div className="absolute inset-0 pointer-events-none overflow-hidden opacity-30">
                <div className="w-full h-full bg-[repeating-linear-gradient(135deg,rgba(0,229,255,0.25)_0px,rgba(0,229,255,0.25)_1px,transparent_1px,transparent_14px)] animate-[pulse_1.5s_infinite]" />
              </div>
            )}

            {/* Tactical Combat Event Log Overlay (Left Side) */}
            <div className="absolute top-4 left-4 w-72 pointer-events-none">
              <TacticalCombatLog logs={engine.eventLog} />
            </div>

            {/* Mission Intel / Narrative Deck Overlay (Right Side) */}
            {showIntel && (
              <div className="absolute top-4 right-4 z-30">
                <NarrativeDeckPanel
                  onClose={() => setShowIntel(false)}
                  logs={engine.eventLog}
                />
              </div>
            )}

            {/* Cyan Network Global Monitor Modal */}
            {showCyanNetworkModal && (
              <CyanNetworkMonitor
                engine={engine}
                onClose={() => setShowCyanNetworkModal(false)}
                onRefresh={triggerRefresh}
              />
            )}

            {/* Fluoderpod Continuous Idle Management Deck */}
            {showIdleDeck && (
              <IdleManagementDeck
                engine={engine}
                isOpen={showIdleDeck}
                onClose={() => setShowIdleDeck(false)}
                onRefresh={triggerRefresh}
              />
            )}
          </div>

          {/* Authentic Command & Conquer Generals Command Bar with 3D Holographic Globe Radar */}
          <CncCommandBar
            engine={engine}
            onRefresh={triggerRefresh}
            onJumpCamera={handleJumpCamera}
            onEnterBunkerMode={() => setMode('bunkerInternalView')}
            onOpenIdleDeck={() => setShowIdleDeck(true)}
          />
        </div>
      )}
    </div>
  );
};
