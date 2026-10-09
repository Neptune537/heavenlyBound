import 'package:flutter/material.dart';
import '../core/constants/app_constants.dart';
import '../game/team_world_state.dart';
import '../game/continuous_idle_engine.dart';

class ContinuousBuildingDeck extends StatefulWidget {
  final TeamWorldManager worldManager;
  final ContinuousIdleEngine idleEngine;
  final double playerX;
  final double playerY;
  final VoidCallback onRallyToHomeNode;
  final VoidCallback onClose;

  const ContinuousBuildingDeck({
    super.key,
    required this.worldManager,
    required this.idleEngine,
    required this.playerX,
    required this.playerY,
    required this.onRallyToHomeNode,
    required this.onClose,
  });

  @override
  State<ContinuousBuildingDeck> createState() => _ContinuousBuildingDeckState();
}

class _ContinuousBuildingDeckState extends State<ContinuousBuildingDeck> with SingleTickerProviderStateMixin {
  late TabController _tabController;

  @override
  void initState() {
    super.initState();
    _tabController = TabController(length: 3, vsync: this);
  }

  @override
  void dispose() {
    _tabController.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final home = widget.worldManager.homeNode;
    final engine = widget.idleEngine;

    return Container(
      width: double.infinity,
      height: 460,
      margin: const EdgeInsets.symmetric(horizontal: 10, vertical: 8),
      decoration: BoxDecoration(
        color: AppConstants.surfacePanel.withValues(alpha: 0.96),
        borderRadius: BorderRadius.circular(12),
        border: Border.all(color: AppConstants.cyanNeon.withValues(alpha: 0.8), width: 1.5),
        boxShadow: [
          BoxShadow(
            color: AppConstants.cyanNeon.withValues(alpha: 0.25),
            blurRadius: 20,
            spreadRadius: 2,
          ),
        ],
      ),
      child: Column(
        children: [
          // Header Ribbon
          Container(
            padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 10),
            decoration: BoxDecoration(
              color: Colors.black.withValues(alpha: 0.5),
              borderRadius: const BorderRadius.vertical(top: Radius.circular(12)),
              border: Border(bottom: BorderSide(color: AppConstants.cyanNeon.withValues(alpha: 0.3))),
            ),
            child: Row(
              children: [
                const Icon(Icons.hub_outlined, color: AppConstants.cyanNeon, size: 20),
                const SizedBox(width: 8),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Row(
                        children: [
                          const Text(
                            "CYAN CONTINUOUS MANAGEMENT & TEAM HOME NODE",
                            style: TextStyle(
                              color: Colors.white,
                              fontSize: 12,
                              fontWeight: FontWeight.w900,
                              letterSpacing: 1.2,
                            ),
                          ),
                          const SizedBox(width: 8),
                          Container(
                            padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                            decoration: BoxDecoration(
                              color: home.isDeployed
                                  ? AppConstants.emeraldNeon.withValues(alpha: 0.2)
                                  : AppConstants.amberGold.withValues(alpha: 0.2),
                              borderRadius: BorderRadius.circular(4),
                              border: Border.all(
                                color: home.isDeployed ? AppConstants.emeraldNeon : AppConstants.amberGold,
                                width: 0.8,
                              ),
                            ),
                            child: Text(
                              home.isDeployed ? "HOME NODE DEPLOYED" : "MOBILE ROAMING",
                              style: TextStyle(
                                color: home.isDeployed ? AppConstants.emeraldNeon : AppConstants.amberGold,
                                fontSize: 9,
                                fontWeight: FontWeight.bold,
                              ),
                            ),
                          ),
                        ],
                      ),
                      Text(
                        home.isDeployed
                            ? "${home.name} | Sector: ${home.sector} (${home.x.toStringAsFixed(0)}, ${home.y.toStringAsFixed(0)})"
                            : "No Team Home Node erected. Roaming freely across open-world coordinates.",
                        style: const TextStyle(color: Colors.white54, fontSize: 10),
                      ),
                    ],
                  ),
                ),
                IconButton(
                  icon: const Icon(Icons.close, color: Colors.white70, size: 20),
                  onPressed: widget.onClose,
                ),
              ],
            ),
          ),

