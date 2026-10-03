// Game Types & Definitions for Command & Conquer: Fluoridian Core

export type CncFaction = 'usa' | 'china' | 'gla' | 'armada' | 'cortex' | 'legion';

export type PerspectiveMode = 
  | 'cncGeneralsClassic' 
  | 'firstPersonVisor' 
  | 'tacticalDroneRts' 
  | 'terminalCommandDeck' 
  | 'cncMainMenu';

export type VisorVisionMode = 'standard' | 'nightVision' | 'thermal';

export type UnitCategory = 'infantry' | 'vehicle' | 'aircraft' | 'structure';

export interface UnitDefinition {
  id: string;
  displayName: string;
  faction: CncFaction;
  category: UnitCategory;
  cost: number;
  buildTime: number; // in seconds
  maxHp: number;
  speed: number;
  range: number;
  damage: number;
  reloadTime: number; // in seconds
  quote: string;
  iconName: string;
  description: string;
}

export interface BuildingDefinition {
  id: string;
  displayName: string;
  faction: CncFaction;
  cost: number;
  buildTime: number;
  maxHp: number;
  powerProduced: number;
  powerConsumed: number;
  width: number;
  height: number;
  quote: string;
  iconName: string;
  description: string;
  canProduce?: string[];
  isSuperweapon?: boolean;
}

export interface LiveUnit {
  id: number;
  defId: string;
  name: string;
  faction: CncFaction;
  isEnemy: boolean;
  x: number;
  y: number;
  heading: number; // Radians
  turretHeading: number;
  health: number;
  maxHealth: number;
  speed: number;
  range: number;
  damage: number;
  reloadTime: number;
  reloadCooldown: number;
  isSelected: boolean;
  targetUnitId: number | null;
  targetBuildingId: number | null;
  targetX: number | null;
  targetY: number | null;
  category: UnitCategory;
  kills: number;
}

export interface LiveBuilding {
  id: number;
  defId: string;
  name: string;
  faction: CncFaction;
  isEnemy: boolean;
  x: number;
  y: number;
  width: number;
  height: number;
  health: number;
  maxHealth: number;
  powerProduced: number;
  powerConsumed: number;
  productionQueue: { defId: string; progress: number; duration: number }[];
  isConstructing: boolean;
  constructionProgress: number;
  isSelected: boolean;
  superweaponTimer?: number; // Countdown in seconds
}

export interface Projectile {
  id: number;
  startX: number;
  startY: number;
  targetX: number;
  targetY: number;
  currentX: number;
  currentY: number;
  speed: number;
  damage: number;
  isEnemy: boolean;
  type: 'cannon' | 'laser' | 'missile' | 'particle' | 'bullet';
  progress: number; // 0 to 1
}

export interface VisualFx {
  id: number;
  x: number;
  y: number;
  type: 'explosion' | 'muzzle' | 'nuke' | 'scud' | 'sparks' | 'ionBeam';
  duration: number; // seconds
  elapsed: number;
  radius: number;
  color?: string;
}

export interface MetalResourceSpot {
  id: number;
  x: number;
  y: number;
  amount: number;
  maxAmount: number;
  depleted: boolean;
}

export interface GeneralPower {
  id: string;
  name: string;
  costXp: number;
  cooldown: number; // seconds
  currentCooldown: number;
  icon: string;
  description: string;
}

export interface TelemetryData {
  fps: number;
  frameTimeMs: number;
  vramUsageMb: number;
  drawCalls: number;
  activeEntities: number;
}
