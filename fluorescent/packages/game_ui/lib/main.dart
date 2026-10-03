import 'dart:async';
import 'dart:math' as math;
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import 'fluorescent/accessibility_system.dart';
import 'fluorescent/battle_visor.dart';
import 'fluorescent/dynamic_reticle.dart';
import 'fluorescent/game_profiler.dart';
import 'fluorescent/holographic_radar.dart';
import 'fluorescent/narrative_deck.dart';
import 'rts_engine/game_world.dart';
import 'rts_engine/rts_battlefield_view.dart';
import 'rts_engine/first_person_combat_view.dart';
import 'cnc/cnc_game_state.dart';
import 'cnc/cnc_command_bar.dart';
import 'cnc/cnc_battlefield.dart';
import 'cnc/cnc_main_menu.dart';
import 'fluoropod/bridge.dart';

void main() {
  WidgetsFlutterBinding.ensureInitialized();
  runApp(const CommandAndConquerApp());
}

class CommandAndConquerApp extends StatelessWidget {
  final PerspectiveMode initialMode;

  const CommandAndConquerApp({super.key, this.initialMode = PerspectiveMode.cncGeneralsClassic});

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'Command & Conquer Generals: Fluoridian Core',
      debugShowCheckedModeBanner: false,
      theme: ThemeData.dark().copyWith(
        scaffoldBackgroundColor: const Color(0xFF090D13),
        colorScheme: const ColorScheme.dark(
          primary: Color(0xFF00E5FF),
          secondary: Color(0xFF00FF9D),
          surface: Color(0xFF101721),
        ),
      ),
      home: GameWorldScreen(initialMode: initialMode),
    );
  }
}

enum PerspectiveMode { firstPersonVisor, tacticalDroneRts, terminalCommandDeck, cncGeneralsClassic, cncMainMenu }

class GameWorldScreen extends StatefulWidget {
  final PerspectiveMode initialMode;

  const GameWorldScreen({super.key, this.initialMode = PerspectiveMode.cncGeneralsClassic});

  @override
  State<GameWorldScreen> createState() => _GameWorldScreenState();
}

class _GameWorldScreenState extends State<GameWorldScreen> {
  // Perspective: Default to authentic C&C Generals Main Menu or passed initialMode
  late PerspectiveMode _mode;

  // Live RTS & First-Person Game World
  final RtsGameWorld _rtsWorld = RtsGameWorld();

  // Authentic C&C Generals Game State
  final CncGameState _cncState = CncGameState();

  // Player state in FP
  double _health = 100.0;
  double _shield = 85.0;

  // Fluorescent Visor, Reticle & Radar State
  VisorVisionMode _visionMode = VisorVisionMode.standard;
  bool _targetLocked = false;
  double _ballisticLead = 0.0;
  double _radarSweep = 0.0;
  bool _showIntelDeck = false;

  // Telemetry & Profiler State
  double _fps = 60.0;
  double _frameTimeMs = 16.4;
  int _vramMb = 1840;
  int _drawCalls = 412;

  // Accessibility System
  final AccessibilityConfig _accessibilityConfig = AccessibilityConfig();

  // Dynamic Radar Blips mapped from live RTS units
  List<Offset> get _radarEnemies {
    final playerPos = _rtsWorld.primarySelectedUnit?.position ?? const Offset(380, 480);
    return _rtsWorld.units
        .where((u) => u.isEnemy && !u.isDestroyed)
        .map((u) {
          final delta = u.position - playerPos;
          return Offset((delta.dx / 400.0).clamp(-1.0, 1.0), (delta.dy / 400.0).clamp(-1.0, 1.0));
        })
        .toList();
  }

  List<Offset> get _radarFriendlies {
    final playerPos = _rtsWorld.primarySelectedUnit?.position ?? const Offset(380, 480);
    return _rtsWorld.units
        .where((u) => !u.isEnemy && !u.isDestroyed)
        .map((u) {
          final delta = u.position - playerPos;
          return Offset((delta.dx / 400.0).clamp(-1.0, 1.0), (delta.dy / 400.0).clamp(-1.0, 1.0));
        })
        .toList();
  }

  // Economy & Resources
  double _aetherCores = 420.0;
  double _naniteAlloy = 850.0;
  double _powerGridLoad = 68.0; // percent

  // Weather simulation (synced with WeatherManager logic)
  double _timeOfDay = 0.35; // 0..1 (0.25=dawn, 0.5=noon, 0.75=dusk)
  double _weatherPrecip = 0.4;
  double _windSpeed = 14.5; // km/h
  String _weatherState = 'Ion Mist & Acid Rain';
  bool _rainActive = true;

  final List<String> _eventLog = [
    '[SYS] Vulkan Fluorite Core synced.',
    '[WEATHER] Atmospheric ion disturbance detected.',
    '[HARVESTER 01] Depositing 45 Aether Crystalline Cores.',
    '[TERMINAL] Welcome, Commander. Boots-on-the-ground ready.',
  ];

  Timer? _gameLoopTimer;
  StreamSubscription? _telemetrySub;