          // Resource Bar
          Container(
            padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 6),
            color: AppConstants.backgroundDark,
            child: Row(
              mainAxisAlignment: MainAxisAlignment.spaceAround,
              children: [
                _buildResourceChip("ENERGY", engine.cyanEnergy.toStringAsFixed(0), AppConstants.cyanNeon, Icons.bolt),
                _buildResourceChip("DARKSTEEL", engine.darksteelAlloy.toStringAsFixed(0), Colors.grey, Icons.shield),
                _buildResourceChip("NANITES", engine.naniteUnits.toStringAsFixed(0), AppConstants.emeraldNeon, Icons.precision_manufacturing),
                _buildResourceChip("TITHE", engine.titheTokens.toStringAsFixed(1), AppConstants.amberGold, Icons.account_balance_wallet),
                _buildResourceChip("SPARKS", "${engine.divineAscensionSparks} (${engine.celestialMultiplier.toStringAsFixed(1)}x)", const Color(0xFFFFD700), Icons.auto_awesome),
              ],
            ),
          ),

          // Tabs
          TabBar(
            controller: _tabController,
            indicatorColor: AppConstants.cyanNeon,
            labelColor: AppConstants.cyanNeon,
            unselectedLabelColor: Colors.white54,
            labelStyle: const TextStyle(fontSize: 11, fontWeight: FontWeight.bold),
            tabs: const [
              Tab(icon: Icon(Icons.domain, size: 16), text: "HOME NODE & STRUCTURES"),
              Tab(icon: Icon(Icons.group, size: 16), text: "TEAM OPERATIVES"),
              Tab(icon: Icon(Icons.auto_mode, size: 16), text: "IDLE & ASCENSION"),
            ],
          ),

          // Tab Content
          Expanded(
            child: TabBarView(
              controller: _tabController,
              children: [
                _buildStructuresTab(home, engine),
                _buildTeamOperativesTab(),
                _buildIdleAscensionTab(engine),
              ],
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildResourceChip(String label, String value, Color color, IconData icon) {
    return Row(
      mainAxisSize: MainAxisSize.min,
      children: [
        Icon(icon, color: color, size: 13),
        const SizedBox(width: 4),
        Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(label, style: TextStyle(color: color.withValues(alpha: 0.7), fontSize: 8, fontWeight: FontWeight.bold)),
            Text(value, style: const TextStyle(color: Colors.white, fontSize: 11, fontWeight: FontWeight.w900)),
          ],
        ),
      ],
    );
  }

  Widget _buildStructuresTab(TeamHomeNode home, ContinuousIdleEngine engine) {
    return Padding(
      padding: const EdgeInsets.all(12),
      child: Column(
        children: [
          // Home Node Action Header
          Container(
            padding: const EdgeInsets.all(10),
            decoration: BoxDecoration(
              color: Colors.black38,
              borderRadius: BorderRadius.circular(8),
              border: Border.all(color: AppConstants.cyanNeon.withValues(alpha: 0.4)),
            ),
            child: Row(
              children: [
                Icon(
                  home.isDeployed ? Icons.verified : Icons.add_location_alt_outlined,
                  color: AppConstants.cyanNeon,
                  size: 26,
                ),
                const SizedBox(width: 10),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        home.isDeployed ? home.name.toUpperCase() : "DEPLOY TEAM HOME NODE",
                        style: const TextStyle(color: Colors.white, fontWeight: FontWeight.bold, fontSize: 12),
                      ),
                      Text(
                        home.isDeployed
                            ? "Territorial Defense Shield: ${home.shieldRadius}m | Integrity: ${(home.currentIntegrity / home.maxIntegrity * 100).toStringAsFixed(0)}%"
                            : "Locks building management, teammates & harvester drones to your current field position.",
                        style: const TextStyle(color: Colors.white54, fontSize: 10),
                      ),
                    ],
                  ),
                ),
                if (!home.isDeployed)
                  ElevatedButton.icon(
                    style: ElevatedButton.styleFrom(
                      backgroundColor: AppConstants.cyanNeon,
                      foregroundColor: Colors.black,
                      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
                    ),
                    icon: const Icon(Icons.flag, size: 14),
                    label: const Text("DEPLOY HERE", style: TextStyle(fontSize: 10, fontWeight: FontWeight.bold)),
                    onPressed: () {
                      setState(() {
                        widget.worldManager.deployHomeNodeAt(
                          widget.playerX,
                          widget.playerY,
                          "Cyan Sanctuary Spire Alpha",
                        );
                      });
                    },
                  )
                else
                  ElevatedButton.icon(
                    style: ElevatedButton.styleFrom(
                      backgroundColor: AppConstants.emeraldNeon,
                      foregroundColor: Colors.black,
                      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
                    ),
                    icon: const Icon(Icons.my_location, size: 14),
                    label: const Text("RALLY TO NODE", style: TextStyle(fontSize: 10, fontWeight: FontWeight.bold)),
                    onPressed: widget.onRallyToHomeNode,
                  ),
              ],
            ),
          ),
          const SizedBox(height: 10),

          // Constructible Grid
          const Align(
            alignment: Alignment.centerLeft,
            child: Text(
              "CONTINUOUS BUILDING MATRIX (EXPAND HEADQUARTERS)",
              style: TextStyle(color: AppConstants.cyanNeon, fontSize: 10, fontWeight: FontWeight.bold, letterSpacing: 1),
            ),
          ),
          const SizedBox(height: 6),
          Expanded(
            child: ListView(
              children: [
                _buildStructureCard(
                  StructureType.quantumEnergyPylon,
                  "Quantum Energy Pylon",
                  "Generates +6.5 Energy/sec & radiates shield aura",
                  "45 Energy",
                  Icons.bolt,
                  AppConstants.cyanNeon,
                ),
                _buildStructureCard(
                  StructureType.darksteelExtractionRig,
                  "Darksteel Extraction Rig",
                  "Harvests +3.2 Darksteel/sec from tectonic veins",
                  "80 Energy + 20 Darksteel",
                  Icons.hardware,
                  Colors.grey,
                ),
                _buildStructureCard(
                  StructureType.automatedMagitechFoundry,
                  "Automated Magitech Foundry",
                  "Manufactures +1.5 Nanite Units/sec for tech scaling",
                  "150 Energy + 60 Darksteel",
                  Icons.precision_manufacturing,
                  AppConstants.emeraldNeon,
                ),
                _buildStructureCard(
                  StructureType.sentinelRailTurret,
                  "Sentinel Rail-Turret",
                  "28.0 Auto-DPS defending against hostile raiders",
                  "90 Darksteel + 40 Energy",
                  Icons.security,
                  Colors.redAccent,
                ),
                _buildStructureCard(
                  StructureType.titheTreasuryVault,
                  "Tithe PDA Treasury Vault",
                  "Auto-compounds +0.35 TITHE/min into defense treasury",
                  "300 Energy + 120 Darksteel + 30 Nanites",
                  Icons.account_balance,
                  AppConstants.amberGold,
                ),
                _buildStructureCard(
                  StructureType.atmosphericQkdRelay,
                  "Atmospheric QKD Anchor Relay",
                  "Quantum key distribution link providing team overclocks",
                  "25 Nanites + 100 Energy",
                  Icons.cell_tower,
                  Colors.purpleAccent,
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildStructureCard(
    StructureType type,
    String title,
    String subtitle,
    String costText,
    IconData icon,
    Color accentColor,
  ) {
    final count = widget.worldManager.structures.where((s) => s.type == type).length;
    final canAfford = widget.idleEngine.canAffordStructure(type);

    return Container(
      margin: const EdgeInsets.only(bottom: 6),
      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 8),
      decoration: BoxDecoration(
        color: Colors.black26,
        borderRadius: BorderRadius.circular(6),
        border: Border.all(color: accentColor.withValues(alpha: 0.3)),
      ),
      child: Row(
        children: [
          CircleAvatar(
            backgroundColor: accentColor.withValues(alpha: 0.15),
            radius: 16,
            child: Icon(icon, color: accentColor, size: 18),
          ),
          const SizedBox(width: 10),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Row(
                  children: [
                    Text(title, style: const TextStyle(color: Colors.white, fontSize: 11, fontWeight: FontWeight.bold)),
                    const SizedBox(width: 6),
                    if (count > 0)
                      Container(
                        padding: const EdgeInsets.symmetric(horizontal: 5, vertical: 1),
                        decoration: BoxDecoration(
                          color: accentColor.withValues(alpha: 0.2),
                          borderRadius: BorderRadius.circular(3),
                        ),
                        child: Text("x$count ACTIVE", style: TextStyle(color: accentColor, fontSize: 8, fontWeight: FontWeight.bold)),
                      ),
                  ],
                ),
                Text(subtitle, style: const TextStyle(color: Colors.white54, fontSize: 9)),
                Text("Cost: $costText", style: TextStyle(color: canAfford ? AppConstants.emeraldNeon : Colors.redAccent, fontSize: 9)),
              ],
            ),
          ),
          ElevatedButton(
            style: ElevatedButton.styleFrom(
              backgroundColor: canAfford ? accentColor : Colors.white10,
              foregroundColor: Colors.black,
              padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 4),
              minimumSize: const Size(60, 28),
            ),
            onPressed: canAfford
                ? () {
                    setState(() {
                      // Place near Home Node if deployed, else near player
                      final home = widget.worldManager.homeNode;
                      final targetX = home.isDeployed ? home.x + (count * 20.0) : widget.playerX;
                      final targetY = home.isDeployed ? home.y + (count * 15.0) : widget.playerY;
                      widget.idleEngine.purchaseStructure(type, widget.worldManager, targetX, targetY);
                    });
                  }
                : null,
            child: const Text("BUILD", style: TextStyle(fontSize: 10, fontWeight: FontWeight.bold)),
          ),
        ],
      ),
    );
  }

  Widget _buildTeamOperativesTab() {
    final teammates = widget.worldManager.teammates;
    final synergy = widget.worldManager.teamSynergyMultiplier;

    return Padding(
      padding: const EdgeInsets.all(12),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              const Text(
                "SHARED PLAYING FIELD SQUAD ROSTER",
                style: TextStyle(color: AppConstants.cyanNeon, fontSize: 11, fontWeight: FontWeight.bold),
              ),
              Text(
                "TEAM SYNERGY: ${(synergy * 100).toStringAsFixed(0)}% PRODUCTION",
                style: const TextStyle(color: AppConstants.emeraldNeon, fontSize: 10, fontWeight: FontWeight.bold),
              ),
            ],
          ),
          const SizedBox(height: 8),
          Expanded(
            child: ListView.builder(
              itemCount: teammates.length,
              itemBuilder: (context, index) {
                final tm = teammates[index];
                return Container(
                  margin: const EdgeInsets.only(bottom: 6),
                  padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 8),
                  decoration: BoxDecoration(
                    color: Colors.black26,
                    borderRadius: BorderRadius.circular(6),
                    border: Border.all(color: AppConstants.cyanNeon.withValues(alpha: 0.2)),
                  ),
                  child: Row(
                    children: [
                      CircleAvatar(
                        backgroundColor: AppConstants.cyanNeon.withValues(alpha: 0.2),
                        radius: 15,
                        child: Text(tm.callsign[0], style: const TextStyle(color: AppConstants.cyanNeon, fontWeight: FontWeight.bold)),
                      ),
                      const SizedBox(width: 10),
                      Expanded(
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            Row(
                              children: [
                                Text(tm.callsign, style: const TextStyle(color: Colors.white, fontSize: 11, fontWeight: FontWeight.bold)),
                                const SizedBox(width: 6),
                                Text("[House of ${tm.elementalHouse}]", style: const TextStyle(color: Colors.cyanAccent, fontSize: 9)),
                              ],
                            ),
                            Text("${tm.paladinRank} | LVL ${tm.level} | Coordinates: (${tm.x.toStringAsFixed(0)}, ${tm.y.toStringAsFixed(0)})", style: const TextStyle(color: Colors.white54, fontSize: 9)),
                            Text("Current Assignment: ${tm.currentTask.name.toUpperCase()} (+${((tm.contributionYield - 1.0) * 100).toStringAsFixed(0)}% Boost)", style: const TextStyle(color: AppConstants.emeraldNeon, fontSize: 9)),
                          ],
                        ),
                      ),
                      DropdownButton<TeammateTask>(
                        value: tm.currentTask,
                        dropdownColor: AppConstants.surfacePanel,
                        underline: const SizedBox(),
                        style: const TextStyle(fontSize: 10, color: Colors.white),
                        items: TeammateTask.values.map((task) {
                          return DropdownMenuItem(
                            value: task,
                            child: Text(task.name.toUpperCase()),
                          );
                        }).toList(),
                        onChanged: (newTask) {
                          if (newTask != null) {
                            setState(() {
                              tm.currentTask = newTask;
                            });
                          }
                        },
                      ),
                    ],
                  ),
                );
              },
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildIdleAscensionTab(ContinuousIdleEngine engine) {
    return Padding(
      padding: const EdgeInsets.all(12),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          // Butler AI Switch
          Container(
            padding: const EdgeInsets.all(12),
            decoration: BoxDecoration(
              color: Colors.black26,
              borderRadius: BorderRadius.circular(8),
              border: Border.all(color: AppConstants.cyanNeon.withValues(alpha: 0.3)),
            ),
            child: Row(
              children: [
                const Icon(Icons.smart_toy_outlined, color: AppConstants.cyanNeon, size: 28),
                const SizedBox(width: 12),
                const Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        "EVA AUTONOMOUS BUTLER AI",
                        style: TextStyle(color: Colors.white, fontSize: 12, fontWeight: FontWeight.bold),
                      ),
                      Text(
                        "Continuously auto-manages upgrades, drone harvesting, and power distribution when AFK.",
                        style: TextStyle(color: Colors.white54, fontSize: 10),
                      ),
                    ],
                  ),
                ),
                Switch(
                  value: engine.isButlerAiActive,
                  activeThumbColor: AppConstants.cyanNeon,
                  onChanged: (val) {
                    setState(() {
                      engine.isButlerAiActive = val;
                    });
                  },
                ),
              ],
            ),
          ),
          const SizedBox(height: 14),

          // Celestial Ascension Prestige Card
          Container(
            padding: const EdgeInsets.all(12),
            decoration: BoxDecoration(
              gradient: LinearGradient(
                colors: [
                  const Color(0xFFFFD700).withValues(alpha: 0.15),
                  AppConstants.surfacePanel,
                ],
              ),
              borderRadius: BorderRadius.circular(8),
              border: Border.all(color: const Color(0xFFFFD700), width: 1.2),
            ),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                const Row(
                  children: [
                    Icon(Icons.auto_awesome, color: Color(0xFFFFD700), size: 24),
                    SizedBox(width: 8),
                    Expanded(
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          Text(
                            "CELESTIAL ASCENSION OVERDRIVE (PRESTIGE RESET)",
                            style: TextStyle(color: Color(0xFFFFD700), fontSize: 12, fontWeight: FontWeight.bold),
                          ),
                          Text(
                            "Converts operational momentum into permanent Seraphim Divine Sparks for massive exponential multipliers.",
                            style: TextStyle(color: Colors.white70, fontSize: 10),
                          ),
                        ],
                      ),
                    ),
                  ],
                ),
                const SizedBox(height: 10),
                Text(
                  "Completed Ascensions: ${engine.ascensionCount} | Current Multiplier: ${engine.celestialMultiplier.toStringAsFixed(1)}x Global Yield",
                  style: const TextStyle(color: Colors.white, fontSize: 11, fontWeight: FontWeight.bold),
                ),
                const SizedBox(height: 8),
                ElevatedButton.icon(
                  style: ElevatedButton.styleFrom(
                    backgroundColor: const Color(0xFFFFD700),
                    foregroundColor: Colors.black,
                    minimumSize: const Size(double.infinity, 36),
                  ),
                  icon: const Icon(Icons.flash_on, size: 16),
                  label: const Text(
                    "TRIGGER CELESTIAL ASCENSION (PRESTIGE)",
                    style: TextStyle(fontSize: 11, fontWeight: FontWeight.w900),
                  ),
                  onPressed: () {
                    final success = engine.triggerCelestialAscension(widget.worldManager);
                    if (!success) {
                      ScaffoldMessenger.of(context).showSnackBar(
                        const SnackBar(
                          content: Text("Requires at least 1,000 Cyan Energy and 3 structures to Ascend!"),
                          duration: Duration(seconds: 2),
                        ),
                      );
                    } else {
                      setState(() {});
                    }
                  },
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }
}
