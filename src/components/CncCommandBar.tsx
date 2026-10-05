import React, { useState } from 'react';
import { CncGameStateEngine } from '../services/gameState';
import { CNC_BUILDINGS, CNC_UNITS } from '../services/cncDatabase';
import { HolographicRadarGlobe } from './HolographicRadarGlobe';
import { BuildingDefinition, UnitDefinition, GeneralPower } from '../types/game';
import { 
  Shield, 
  Zap, 
  Crosshair, 
  DollarSign, 
  Hammer, 
  Award, 
  Wrench, 
  Trash2, 
  Radio, 
  Plane, 
  Bomb, 
  Car, 
  Flame, 
  Package, 
  Skull,
  Bot,
  Footprints,
  LogOut,
  Eye,
  Home,
  ChevronDown,
  ChevronUp,
  TrendingUp
} from 'lucide-react';
import { soundManager } from '../services/sound';

interface CncCommandBarProps {
  engine: CncGameStateEngine;
  onRefresh: () => void;
  onJumpCamera?: (worldX: number, worldY: number) => void;
  onEnterBunkerMode?: () => void;
  onOpenIdleDeck?: () => void;
}

type CommandTab = 'buildings' | 'vehicles' | 'powers';

export const CncCommandBar: React.FC<CncCommandBarProps> = ({ 
  engine, 
  onRefresh, 
  onJumpCamera,
  onEnterBunkerMode,
  onOpenIdleDeck
}) => {
  // Default all tabs / command console to closed/collapsed to save space as requested!
  const [isExpanded, setIsExpanded] = useState<boolean>(false);
  const [activeTab, setActiveTab] = useState<CommandTab>('buildings');

  // Selected Unit or Building for Inspector
  const selectedUnit = engine.units.find(u => u.isSelected && !u.isEnemy);
  const selectedBuilding = engine.buildings.find(b => b.isSelected && !b.isEnemy);

  // Available Buildings for player faction
  const factionBuildings = CNC_BUILDINGS.filter(b => b.faction === engine.playerFaction);
  // Available Units for player faction
  const factionUnits = CNC_UNITS.filter(u => u.faction === engine.playerFaction);

  const getBuildingIcon = (iconName: string) => {
    switch (iconName) {
      case 'Shield': return <Shield className="w-4 h-4 text-cyan-400" />;
      case 'Zap': return <Zap className="w-4 h-4 text-amber-400" />;
      case 'Hammer': return <Hammer className="w-4 h-4 text-emerald-400" />;
      case 'Crosshair': return <Crosshair className="w-4 h-4 text-red-400" />;
      case 'Package': return <Package className="w-4 h-4 text-yellow-400" />;
      case 'Radio': return <Radio className="w-4 h-4 text-cyan-400" />;
      case 'Skull': return <Skull className="w-4 h-4 text-orange-400" />;
      default: return <Hammer className="w-4 h-4 text-cyan-400" />;
    }
  };

  const getPowerIcon = (iconName: string) => {
    switch (iconName) {
      case 'Plane': return <Plane className="w-4 h-4 text-cyan-300" />;
      case 'Bomb': return <Bomb className="w-4 h-4 text-amber-300" />;
      case 'Radio': return <Radio className="w-4 h-4 text-red-400" />;
      case 'Wrench': return <Wrench className="w-4 h-4 text-emerald-400" />;
      default: return <Award className="w-4 h-4 text-cyan-300" />;
    }
  };

  return (
    <div className="w-full bg-[#0D1219] border-t-2 border-[#384A5C] text-gray-200 select-none shadow-2xl flex flex-col font-mono">
      {/* 1. Top Ribbon: Faction, Credits, Power Grid, Generals Rank & Action Toggles */}
      <div className="h-9 px-3 bg-[#090D14] border-b border-[#1E293B] flex items-center justify-between text-xs gap-2">
        {/* Left: Faction & Credits */}
        <div className="flex items-center space-x-2.5">
          {/* Faction Badge */}
          <div className="flex items-center space-x-1.5">
            <div className="w-2.5 h-2.5 rounded-full bg-cyan-400 animate-pulse" />
            <span className="font-black tracking-wider text-cyan-300 uppercase text-[11px]">
              {engine.playerFaction}
            </span>
          </div>

          {/* Credits + Income Rate */}
          <div className="flex items-center space-x-1.5 bg-[#131C29] px-2.5 py-0.5 rounded border border-cyan-500/30">
            <DollarSign className="w-3.5 h-3.5 text-emerald-400" />
            <span className="font-bold text-emerald-400 text-xs">
              ${Math.round(engine.credits).toLocaleString()}
            </span>
            <span className="text-[10px] text-emerald-300/80">
              (+${Math.round(engine.getIncomeRates().creditsPerSec)}/s)
            </span>
          </div>

          {/* Power Grid */}
          <div className="hidden sm:flex items-center space-x-1.5 bg-[#131C29] px-2.5 py-0.5 rounded border border-[#1E293B]">
            <Zap className="w-3 h-3 text-amber-400" />
            <span className={`font-bold text-[11px] ${engine.hasLowPower ? 'text-red-400 animate-pulse' : 'text-amber-400'}`}>
              {engine.powerConsumed}/{engine.powerProduced} GW
            </span>
          </div>
        </div>

        {/* Right: Quick Action Buttons & Expand Toggle */}
        <div className="flex items-center space-x-2">
          {/* Direct Fire Weapons Button */}
          <button
            onClick={() => {
              const hostile = engine.units.find(u => u.isEnemy && u.health > 0) || engine.buildings.find(b => b.isEnemy && b.health > 0);
              const pLoc = engine.playerLocation;
              let angle = 0;
              if (hostile && pLoc) {
                angle = Math.atan2(hostile.y - pLoc.y, hostile.x - pLoc.x);
              }
              const fired = engine.manualFirePrimary(angle);
              if (!fired) soundManager.playCannonShot();
              onRefresh();
            }}
            className="bg-red-950 hover:bg-red-900 border border-red-500 text-red-300 px-2.5 py-1 rounded text-[11px] font-bold flex items-center gap-1 shadow-sm transition-transform active:scale-95 cursor-pointer animate-pulse"
            title="Fire vehicle cannon, bunker defense battery, or plasma rifle immediately [SPACE / L-CLICK]"
          >
            <Crosshair className="w-3 h-3 text-red-400" />
            <span>FIRE WEAPONS</span>
          </button>

          {/* Idle Management Deck Button */}
          {onOpenIdleDeck && (
            <button
              onClick={onOpenIdleDeck}
              className="bg-cyan-950 hover:bg-cyan-900 border border-cyan-400 text-cyan-300 px-2.5 py-1 rounded text-[11px] font-bold flex items-center gap-1 shadow-sm transition-transform active:scale-95 cursor-pointer"
              title="Open Continuous Idle Management & Incremental Upgrades Deck"
            >
              <TrendingUp className="w-3 h-3 text-cyan-400" />
              <span>IDLE DECK</span>
            </button>
          )}

          {/* Collapse/Expand Toggle to save space */}
          <button
            onClick={() => {
              setIsExpanded(prev => !prev);
              soundManager.playSelect();
            }}
            className="bg-[#151D28] hover:bg-[#1E293B] border border-gray-600 text-gray-200 px-2 py-1 rounded text-[11px] font-bold flex items-center gap-1 transition-colors cursor-pointer"
            title={isExpanded ? 'Collapse console to save space' : 'Expand tactical build console and radar'}
          >
            {isExpanded ? <ChevronDown className="w-3.5 h-3.5" /> : <ChevronUp className="w-3.5 h-3.5" />}
            <span>{isExpanded ? 'HIDE' : 'BUILD CONSOLE'}</span>
          </button>
        </div>
      </div>

      {/* 2. Bottom Main Command Console (Default closed to save space!) */}
      {isExpanded && (
        <div className="h-44 px-3 py-2 flex items-stretch space-x-3 bg-gradient-to-b from-[#111722] to-[#0A0E17]">
        {/* Left: 3D Holographic Globe Radar */}
        <div className="w-48 bg-[#070B10] border border-cyan-500/40 rounded p-1 flex flex-col items-center justify-between shrink-0 shadow-inner">
          <HolographicRadarGlobe engine={engine} onJumpCamera={onJumpCamera} />
          <div className="w-full flex items-center justify-between px-1 text-[10px] text-cyan-400/80">
            <span>GLOBE RADAR</span>
            <span
              className="text-emerald-400 font-bold hover:underline cursor-pointer"
              onClick={() => {
                const loc = engine.playerLocation;
                if (loc) onJumpCamera?.(loc.x, loc.y);
              }}
            >
              LOCATE YOU
            </span>
          </div>
        </div>

        {/* Middle: Selection Inspector */}
        <div className="w-72 bg-[#090E16] border border-[#1F2C3F] rounded p-2.5 flex flex-col justify-between shrink-0">
          {selectedUnit ? (
            <div className="h-full flex flex-col justify-between">
              <div>
                <div className="flex items-center justify-between border-b border-[#1E293B] pb-1 mb-2">
                  <span className="font-bold text-cyan-300 text-xs flex items-center gap-1.5">
                    <Shield className="w-3.5 h-3.5 text-cyan-400" />
                    {selectedUnit.name.toUpperCase()}
                  </span>
                  {selectedUnit.id === engine.playerPresence.vehicleUnitId ? (
                    <span className="text-[10px] bg-emerald-950 text-emerald-300 px-1.5 py-0.5 rounded border border-emerald-600 font-bold">
                      PILOTED
                    </span>
                  ) : (
                    <span className="text-[10px] bg-cyan-950 text-cyan-300 px-1.5 py-0.5 rounded border border-cyan-700">
                      LVL {Math.min(3, 1 + Math.floor(selectedUnit.kills / 3))}
                    </span>
                  )}
                </div>

                <div className="space-y-1.5 text-xs text-gray-300">
                  <div className="flex justify-between text-[11px]">
                    <span>HULL HEALTH:</span>
                    <span className="font-bold text-emerald-400">
                      {Math.round(selectedUnit.health)} / {selectedUnit.maxHealth}
                    </span>
                  </div>
                  <div className="w-full bg-gray-800 h-1.5 rounded overflow-hidden">
                    <div
                      className="bg-emerald-500 h-full"
                      style={{ width: `${(selectedUnit.health / selectedUnit.maxHealth) * 100}%` }}
                    />
                  </div>

                  <div className="grid grid-cols-2 gap-2 pt-1 text-[10px] text-gray-400">
                    <div>DAMAGE: <span className="text-gray-200 font-bold">{selectedUnit.damage}</span></div>
                    <div>RANGE: <span className="text-gray-200 font-bold">{selectedUnit.range}m</span></div>
                    <div>SPEED: <span className="text-gray-200 font-bold">{selectedUnit.speed}</span></div>
                    <div>KILLS: <span className="text-amber-300 font-bold">{selectedUnit.kills}</span></div>
                  </div>
                </div>
              </div>

              {/* Action & Stance Buttons */}
              <div className="flex space-x-1.5 pt-1">
                {selectedUnit.id === engine.playerPresence.vehicleUnitId ? (
                  <button
                    onClick={() => {
                      engine.disembarkPlayer();
                      onRefresh();
                    }}
                    className="flex-1 bg-emerald-950 hover:bg-emerald-900 text-emerald-300 py-1 rounded text-[10px] font-bold border border-emerald-500 flex items-center justify-center gap-1 transition-colors cursor-pointer animate-pulse"
                  >
                    <Footprints className="w-3 h-3 text-emerald-400" />
                    STEP OUT [E]
                  </button>
                ) : (
                  <button
                    onClick={() => {
                      engine.boardVehicle(selectedUnit);
                      onRefresh();
                    }}
                    className="flex-1 bg-cyan-950 hover:bg-cyan-900 text-cyan-300 py-1 rounded text-[10px] font-bold border border-cyan-600 flex items-center justify-center gap-1 transition-colors cursor-pointer"
                  >
                    <Car className="w-3 h-3 text-cyan-400" />
                    BOARD [E]
                  </button>
                )}
                <button
                  onClick={() => {
                    selectedUnit.targetX = null;
                    selectedUnit.targetY = null;
                    selectedUnit.targetUnitId = null;
                    selectedUnit.targetBuildingId = null;
                    soundManager.playOrder();
                    onRefresh();
                  }}
                  className="flex-1 bg-[#1A2636] hover:bg-[#25374E] text-gray-200 py-1 rounded text-[10px] font-bold border border-gray-600 transition-colors cursor-pointer"
                >
                  HALT (S)
                </button>
                <button
                  onClick={() => {
                    soundManager.playOrder();
                    engine.log(`[STANCE] ${selectedUnit.name} set to AGGRESSIVE HUNT.`);
                    onRefresh();
                  }}
                  className="flex-1 bg-[#1A2636] hover:bg-[#25374E] text-cyan-300 py-1 rounded text-[10px] font-bold border border-cyan-800 transition-colors cursor-pointer"
                >
                  GUARD
                </button>
              </div>
            </div>
          ) : selectedBuilding ? (
            <div className="h-full flex flex-col justify-between">
              <div>
                <div className="flex items-center justify-between border-b border-[#1E293B] pb-1 mb-2">
                  <span className="font-bold text-cyan-300 text-xs">
                    {selectedBuilding.name.toUpperCase()}
                  </span>
                  <span className="text-[10px] text-gray-400">STRUCTURE</span>
                </div>

                <div className="space-y-1.5 text-xs text-gray-300">
                  <div className="flex justify-between text-[11px]">
                    <span>STRUCTURE INTEGRITY:</span>
                    <span className="font-bold text-emerald-400">
                      {Math.round(selectedBuilding.health)} / {selectedBuilding.maxHealth}
                    </span>
                  </div>
                  <div className="w-full bg-gray-800 h-1.5 rounded overflow-hidden">
                    <div
                      className="bg-emerald-500 h-full"
                      style={{ width: `${(selectedBuilding.health / selectedBuilding.maxHealth) * 100}%` }}
                    />
                  </div>

                  {selectedBuilding.productionQueue.length > 0 && (
                    <div className="pt-1">
                      <div className="flex justify-between text-[10px] text-amber-300 mb-0.5">
                        <span>CONSTRUCTING UNIT...</span>
                        <span>
                          {Math.round(
                            (selectedBuilding.productionQueue[0].progress /
                              selectedBuilding.productionQueue[0].duration) *
                              100
                          )}%
                        </span>
                      </div>
                      <div className="w-full bg-gray-800 h-1 rounded overflow-hidden">
                        <div
                          className="bg-amber-400 h-full transition-all"
                          style={{
                            width: `${
                              (selectedBuilding.productionQueue[0].progress /
                                selectedBuilding.productionQueue[0].duration) *
                              100
                            }%`,
                          }}
                        />
                      </div>
                    </div>
                  )}
                </div>
              </div>

              {/* Bunker & Repair & Sell Buttons */}
              <div className="flex space-x-2 pt-1 flex-wrap gap-y-1">
                {selectedBuilding.id === engine.playerPresence.garrisonBuildingId ? (
                  <>
                    {onEnterBunkerMode && (
                      <button
                        onClick={onEnterBunkerMode}
                        className="flex-1 min-w-[90px] bg-cyan-950 hover:bg-cyan-900 text-cyan-300 py-1 rounded text-[10px] font-bold border border-cyan-400 flex items-center justify-center gap-1 transition-colors cursor-pointer animate-pulse"
                      >
                        <Eye className="w-3 h-3 text-cyan-400" />
                        BUNKER VIEW
                      </button>
                    )}
                    <button
                      onClick={() => {
                        engine.exitGarrison();
                        onRefresh();
                      }}
                      className="flex-1 min-w-[90px] bg-amber-950 hover:bg-amber-900 text-amber-300 py-1 rounded text-[10px] font-bold border border-amber-500 flex items-center justify-center gap-1 transition-colors cursor-pointer"
                    >
                      <LogOut className="w-3 h-3 text-amber-400" />
                      EXIT BUNKER [E]
                    </button>
                  </>
                ) : (
                  engine.playerPresence.mode !== 'garrison' && (
                    <button
                      onClick={() => {
                        engine.enterBuilding(selectedBuilding);
                        onRefresh();
                        onEnterBunkerMode?.();
                      }}
                      className="flex-1 min-w-[110px] bg-emerald-950 hover:bg-emerald-900 text-emerald-300 py-1 rounded text-[10px] font-bold border border-emerald-400 flex items-center justify-center gap-1 transition-colors cursor-pointer animate-pulse"
                    >
                      <Home className="w-3 h-3 text-emerald-400" />
                      ENTER BUILDING [E]
                    </button>
                  )
                )}
                <button
                  onClick={() => {
                    if (engine.credits >= 100 && selectedBuilding.health < selectedBuilding.maxHealth) {
                      engine.credits -= 100;
                      selectedBuilding.health = Math.min(selectedBuilding.maxHealth, selectedBuilding.health + 200);
                      soundManager.playSelect();
                      engine.log(`[REPAIR] Engineers dispatched to ${selectedBuilding.name}.`);
                      onRefresh();
                    }
                  }}
                  className="flex-1 bg-[#132A1C] hover:bg-[#1C3E2A] text-emerald-300 py-1 rounded text-[10px] font-bold border border-emerald-700 flex items-center justify-center gap-1 transition-colors cursor-pointer"
                >
                  <Wrench className="w-3 h-3" />
                  REPAIR ($100)
                </button>
                <button
                  onClick={() => {
                    const refund = Math.round(selectedBuilding.maxHealth * 0.4);
                    engine.credits += refund;
                    engine.buildings = engine.buildings.filter(b => b.id !== selectedBuilding.id);
                    soundManager.playSelect();
                    engine.log(`[DECOMMISSION] ${selectedBuilding.name} sold for +$${refund}.`);
                    onRefresh();
                  }}
                  className="flex-1 bg-[#3A1414] hover:bg-[#521C1C] text-red-300 py-1 rounded text-[10px] font-bold border border-red-700 flex items-center justify-center gap-1 transition-colors cursor-pointer"
                >
                  <Trash2 className="w-3 h-3" />
                  SELL
                </button>
              </div>
            </div>
          ) : engine.playerPresence.mode === 'foot' ? (
            <div className="h-full flex flex-col justify-between">
              <div>
                <div className="flex items-center justify-between border-b border-[#1E293B] pb-1 mb-2">
                  <span className="font-bold text-emerald-300 text-xs flex items-center gap-1.5">
                    <Footprints className="w-3.5 h-3.5 text-emerald-400" />
                    COMMANDER ON FOOT
                  </span>
                  <span className="text-[10px] bg-emerald-950 text-emerald-300 px-1.5 py-0.5 rounded border border-emerald-600 font-bold">
                    ACTIVE
                  </span>
                </div>

                <div className="space-y-1.5 text-xs text-gray-300">
                  <div className="flex justify-between text-[11px]">
                    <span>VITALS:</span>
                    <span className="font-bold text-emerald-400">
                      {Math.round(engine.playerPresence.footCommander.health)} / {engine.playerPresence.footCommander.maxHealth}
                    </span>
                  </div>
                  <div className="w-full bg-gray-800 h-1.5 rounded overflow-hidden">
                    <div
                      className="bg-emerald-500 h-full"
                      style={{ width: `${(engine.playerPresence.footCommander.health / engine.playerPresence.footCommander.maxHealth) * 100}%` }}
                    />
                  </div>

                  <div className="pt-1 text-[10px] text-gray-400 space-y-0.5">
                    <div>WEAPON: <span className="text-cyan-300 font-bold">PLASMA ASSAULT RIFLE</span></div>
                    <div className="text-emerald-400 italic">Disembarked. Click friendly vehicle to board, or building to hide!</div>
                  </div>
                </div>
              </div>
            </div>
          ) : (
            <div className="h-full flex flex-col justify-center items-center text-center text-gray-500">
              <Crosshair className="w-8 h-8 mb-2 text-gray-600 opacity-60" />
              <div className="text-xs text-gray-400 font-bold">TACTICAL SENSOR IDLE</div>
              <div className="text-[10px] text-gray-500 mt-1">Select a unit or building on the field</div>
            </div>
          )}
        </div>

        {/* Right: Build Tabs & Command Action Buttons */}
        <div className="flex-1 bg-[#090E16] border border-[#1F2C3F] rounded p-2 flex flex-col">
          {/* Tab Selector */}
          <div className="flex space-x-2 border-b border-[#1E293B] pb-1.5 mb-2">
            <button
              onClick={() => setActiveTab('buildings')}
              className={`px-3 py-1 rounded text-xs font-bold flex items-center gap-1.5 transition-colors cursor-pointer ${
                activeTab === 'buildings'
                  ? 'bg-cyan-500 text-black shadow-md shadow-cyan-900/40'
                  : 'bg-[#151D28] text-gray-400 hover:text-gray-200'
              }`}
            >
              <Hammer className="w-3.5 h-3.5" />
              BUILDINGS
            </button>

            <button
              onClick={() => setActiveTab('vehicles')}
              className={`px-3 py-1 rounded text-xs font-bold flex items-center gap-1.5 transition-colors cursor-pointer ${
                activeTab === 'vehicles'
                  ? 'bg-cyan-500 text-black shadow-md shadow-cyan-900/40'
                  : 'bg-[#151D28] text-gray-400 hover:text-gray-200'
              }`}
            >
              <Car className="w-3.5 h-3.5" />
              VEHICLES
            </button>

            <button
              onClick={() => setActiveTab('powers')}
              className={`px-3 py-1 rounded text-xs font-bold flex items-center gap-1.5 transition-colors cursor-pointer ${
                activeTab === 'powers'
                  ? 'bg-amber-500 text-black shadow-md shadow-amber-900/40'
                  : 'bg-[#151D28] text-gray-400 hover:text-gray-200'
              }`}
            >
              <Award className="w-3.5 h-3.5" />
              GENERALS POWERS
            </button>
          </div>

          {/* Action Grid */}
          <div className="flex-1 overflow-x-auto overflow-y-hidden">
            <div className="flex space-x-2.5 h-full items-center">
              {activeTab === 'buildings' &&
                factionBuildings.map(bldg => {
                  const canAfford = engine.credits >= bldg.cost;
                  return (
                    <button
                      key={bldg.id}
                      disabled={!canAfford}
                      onClick={() => {
                        engine.startPlacement(bldg);
                        onRefresh();
                      }}
                      className={`h-24 w-28 p-2 rounded border flex flex-col justify-between text-left transition-all shrink-0 cursor-pointer ${
                        canAfford
                          ? 'bg-[#131C29] hover:bg-[#1A2638] border-cyan-500/40 hover:border-cyan-400'
                          : 'bg-[#0E131A] border-gray-800 opacity-50 cursor-not-allowed'
                      }`}
                    >
                      <div className="flex items-center justify-between">
                        {getBuildingIcon(bldg.iconName)}
                        <span className="text-[11px] font-bold text-emerald-400">
                          ${bldg.cost}
                        </span>
                      </div>
                      <div className="text-[11px] font-bold text-gray-200 leading-tight">
                        {bldg.displayName}
                      </div>
                      <div className="text-[9px] text-gray-400 truncate">
                        {bldg.powerProduced > 0 ? `+${bldg.powerProduced} PWR` : bldg.isSuperweapon ? 'SUPERWEAPON' : 'TACTICAL'}
                      </div>
                    </button>
                  );
                })}

              {activeTab === 'vehicles' &&
                factionUnits.map(unit => {
                  const canAfford = engine.credits >= unit.cost;
                  return (
                    <button
                      key={unit.id}
                      disabled={!canAfford}
                      onClick={() => {
                        engine.queueProduction(unit.id);
                        onRefresh();
                      }}
                      className={`h-24 w-28 p-2 rounded border flex flex-col justify-between text-left transition-all shrink-0 cursor-pointer ${
                        canAfford
                          ? 'bg-[#131C29] hover:bg-[#1A2638] border-cyan-500/40 hover:border-cyan-400'
                          : 'bg-[#0E131A] border-gray-800 opacity-50 cursor-not-allowed'
                      }`}
                    >
                      <div className="flex items-center justify-between">
                        <Car className="w-4 h-4 text-cyan-400" />
                        <span className="text-[11px] font-bold text-emerald-400">
                          ${unit.cost}
                        </span>
                      </div>
                      <div className="text-[11px] font-bold text-gray-200 leading-tight">
                        {unit.displayName}
                      </div>
                      <div className="text-[9px] text-gray-400 truncate">
                        DMG: {unit.damage} | {unit.range}m
                      </div>
                    </button>
                  );
                })}

              {activeTab === 'powers' &&
                engine.generalPowers.map(power => {
                  const onCooldown = power.currentCooldown > 0;
                  return (
                    <button
                      key={power.id}
                      disabled={onCooldown}
                      onClick={() => {
                        engine.pendingGeneralPower = power;
                        engine.log(`[TARGET ACQUISITION] Select strike coordinates for ${power.name}.`);
                        onRefresh();
                      }}
                      className={`h-24 w-32 p-2 rounded border flex flex-col justify-between text-left transition-all shrink-0 cursor-pointer ${
                        !onCooldown
                          ? 'bg-[#221708] hover:bg-[#33220A] border-amber-500/60 hover:border-amber-400'
                          : 'bg-[#120F0B] border-gray-800 opacity-60 cursor-not-allowed'
                      }`}
                    >
                      <div className="flex items-center justify-between">
                        {getPowerIcon(power.icon)}
                        <span className="text-[10px] font-bold text-amber-400">
                          {onCooldown ? `${Math.ceil(power.currentCooldown)}s` : 'READY'}
                        </span>
                      </div>
                      <div className="text-[11px] font-bold text-amber-200 leading-tight">
                        {power.name}
                      </div>
                      <div className="text-[9px] text-amber-400/80 truncate">
                        {onCooldown ? 'RECHARGING' : 'STRIKE TARGET'}
                      </div>
                    </button>
                  );
                })}
            </div>
          </div>
        </div>
      </div>
      )}
    </div>
  );
};