  @override
  void initState() {
    super.initState();
    _mode = widget.initialMode;
    _accessibilityConfig.showSubtitle('TACTICAL AI', 'Sanctum defense grid online. All sensor feeds nominal.');
    _rtsWorld.onLogMessage = (msg) => _addLog(msg);
    _rtsWorld.onResourcesEarned = (cores) => setState(() => _aetherCores += cores);

    _telemetrySub = FluoriteBridge.instance.telemetryService.stream.listen((packet) {
      if (mounted) {
        setState(() {
          _drawCalls = (packet.frameId % 500) + 120;
        });
      }
    });

    _gameLoopTimer = Timer.periodic(const Duration(milliseconds: 50), (timer) {
      setState(() {
        // Step live RTS world physics & AI at 20 ticks/sec
        _rtsWorld.tick(0.05);
        _cncState.tick(0.05);

        // Update player health & shield from primary selected unit if alive
        final selectedUnit = _rtsWorld.primarySelectedUnit;
        if (selectedUnit != null) {
          _health = (selectedUnit.health / selectedUnit.maxHealth) * 100.0;
        }

        // Advance time of day slowly
        _timeOfDay = (_timeOfDay + 0.0003) % 1.0;
        _radarSweep = (_radarSweep + 0.06) % (2 * math.pi);
        if (_targetLocked) {
          _ballisticLead = math.sin(_radarSweep * 2) * 0.4;
        } else {
          _ballisticLead = 0.0;
        }
        _fps = 59.5 + math.sin(_timeOfDay * 100) * 0.8;
        _frameTimeMs = 1000.0 / _fps;
        if (_rainActive) {
          _aetherCores += 0.15; // Rain boosts crystalline harvesting
        }
      });
    });
  }

  @override
  void dispose() {
    _telemetrySub?.cancel();
    _gameLoopTimer?.cancel();
    _accessibilityConfig.dispose();
    super.dispose();
  }

  void _addLog(String msg) {
    setState(() {
      _eventLog.insert(0, msg);
      if (_eventLog.length > 20) _eventLog.removeLast();
    });
  }

  // C&C Generals Active Faction & Production
  String _activeFaction = 'USA'; // 'USA', 'CHINA', 'GLA'

  void _triggerHarvest() {
    setState(() {
      _aetherCores += 50;
      _naniteAlloy += 30;
      _addLog('[ACTION] Harvesters routed to seismic crystal fissure.');
    });
  }

  void _assembleUnit(String unitName, double cost, [String quote = 'Unit ready for action.']) {
    if (_aetherCores >= cost) {
      setState(() {
        _aetherCores -= cost;
        _rtsWorld.queueUnitProduction(unitName);
        _addLog('[SAGE $_activeFaction] $unitName queued in War Factory! "$quote"');
        _accessibilityConfig.showSubtitle(unitName.toUpperCase(), quote);
      });
    } else {
      _addLog('[ALERT] Insufficient Aether Cores for $unitName! ($cost Cores required)');
    }
  }

  bool _hasActiveGame = true;

  @override
  Widget build(BuildContext context) {
    if (_mode == PerspectiveMode.cncMainMenu) {
      return CncMainMenuScreen(
        hasActiveGame: _hasActiveGame,
        onResumeGame: () {
          setState(() {
            _mode = PerspectiveMode.cncGeneralsClassic;
          });
        },
        onStartGame: (faction, credits) {
          setState(() {
            _cncState.playerFaction = faction;
            _cncState.credits = math.max(_cncState.credits, credits);
            // Only initialize base if empty, never restart an ongoing game
            if (_cncState.buildings.isEmpty) {
              _cncState.initStartingBase();
            }
            _hasActiveGame = true;
            _mode = PerspectiveMode.cncGeneralsClassic;
          });
        },
      );
    }

    if (_mode == PerspectiveMode.firstPersonVisor) {
      return Scaffold(
        backgroundColor: Colors.black,
        body: CallbackShortcuts(
          bindings: <ShortcutActivator, VoidCallback>{
            const SingleActivator(LogicalKeyboardKey.keyV): () {
              setState(() {
                _mode = PerspectiveMode.cncGeneralsClassic;
                _addLog('[PERSPECTIVE] Returned to C&C Generals Battlefield');
              });
            },
          },
          child: Focus(
            autofocus: true,
            child: FirstPersonCombatView(
              cncState: _cncState,
              onExitToRts: () {
                setState(() {
                  _mode = PerspectiveMode.cncGeneralsClassic;
                  _addLog('[PERSPECTIVE] Returned to C&C Generals Battlefield');
                });
              },
            ),
          ),
        ),
      );
    }

    if (_mode == PerspectiveMode.cncGeneralsClassic) {
      return Scaffold(
        backgroundColor: const Color(0xFF0D1219),
        body: CallbackShortcuts(
          bindings: <ShortcutActivator, VoidCallback>{
            const SingleActivator(LogicalKeyboardKey.keyV): () {
              setState(() {
                _mode = PerspectiveMode.firstPersonVisor;
                _addLog('[PERSPECTIVE] Entered 3D FPS Cockpit');
              });
            },
          },
          child: Focus(
            autofocus: true,
            child: Column(
              children: [
                // Top Bar: Menu Button, Faction Status, Time
                Container(
                  height: 38,
                  padding: const EdgeInsets.symmetric(horizontal: 16),
                  color: const Color(0xFF070B10),
                  child: Row(
                    children: [
                      ElevatedButton.icon(
                        style: ElevatedButton.styleFrom(
                          backgroundColor: const Color(0xFF1E2B3A),
                          foregroundColor: Colors.white,
                          padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 4),
                        ),
                        onPressed: () => setState(() => _mode = PerspectiveMode.cncMainMenu),
                        icon: const Icon(Icons.menu, size: 14),
                        label: const Text('MAIN MENU', style: TextStyle(fontSize: 10, fontWeight: FontWeight.bold)),
                      ),
                      const SizedBox(width: 12),
                      ElevatedButton.icon(
                        style: ElevatedButton.styleFrom(
                          backgroundColor: const Color(0xFF00E5FF),
                          foregroundColor: Colors.black,
                          padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 6),
                        ),
                        onPressed: () => setState(() => _mode = PerspectiveMode.firstPersonVisor),
                        icon: const Icon(Icons.videogame_asset, size: 16, color: Colors.black),
                        label: const Text('FPS MODE / 3D COCKPIT (V)', style: TextStyle(fontSize: 11, fontWeight: FontWeight.w900, letterSpacing: 0.8)),
                      ),
                      const SizedBox(width: 16),
                      Container(
                        padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
                        decoration: BoxDecoration(
                          color: const Color(0xFF132230),
                          borderRadius: BorderRadius.circular(4),
                          border: Border.all(color: const Color(0xFF00FF9D).withValues(alpha: 0.6)),
                        ),
                        child: Row(
                          children: [
                            const Icon(Icons.speed, color: Color(0xFF00FF9D), size: 13),
                            const SizedBox(width: 4),
                            Text(
                              'FPS: ${_fps.toStringAsFixed(1)} | VULKAN PBR',
                              style: const TextStyle(color: Color(0xFF00FF9D), fontSize: 10, fontWeight: FontWeight.bold, fontFamily: 'monospace'),
                            ),
                          ],
                        ),
                      ),
                      const Spacer(),
                      Text(
                        'FACTION: ${_cncState.playerFaction.name.toUpperCase()} | MAP: PURPLE SANCTUM',
                        style: const TextStyle(color: Colors.white70, fontSize: 11, fontFamily: 'monospace', fontWeight: FontWeight.bold),
                      ),
                    ],
                  ),
                ),

                // Battlefield View
                Expanded(
                  child: CncBattlefieldView(
                    state: _cncState,
                    onStateChanged: () => setState(() {}),
                  ),
                ),

                // Authentic Command & Conquer Generals Command Bar
                CncCommandBar(
                  state: _cncState,
                  onStateChanged: () => setState(() {}),
                ),
              ],
            ),
          ),
        ),
      );
    }

    return Scaffold(
      body: CallbackShortcuts(
        bindings: <ShortcutActivator, VoidCallback>{
          const SingleActivator(LogicalKeyboardKey.keyV): () {
            setState(() {
              _mode = _mode == PerspectiveMode.firstPersonVisor
                  ? PerspectiveMode.cncGeneralsClassic
                  : PerspectiveMode.firstPersonVisor;
              _addLog('[PERSPECTIVE] Switched to: ${_mode.name}');
            });
          },
          const SingleActivator(LogicalKeyboardKey.keyT): () {
            setState(() {
              _targetLocked = !_targetLocked;
              _addLog(_targetLocked ? '[TARGET] Hostile lock engaged!' : '[TARGET] Lock disengaged.');
            });
          },
          const SingleActivator(LogicalKeyboardKey.keyN): () {
            setState(() {
              _visionMode = _visionMode == VisorVisionMode.standard
                  ? VisorVisionMode.nightVision
                  : _visionMode == VisorVisionMode.nightVision
                      ? VisorVisionMode.thermal
                      : VisorVisionMode.standard;
              _addLog('[VISOR] Sensor mode: ${_visionMode.name.toUpperCase()}');
            });
          },
          const SingleActivator(LogicalKeyboardKey.keyI): () {
            setState(() {
              _showIntelDeck = !_showIntelDeck;
              _addLog('[INTEL] Directive log ${_showIntelDeck ? 'opened' : 'closed'}');
            });
          },
          const SingleActivator(LogicalKeyboardKey.keyH): () {
            _accessibilityConfig.toggleHighContrast();
            _addLog('[A11Y] High contrast toggled: ${_accessibilityConfig.highContrastMode}');
          },
        },
        child: Focus(
          autofocus: true,
          child: Stack(
            children: [
              // 1. World View (First-Person Visor OR Tactical RTS Drone OR Foundry Deck)
              Positioned.fill(
                child: _mode == PerspectiveMode.firstPersonVisor
                    ? _buildFirstPersonViewport()
                    : _mode == PerspectiveMode.tacticalDroneRts
                        ? _buildTacticalDroneRtsView()
                        : _buildFoundryDeckView(),
              ),

              // 2. Weather & Atmospheric Effects Overlay
              if (_rainActive) Positioned.fill(child: _buildRainFxOverlay()),

              // 3. Top Command Bar (Resource C&C Ribbon)
              Positioned(
                top: 0,
                left: 0,
                right: 0,
                child: _buildTopResourceRibbon(),
              ),

              // 4. Perspective Switcher & Tactical Dock
              Positioned(
                bottom: 24,
                left: 24,
                right: 24,
                child: _buildBottomTacticalBar(),
              ),

              // 5. Tactical Log / Combat Feed (Left side)
              Positioned(
                top: 100,
                left: 20,
                width: 320,
                height: 180,
                child: _buildCombatLog(),
              ),

              // 6. Fluorescent Real-time Game Profiler HUD (Top Right)
              Positioned(
                top: 12,
                right: 24,
                child: GameProfilerHud(
                  fps: _fps,
                  frameTimeMs: _frameTimeMs,
                  vramUsageMb: _vramMb,
                  drawCalls: _drawCalls,
                  onShaderReload: () {
                    _addLog('[ENGINE] Shaders reloaded: Vulkan 1.3 SPIR-V pipeline cache hot.');
                  },
                ),
              ),

              // 7. Mission Intel / Narrative Deck Overlay (Collapsible)
              if (_showIntelDeck)
                Positioned(
                  top: 100,
                  right: 24,
                  child: NarrativeDeckPanel(
                    activeDirective: 'Eliminate Iron Vanguard siege scouts and secure Aether crystal deposit at sector 7.',
                    codexLogs: _eventLog.take(4).toList(),
                  ),
                ),

              // 8. Accessibility Subtitle Presenter (Lower Center)
              Positioned(
                bottom: 96,
                left: 24,
                right: 24,
                child: Center(
                  child: SubtitlePresenter(config: _accessibilityConfig),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }

  // --- VIEWPORT: FIRST-PERSON VISOR & COMBAT (3D LIVE SIMULATION) ---
  Widget _buildFirstPersonViewport() {
    return Container(
      color: Colors.black,
      child: Stack(
        fit: StackFit.expand,
        alignment: Alignment.center,
        children: [
          // 1. Live 3D Perspective Ground, Enemy Tanks & First-Person Tank Cockpit
          FirstPersonCombatView(
            cncState: _cncState,
            world: _rtsWorld,
            onExitToRts: () {
              setState(() {
                _mode = PerspectiveMode.cncGeneralsClassic;
                _addLog('[PERSPECTIVE] Returned to C&C Generals Battlefield');
              });
            },
          ),

          // 2. Fluorescent Battle Visor Glass & Vision Mode Filter (Night/Thermal)
          BattleVisorOverlay(visionMode: _visionMode),

          // 3. Fluorescent Dynamic Targeting Reticle & Ballistic Lead
          DynamicReticle(
            isTargetLocked: _targetLocked,
            ballisticLeadOffset: _ballisticLead,
          ),

          // 4. Fluorescent 360° Holographic Tactical Radar
          Positioned(
            bottom: 110,
            right: 30,
            child: HolographicRadar(
              enemyBlips: _radarEnemies,
              friendlyBlips: _radarFriendlies,
              sweepAngle: _radarSweep,
            ),
          ),
        ],
      ),
    );
  }

  // --- VIEWPORT: TACTICAL DRONE RTS (LIVE INTERACTIVE BATTLEFIELD) ---
  Widget _buildTacticalDroneRtsView() {
    return Container(
      color: const Color(0xFF080C14),
      child: Stack(
        fit: StackFit.expand,
        children: [
          // 1. Live RTS Battlefield: Buildings, Harvesters, Units, Ballistics & Selection
          RtsBattlefieldView(
            world: _rtsWorld,
            onSelectionChanged: () => setState(() {}),
          ),

          // 2. Drone Tether Telemetry HUD
          Positioned(
            top: 90,
            right: 30,
            child: Container(
              padding: const EdgeInsets.all(12),
              decoration: BoxDecoration(
                color: Colors.black.withValues(alpha: 0.8),
                border: Border.all(color: const Color(0xFF00FF9D), width: 1.5),
                borderRadius: BorderRadius.circular(8),
                boxShadow: const [BoxShadow(color: Colors.black87, blurRadius: 10)],
              ),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  const Text('DRONE TETHER: ORBITAL ALTITUDE 450M',
                      style: TextStyle(fontFamily: 'monospace', color: Color(0xFF00FF9D), fontSize: 11, fontWeight: FontWeight.bold)),
                  const SizedBox(height: 4),
                  Text('GRID SECTOR: 07-SANCTUM | BASE DEFENSE ACTIVE',
                      style: TextStyle(fontFamily: 'monospace', color: Colors.cyan.shade200, fontSize: 11)),
                  const SizedBox(height: 8),
                  Text(
                    'UNITS: ${_rtsWorld.units.where((u) => !u.isEnemy && !u.isDestroyed).length} FRIENDLY / ${_rtsWorld.units.where((u) => u.isEnemy && !u.isDestroyed).length} ENEMY',
                    style: const TextStyle(fontFamily: 'monospace', color: Colors.white70, fontSize: 10),
                  ),
                  const SizedBox(height: 10),
                  ElevatedButton.icon(
                    style: ElevatedButton.styleFrom(
                      backgroundColor: const Color(0xFF0D324D),
                      foregroundColor: const Color(0xFF00E5FF),
                    ),
                    onPressed: () {
                      setState(() {
                        final newId = 100 + _rtsWorld.buildings.length;
                        final rx = 250.0 + math.Random().nextInt(300);
                        final ry = 220.0 + math.Random().nextInt(250);
                        _rtsWorld.buildings.add(
                          RtsBuilding(
                            id: newId,
                            name: 'Gauss Battery',
                            faction: _activeFaction,
                            position: Offset(rx, ry),
                            size: const Size(55, 55),
                            health: 700.0,
                            maxHealth: 700.0,
                            isEnemy: false,
                          ),
                        );
                        _addLog('[BUILD] Deployed Gauss Battery from RTS drone view.');
                      });
                    },
                    icon: const Icon(Icons.add_location_alt, size: 16),
                    label: const Text('DEPLOY DEFENSE TURRET'),
                  ),
                ],
              ),
            ),
          ),
        ],
      ),
    );
  }

  // --- VIEWPORT: AUTOMATED FOUNDRY & CORE ASSEMBLY ---
  Widget _buildFoundryDeckView() {
    return Container(
      color: Colors.black,
      child: Stack(
        fit: StackFit.expand,
        children: [
          Image.asset(
            'assets/images/automated_foundry_magitech_crafting.png',
            fit: BoxFit.cover,
            alignment: Alignment.center,
          ),
          Positioned(
            top: 100,
            right: 40,
            child: Container(
              padding: const EdgeInsets.all(16),
              decoration: BoxDecoration(
                color: Colors.black87,
                border: Border.all(color: Colors.amberAccent, width: 1.5),
                borderRadius: BorderRadius.circular(10),
              ),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  const Text('AUTOMATED CORE FOUNDRY',
                      style: TextStyle(fontWeight: FontWeight.bold, color: Colors.amberAccent, fontSize: 13, fontFamily: 'monospace')),
                  const SizedBox(height: 6),
                  const Text('NANITE ROBOT ASSEMBLY: STANDBY',
                      style: TextStyle(color: Colors.white70, fontSize: 11, fontFamily: 'monospace')),
                  const SizedBox(height: 12),
                  ElevatedButton.icon(
                    style: ElevatedButton.styleFrom(
                      backgroundColor: Colors.amber.shade900,
                      foregroundColor: Colors.white,
                    ),
                    onPressed: () => _assembleUnit('Heavy Siege Automaton', 150),
                    icon: const Icon(Icons.precision_manufacturing, size: 16),
                    label: const Text('FORGE SIEGE AUTOMATON (150 CORES)'),
                  ),
                ],
              ),
            ),
          ),
        ],
      ),
    );
  }

  // --- WEATHER OVERLAY ---
  Widget _buildRainFxOverlay() {
    return IgnorePointer(
      child: CustomPaint(
        size: Size.infinite,
        painter: RainAtmospherePainter(precip: _weatherPrecip, windSpeed: _windSpeed),
      ),
    );
  }

  // --- TOP RESOURCE RIBBON (C&C Style) ---
  Widget _buildTopResourceRibbon() {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 24, vertical: 12),
      decoration: BoxDecoration(
        color: const Color(0xE60A101A),
        border: Border(bottom: BorderSide(color: const Color(0xFF00E5FF).withValues(alpha: 0.3))),
      ),
      child: SafeArea(
        bottom: false,
        child: SingleChildScrollView(
          scrollDirection: Axis.horizontal,
          child: Row(
            children: [
              // Base Title & Level
              Row(
                children: [
                  const Icon(Icons.shield, color: Color(0xFF00E5FF), size: 24),
                  const SizedBox(width: 8),
                  Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: const [
                      Text('SANCTUM OUTPOST',
                          style: TextStyle(fontWeight: FontWeight.w900, letterSpacing: 1.5, fontSize: 13)),
                      Text('COMMANDER DECK 01',
                          style: TextStyle(fontSize: 10, color: Colors.white54, fontFamily: 'monospace')),
                    ],
                  ),
                ],
              ),
              const SizedBox(width: 32),

            // Resource: Aether Cores
            _buildResourceBadge(
              icon: Icons.diamond_outlined,
              label: 'AETHER CORES',
              value: _aetherCores.toStringAsFixed(0),
              color: const Color(0xFF00E5FF),
            ),
            const SizedBox(width: 20),

            // Resource: Nanite Alloy
            _buildResourceBadge(
              icon: Icons.precision_manufacturing,
              label: 'NANITE ALLOY',
              value: _naniteAlloy.toStringAsFixed(0),
              color: const Color(0xFF00FF9D),
            ),
            const SizedBox(width: 20),

            // Resource: Power Grid
            _buildResourceBadge(
              icon: Icons.bolt,
              label: 'POWER GRID',
              value: '${_powerGridLoad.toInt()}%',
              color: const Color(0xFFFFB300),
            ),
            const SizedBox(width: 20),

            // Weather Pill
            Container(
              padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
              decoration: BoxDecoration(
                color: Colors.white.withValues(alpha: 0.06),
                borderRadius: BorderRadius.circular(6),
                border: Border.all(color: Colors.white24),
              ),
              child: Row(
                children: [
                  Icon(_rainActive ? Icons.water_drop : Icons.wb_sunny, color: Colors.cyanAccent, size: 16),
                  const SizedBox(width: 6),
                  Text(
                    _weatherState,
                    style: const TextStyle(fontSize: 11, fontFamily: 'monospace', color: Colors.white70),
                  ),
                ],
              ),
            ),
          ],
        ),
      ),
    ),
  );
}

  Widget _buildResourceBadge({
    required IconData icon,
    required String label,
    required String value,
    required Color color,
  }) {
    return Row(
      children: [
        Icon(icon, color: color, size: 18),
        const SizedBox(width: 6),
        Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(label, style: const TextStyle(fontSize: 9, color: Colors.white54, letterSpacing: 0.8)),
            Text(value, style: TextStyle(fontSize: 13, fontWeight: FontWeight.bold, color: color, fontFamily: 'monospace')),
          ],
        ),
      ],
    );
  }

  // --- BOTTOM TACTICAL BAR ---
  Widget _buildBottomTacticalBar() {
    return Container(
      padding: const EdgeInsets.all(12),
      decoration: BoxDecoration(
        color: const Color(0xEE0E1624),
        borderRadius: BorderRadius.circular(12),
        border: Border.all(color: const Color(0xFF00E5FF).withValues(alpha: 0.4)),
        boxShadow: const [BoxShadow(color: Colors.black54, blurRadius: 20)],
      ),
      child: SingleChildScrollView(
        scrollDirection: Axis.horizontal,
        child: Row(
          children: [
            // Perspective Buttons
            ToggleButtons(
              isSelected: [
                _mode == PerspectiveMode.firstPersonVisor,
                _mode == PerspectiveMode.tacticalDroneRts,
                _mode == PerspectiveMode.terminalCommandDeck,
              ],
              onPressed: (index) {
                setState(() {
                  _mode = index == 0
                      ? PerspectiveMode.firstPersonVisor
                      : index == 1
                          ? PerspectiveMode.tacticalDroneRts
                          : PerspectiveMode.terminalCommandDeck;
                  _addLog('[PERSPECTIVE] Tether switched to: ${_mode.name}');
                });
              },
              borderRadius: BorderRadius.circular(8),
              selectedColor: Colors.black,
              fillColor: const Color(0xFF00E5FF),
              color: Colors.white70,
              children: const [
                Padding(
                  padding: EdgeInsets.symmetric(horizontal: 14),
                  child: Row(
                    children: [
                      Icon(Icons.visibility, size: 16),
                      SizedBox(width: 6),
                      Text('1ST PERSON (V)', style: TextStyle(fontWeight: FontWeight.bold, fontSize: 12)),
                    ],
                  ),
                ),
                Padding(
                  padding: EdgeInsets.symmetric(horizontal: 14),
                  child: Row(
                    children: [
                      Icon(Icons.map, size: 16),
                      SizedBox(width: 6),
                      Text('RTS DRONE', style: TextStyle(fontWeight: FontWeight.bold, fontSize: 12)),
                    ],
                  ),
                ),
                Padding(
                  padding: EdgeInsets.symmetric(horizontal: 14),
                  child: Row(
                    children: [
                      Icon(Icons.precision_manufacturing, size: 16),
                      SizedBox(width: 6),
                      Text('FOUNDRY DECK', style: TextStyle(fontWeight: FontWeight.bold, fontSize: 12)),
                    ],
                  ),
                ),
              ],
            ),
            const SizedBox(width: 14),

            // Authentic C&C Generals Skirmish Button
            ElevatedButton.icon(
              style: ElevatedButton.styleFrom(
                backgroundColor: const Color(0xFF00A36C),
                foregroundColor: Colors.white,
              ),
              onPressed: () {
                setState(() {
                  _mode = PerspectiveMode.cncGeneralsClassic;
                  _addLog('[MODE] Switched to: Classic C&C Generals Skirmish');
                });
              },
              icon: const Icon(Icons.military_tech, size: 16),
              label: const Text('CLASSIC C&C GENERALS', style: TextStyle(fontWeight: FontWeight.bold, fontSize: 12)),
            ),
            const SizedBox(width: 8),

            // SAGE Main Menu Button
            ElevatedButton.icon(
              style: ElevatedButton.styleFrom(
                backgroundColor: const Color(0xFF1E2838),
                foregroundColor: Colors.cyanAccent,
              ),
              onPressed: () {
                setState(() => _mode = PerspectiveMode.cncMainMenu);
              },
              icon: const Icon(Icons.menu, size: 16),
              label: const Text('MAIN MENU', style: TextStyle(fontWeight: FontWeight.bold, fontSize: 12)),
            ),
            const SizedBox(width: 16),

            // Visor Mode Cycle Button
            ElevatedButton.icon(
              style: ElevatedButton.styleFrom(
                backgroundColor: _visionMode == VisorVisionMode.standard
                    ? const Color(0xFF1E2838)
                    : _visionMode == VisorVisionMode.nightVision
                        ? const Color(0xFF00381B)
                        : const Color(0xFF381500),
                foregroundColor: Colors.white,
              ),
              onPressed: () {
                setState(() {
                  _visionMode = _visionMode == VisorVisionMode.standard
                      ? VisorVisionMode.nightVision
                      : _visionMode == VisorVisionMode.nightVision
                          ? VisorVisionMode.thermal
                          : VisorVisionMode.standard;
                  _addLog('[VISOR] Sensor mode: ${_visionMode.name.toUpperCase()}');
                });
              },
              icon: const Icon(Icons.remove_red_eye_outlined, size: 16),
              label: Text('VISOR: ${_visionMode.name.toUpperCase()} (N)', style: const TextStyle(fontSize: 12)),
            ),
            const SizedBox(width: 12),

            // Target Lock Button
            ElevatedButton.icon(
              style: ElevatedButton.styleFrom(
                backgroundColor: _targetLocked ? const Color(0xFF7A1B1B) : const Color(0xFF1E2838),
                foregroundColor: Colors.white,
              ),
              onPressed: () {
                setState(() {
                  _targetLocked = !_targetLocked;
                  _addLog(_targetLocked ? '[TARGET] Hostile lock engaged!' : '[TARGET] Lock disengaged.');
                });
              },
              icon: Icon(_targetLocked ? Icons.gps_fixed : Icons.gps_not_fixed, size: 16),
              label: Text(_targetLocked ? 'LOCK ENGAGED (T)' : 'TARGET LOCK (T)', style: const TextStyle(fontSize: 12)),
            ),
            const SizedBox(width: 12),

            // Intel Deck Toggle Button
            ElevatedButton.icon(
              style: ElevatedButton.styleFrom(
                backgroundColor: _showIntelDeck ? const Color(0xFF0F3E57) : const Color(0xFF1E2838),
                foregroundColor: Colors.white,
              ),
              onPressed: () {
                setState(() {
                  _showIntelDeck = !_showIntelDeck;
                  _addLog('[INTEL] Directive log ${_showIntelDeck ? 'opened' : 'closed'}');
                });
              },
              icon: const Icon(Icons.assignment_outlined, size: 16),
              label: Text('INTEL CODEX (I)', style: const TextStyle(fontSize: 12)),
            ),
            const SizedBox(width: 12),

            // Accessibility High Contrast Toggle
            IconButton(
              icon: Icon(
                _accessibilityConfig.highContrastMode ? Icons.contrast : Icons.contrast_outlined,
                color: const Color(0xFF00FF9D),
                size: 18,
              ),
              tooltip: 'Toggle High Contrast (H)',
              onPressed: () {
                _accessibilityConfig.toggleHighContrast();
                _addLog('[A11Y] High contrast: ${_accessibilityConfig.highContrastMode}');
              },
            ),
            const SizedBox(width: 8),

            // Weather Control Toggle
            ElevatedButton.icon(
              style: ElevatedButton.styleFrom(
                backgroundColor: _rainActive ? const Color(0xFF1E3A5F) : const Color(0xFF222B38),
                foregroundColor: Colors.white,
              ),
              onPressed: () {
                setState(() {
                  _rainActive = !_rainActive;
                  _weatherState = _rainActive ? 'Ion Mist & Storm' : 'Clear Stratosphere';
                  if (FluoriteBridge.instance.isAvailable) {
                    FluoriteBridge.instance.setWeather(
                      weatherType: _rainActive ? FluoriteWeatherType.ionStorm.value : FluoriteWeatherType.clear.value,
                      intensity: _rainActive ? _weatherPrecip : 0.0,
                      windSpeed: _rainActive ? _windSpeed : 0.0,
                    );
                  }
                  _addLog('[WEATHER] Storm generator toggled: ${_rainActive ? 'ACTIVE (IonStorm)' : 'OFF (Clear)'}');
                });
              },
              icon: Icon(_rainActive ? Icons.thunderstorm : Icons.wb_sunny_outlined, size: 16),
              label: Text(_rainActive ? 'STORM: ACTIVE' : 'WEATHER: CLEAR', style: const TextStyle(fontSize: 12)),
            ),
            const SizedBox(width: 12),

            // Action: Harvest
            ElevatedButton.icon(
              style: ElevatedButton.styleFrom(
                backgroundColor: const Color(0xFF00B0FF),
                foregroundColor: Colors.black,
              ),
              onPressed: _triggerHarvest,
              icon: const Icon(Icons.flash_on, size: 16),
              label: const Text('HARVEST ENERGY', style: TextStyle(fontWeight: FontWeight.bold, fontSize: 12)),
            ),
            const SizedBox(width: 12),

            // C&C Generals Faction Doctrine Selector
            ElevatedButton.icon(
              style: ElevatedButton.styleFrom(
                backgroundColor: _activeFaction == 'USA'
                    ? const Color(0xFF0F3E6D)
                    : _activeFaction == 'CHINA'
                        ? const Color(0xFF6D1B1B)
                        : const Color(0xFF435919),
                foregroundColor: Colors.white,
              ),
              onPressed: () {
                setState(() {
                  _activeFaction = _activeFaction == 'USA'
                      ? 'CHINA'
                      : _activeFaction == 'CHINA'
                          ? 'GLA'
                          : 'USA';
                  _addLog('[FACTION] Command doctrine switched to: $_activeFaction');
                });
              },
              icon: const Icon(Icons.flag, size: 16),
              label: Text('FACTION: $_activeFaction', style: const TextStyle(fontWeight: FontWeight.bold, fontSize: 12)),
            ),
            const SizedBox(width: 12),

            // SAGE Faction Unit Production
            if (_activeFaction == 'USA') ...[
              ElevatedButton.icon(
                style: ElevatedButton.styleFrom(
                  backgroundColor: const Color(0xFF00E5FF),
                  foregroundColor: Colors.black,
                ),
                onPressed: () => _assembleUnit('Crusader Tank', 90, 'Armored and ready.'),
                icon: const Icon(Icons.shield, size: 16),
                label: const Text('CRUSADER (90c)', style: TextStyle(fontWeight: FontWeight.bold, fontSize: 12)),
              ),
              const SizedBox(width: 8),
              ElevatedButton.icon(
                style: ElevatedButton.styleFrom(
                  backgroundColor: const Color(0xFF00B0FF),
                  foregroundColor: Colors.black,
                ),
                onPressed: () => _assembleUnit('Humvee TOW', 70, "Let's take her for a spin!"),
                icon: const Icon(Icons.directions_car, size: 16),
                label: const Text('HUMVEE (70c)', style: TextStyle(fontWeight: FontWeight.bold, fontSize: 12)),
              ),
            ] else if (_activeFaction == 'CHINA') ...[
              ElevatedButton.icon(
                style: ElevatedButton.styleFrom(
                  backgroundColor: const Color(0xFFFF5252),
                  foregroundColor: Colors.white,
                ),
                onPressed: () => _assembleUnit('Overlord Tank', 200, 'This is the Overlord tank.'),
                icon: const Icon(Icons.military_tech, size: 16),
                label: const Text('OVERLORD (200c)', style: TextStyle(fontWeight: FontWeight.bold, fontSize: 12)),
              ),
              const SizedBox(width: 8),
              ElevatedButton.icon(
                style: ElevatedButton.styleFrom(
                  backgroundColor: const Color(0xFFFF7043),
                  foregroundColor: Colors.white,
                ),
                onPressed: () => _assembleUnit('Battlemaster', 80, 'Serving the Republic.'),
                icon: const Icon(Icons.shield, size: 16),
                label: const Text('BATTLEMASTER (80c)', style: TextStyle(fontWeight: FontWeight.bold, fontSize: 12)),
              ),
            ] else ...[
              ElevatedButton.icon(
                style: ElevatedButton.styleFrom(
                  backgroundColor: const Color(0xFF7CB342),
                  foregroundColor: Colors.black,
                ),
                onPressed: () => _assembleUnit('Technical', 50, 'Need a ride?'),
                icon: const Icon(Icons.local_shipping, size: 16),
                label: const Text('TECHNICAL (50c)', style: TextStyle(fontWeight: FontWeight.bold, fontSize: 12)),
              ),
              const SizedBox(width: 8),
              ElevatedButton.icon(
                style: ElevatedButton.styleFrom(
                  backgroundColor: const Color(0xFF9E9D24),
                  foregroundColor: Colors.black,
                ),
                onPressed: () => _assembleUnit('SCUD Launcher', 120, 'The launch is near.'),
                icon: const Icon(Icons.rocket_launch, size: 16),
                label: const Text('SCUD LAUNCHER (120c)', style: TextStyle(fontWeight: FontWeight.bold, fontSize: 12)),
              ),
            ],

            const SizedBox(width: 24),

            // Health / Shield Status
            Column(
              crossAxisAlignment: CrossAxisAlignment.end,
              mainAxisSize: MainAxisSize.min,
              children: [
                Text('SHIELD: ${_shield.toInt()}%',
                    style: const TextStyle(color: Color(0xFF00E5FF), fontSize: 11, fontFamily: 'monospace', fontWeight: FontWeight.bold)),
                const SizedBox(height: 2),
                Text('HULL: ${_health.toInt()}%',
                    style: const TextStyle(color: Color(0xFF00FF9D), fontSize: 11, fontFamily: 'monospace', fontWeight: FontWeight.bold)),
              ],
            ),
          ],
        ),
      ),
    );
  }

  // --- COMBAT & EVENT LOG ---
  Widget _buildCombatLog() {
    return Container(
      padding: const EdgeInsets.all(10),
      decoration: BoxDecoration(
        color: Colors.black.withValues(alpha: 0.55),
        borderRadius: BorderRadius.circular(8),
        border: Border.all(color: Colors.white12),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: const [
              Icon(Icons.terminal, color: Colors.cyanAccent, size: 14),
              SizedBox(width: 6),
              Text('TACTICAL LOG', style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: Colors.cyanAccent)),
            ],
          ),
          const Divider(color: Colors.white12, height: 10),
          Expanded(
            child: ListView.builder(
              reverse: true,
              itemCount: _eventLog.length,
              itemBuilder: (context, idx) {
                final text = _eventLog[idx];
                return Padding(
                  padding: const EdgeInsets.only(bottom: 4),
                  child: Text(
                    text,
                    style: TextStyle(
                      fontFamily: 'monospace',
                      fontSize: 10,
                      color: text.contains('ALERT')
                          ? Colors.redAccent
                          : text.contains('ACTION')
                              ? Colors.greenAccent
                              : Colors.white70,
                    ),
                  ),
                );
              },
            ),
          ),
        ],
      ),
    );
  }
}

// --- PAINTER: FIRST-PERSON VISOR FRAME ---
class TacticalVisorPainter extends CustomPainter {
  @override
  void paint(Canvas canvas, Size size) {
    final paint = Paint()
      ..color = const Color(0x3300E5FF)
      ..style = PaintingStyle.stroke
      ..strokeWidth = 2.0;

    // Outer Visor Hex Corners
    final path = Path()
      ..moveTo(40, 60)
      ..lineTo(140, 60)
      ..moveTo(size.width - 140, 60)
      ..lineTo(size.width - 40, 60)
      ..moveTo(40, size.height - 90)
      ..lineTo(120, size.height - 90)
      ..moveTo(size.width - 120, size.height - 90)
      ..lineTo(size.width - 40, size.height - 90);

    canvas.drawPath(path, paint);

    // Visor Tint Arc
    final tintPaint = Paint()
      ..shader = RadialGradient(
        colors: [Colors.transparent, Colors.cyan.withValues(alpha: 0.04), Colors.cyan.withValues(alpha: 0.12)],
        stops: const [0.6, 0.85, 1.0],
      ).createShader(Rect.fromLTWH(0, 0, size.width, size.height));

    canvas.drawRect(Rect.fromLTWH(0, 0, size.width, size.height), tintPaint);
  }

  @override
  bool shouldRepaint(covariant CustomPainter oldDelegate) => false;
}

// --- PAINTER: RAIN & ATMOSPHERE ---
class RainAtmospherePainter extends CustomPainter {
  final double precip;
  final double windSpeed;
  final math.Random random = math.Random(42);

  RainAtmospherePainter({required this.precip, required this.windSpeed});

  @override
  void paint(Canvas canvas, Size size) {
    final dropPaint = Paint()
      ..color = const Color(0x6680D8FF)
      ..strokeWidth = 1.5;

    final count = (precip * 160).toInt();
    for (int i = 0; i < count; i++) {
      final x = random.nextDouble() * size.width;
      final y = random.nextDouble() * size.height;
      final len = 12 + random.nextDouble() * 15;
      final slant = (windSpeed / 10.0) * 4;
      canvas.drawLine(Offset(x, y), Offset(x + slant, y + len), dropPaint);
    }
  }

  @override
  bool shouldRepaint(covariant RainAtmospherePainter oldDelegate) => true;
}
