// lib/cnc/cnc_command_bar.dart
import 'dart:math' as math;
import 'package:flutter/material.dart';
import 'cnc_game_state.dart';

enum BuildTab { buildings, vehicles, infantry, generalPowers }

class CncCommandBar extends StatefulWidget {
  final CncGameState state;
  final VoidCallback onStateChanged;

  const CncCommandBar({
    super.key,
    required this.state,
    required this.onStateChanged,
  });

  @override
  State<CncCommandBar> createState() => _CncCommandBarState();
}

class _CncCommandBarState extends State<CncCommandBar> {
  BuildTab _activeTab = BuildTab.buildings;
  double _radarAngle = 0.0;

  @override
  void initState() {
    super.initState();
  }

  @override
  Widget build(BuildContext context) {
    _radarAngle = (_radarAngle + 0.04) % (2 * math.pi);

    final selectedUnit = widget.state.units.cast<LiveUnit?>().firstWhere(
          (u) => u != null && u.isSelected && u.health > 0,
          orElse: () => null,
        );

    return Container(
      height: 190,
      decoration: BoxDecoration(
        color: const Color(0xFF14191F),
        border: const Border(
          top: BorderSide(color: Color(0xFF384A5C), width: 3),
        ),
        boxShadow: const [
          BoxShadow(color: Colors.black87, blurRadius: 16, offset: Offset(0, -4)),
        ],
      ),
      child: Column(
        children: [
          // 1. Top Ribbon: Cash Counter, Power Meter & Generals XP
          Container(
            height: 32,
            padding: const EdgeInsets.symmetric(horizontal: 16),
            color: const Color(0xFF0C1014),
            child: Row(
              children: [
                // Faction Badge
                Row(
                  children: [
                    Icon(
                      widget.state.playerFaction == CncFaction.armada
                          ? Icons.smart_toy
                          : widget.state.playerFaction == CncFaction.cortex
                              ? Icons.memory
                              : widget.state.playerFaction == CncFaction.legion
                                  ? Icons.hub
                                  : widget.state.playerFaction == CncFaction.usa
                                      ? Icons.shield
                                      : widget.state.playerFaction == CncFaction.china
                                          ? Icons.star
                                          : Icons.security,
                      color: widget.state.playerFaction == CncFaction.armada
                          ? const Color(0xFF00FFCC)
                          : widget.state.playerFaction == CncFaction.cortex
                              ? const Color(0xFFFF9100)
                              : widget.state.playerFaction == CncFaction.legion
                                  ? const Color(0xFFD500F9)
                                  : widget.state.playerFaction == CncFaction.usa
                                      ? Colors.cyanAccent
                                      : widget.state.playerFaction == CncFaction.china
                                          ? Colors.redAccent
                                          : Colors.amberAccent,
                      size: 18,
                    ),
                    const SizedBox(width: 8),
                    Text(
                      widget.state.playerFaction.name.toUpperCase(),
                      style: const TextStyle(fontWeight: FontWeight.bold, fontSize: 13, letterSpacing: 1.2, color: Colors.white),
                    ),
                  ],
                ),
                const SizedBox(width: 24),

                // Cash Counter ($ Credits)
                Row(
                  children: [
                    const Text('CREDITS: ', style: TextStyle(color: Colors.white54, fontSize: 11, fontWeight: FontWeight.bold, fontFamily: 'monospace')),
                    Text(
                      '\$${widget.state.credits}',
                      style: const TextStyle(
                        color: Color(0xFF00FF66),
                        fontSize: 15,
                        fontWeight: FontWeight.w900,
                        fontFamily: 'monospace',
                        letterSpacing: 1.1,
                      ),
                    ),
                  ],
                ),
                const SizedBox(width: 24),

                // Power Level Bar
                Row(
                  children: [
                    const Text('POWER: ', style: TextStyle(color: Colors.white54, fontSize: 11, fontWeight: FontWeight.bold, fontFamily: 'monospace')),
                    SizedBox(
                      width: 90,
                      height: 12,
                      child: ClipRRect(
                        borderRadius: BorderRadius.circular(2),
                        child: LinearProgressIndicator(
                          value: widget.state.powerProduced > 0
                              ? (widget.state.powerConsumed / widget.state.powerProduced).clamp(0.0, 1.0)
                              : 1.0,
                          backgroundColor: Colors.black54,
                          valueColor: AlwaysStoppedAnimation<Color>(
                            widget.state.isLowPower ? Colors.redAccent : const Color(0xFF00FF9D),
                          ),
                        ),
                      ),
                    ),
                    const SizedBox(width: 6),
                    Text(
                      '${widget.state.powerConsumed}/${widget.state.powerProduced} MW',
                      style: TextStyle(
                        color: widget.state.isLowPower ? Colors.redAccent : Colors.cyanAccent,
                        fontSize: 10,
                        fontFamily: 'monospace',
                        fontWeight: FontWeight.bold,
                      ),
                    ),
                  ],
                ),
                const SizedBox(width: 24),

                // Tech Level Upgrade
                Row(
                  children: [
                    Text('TECH: T${widget.state.techLevel}', style: const TextStyle(color: Colors.white, fontSize: 11, fontWeight: FontWeight.bold, fontFamily: 'monospace')),
                    const SizedBox(width: 8),
                    if (widget.state.techLevel < 3)
                      InkWell(
                        onTap: () {
                          widget.state.upgradeTechLevel();
                          widget.onStateChanged();
                        },
                        child: Container(
                          padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
                          decoration: BoxDecoration(
                            color: const Color(0xFF00FF9D).withValues(alpha: 0.2),
                            border: Border.all(color: const Color(0xFF00FF9D)),
                            borderRadius: BorderRadius.circular(2),
                          ),
                          child: Text(
                            'UPGRADE (\$${widget.state.techLevel == 1 ? 2000 : 5000})',
                            style: const TextStyle(color: Color(0xFF00FF9D), fontSize: 9, fontWeight: FontWeight.bold),
                          ),
                        ),
                      ),
                  ],
                ),
                const Spacer(),

                // Generals Rank & XP
                Row(
                  children: [
                    const Icon(Icons.military_tech, color: Colors.amber, size: 16),
                    const SizedBox(width: 4),
                    Text(
                      'RANK ${widget.state.generalsRank} GENERAL (XP: ${widget.state.generalsXp})',
                      style: const TextStyle(color: Colors.amberAccent, fontSize: 11, fontWeight: FontWeight.bold, fontFamily: 'monospace'),
                    ),
                  ],
                ),
              ],
            ),
          ),

          // 2. Main Console: [Radar] | [Center Unit/EVA Card] | [Build Matrix]
          Expanded(
            child: Row(
              children: [
                // --- SECTION A: TACTICAL RADAR (Bottom Left) ---
                Container(
                  width: 170,
                  padding: const EdgeInsets.all(8),
                  decoration: const BoxDecoration(
                    color: Color(0xFF0A0F15),
                    border: Border(right: BorderSide(color: Color(0xFF2A3644), width: 2)),
                  ),
                  child: Center(
                    child: Stack(
                      alignment: Alignment.center,
                      children: [
                        // Radar Circle
                        Container(
                          width: 130,
                          height: 130,
                          decoration: BoxDecoration(
                            shape: BoxShape.circle,
                            color: const Color(0xFF05150C),
                            border: Border.all(color: const Color(0xFF00FF66), width: 2),
                          ),
                          child: CustomPaint(
                            painter: RadarPainter(
                              sweepAngle: _radarAngle,
                              units: widget.state.units,
                            ),
                          ),
                        ),
                        // Low power radar offline indicator
                        if (widget.state.isLowPower)
                          Container(
                            width: 130,
                            height: 130,
                            decoration: BoxDecoration(
                              shape: BoxShape.circle,
                              color: Colors.black.withValues(alpha: 0.7),
                            ),
                            child: const Center(
                              child: Text(
                                'RADAR\nOFFLINE',
                                textAlign: TextAlign.center,
                                style: TextStyle(color: Colors.redAccent, fontSize: 11, fontWeight: FontWeight.bold, fontFamily: 'monospace'),
                              ),
                            ),
                          ),
                      ],
                    ),
                  ),
                ),

                // --- SECTION B: CENTER CARD (Unit Orders OR EVA Log) ---
                Expanded(
                  child: Container(
                    padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 8),
                    color: const Color(0xFF10161E),
                    child: selectedUnit != null
                        ? _buildUnitSelectionCard(selectedUnit)
                        : _buildEvaCommandCard(),
                  ),
                ),

                // --- SECTION C: BUILD MATRIX & TABS (Bottom Right) ---
                Container(
                  width: 380,
                  decoration: const BoxDecoration(
                    color: Color(0xFF0B1017),
                    border: Border(left: BorderSide(color: Color(0xFF2A3644), width: 2)),
                  ),
                  child: Column(
                    children: [
                      // Build Tabs: [BUILDINGS] [VEHICLES] [INFANTRY] [POWERS]
                      Container(
                        height: 34,
                        color: const Color(0xFF161F2B),
                        child: Row(
                          children: [
                            _buildTabButton('STRUCTURES', BuildTab.buildings, Icons.home_work),
                            _buildTabButton('VEHICLES', BuildTab.vehicles, Icons.directions_car),
                            _buildTabButton('INFANTRY', BuildTab.infantry, Icons.person),
                            _buildTabButton('POWERS', BuildTab.generalPowers, Icons.star),
                          ],
                        ),
                      ),

                      // Build Grid
                      Expanded(
                        child: Padding(
                          padding: const EdgeInsets.all(6),
                          child: _buildMatrixGrid(),
                        ),
                      ),
                    ],
                  ),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildTabButton(String label, BuildTab tab, IconData icon) {
    final isSelected = _activeTab == tab;
    return Expanded(
      child: InkWell(
        onTap: () => setState(() => _activeTab = tab),
        child: Container(
          decoration: BoxDecoration(
            color: isSelected ? const Color(0xFF243346) : Colors.transparent,
            border: Border(
              bottom: BorderSide(
                color: isSelected ? const Color(0xFF00FF9D) : Colors.transparent,
                width: 2.5,
              ),
            ),
          ),
          child: Center(
            child: Row(
              mainAxisAlignment: MainAxisAlignment.center,
              children: [
                Icon(icon, size: 14, color: isSelected ? const Color(0xFF00FF9D) : Colors.white54),
                const SizedBox(width: 4),
                Text(
                  label,
                  style: TextStyle(
                    fontSize: 10,
                    fontWeight: FontWeight.bold,
                    color: isSelected ? Colors.white : Colors.white60,
                    letterSpacing: 0.6,
                  ),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }

  Widget _buildMatrixGrid() {
    switch (_activeTab) {
      case BuildTab.buildings:
        final bList = CncDatabase.buildings.where((b) => b.faction == widget.state.playerFaction).toList();
        return GridView.builder(
          gridDelegate: const SliverGridDelegateWithFixedCrossAxisCount(
            crossAxisCount: 4,
            childAspectRatio: 1.15,
            crossAxisSpacing: 6,
            mainAxisSpacing: 6,
          ),
          itemCount: bList.length,
          itemBuilder: (context, idx) {
            final bDef = bList[idx];
            final canAfford = widget.state.credits >= bDef.cost;
            return InkWell(
              onTap: () {
                widget.state.startBuilding(bDef);
                widget.onStateChanged();
              },
              child: Container(
                decoration: BoxDecoration(
                  color: canAfford ? const Color(0xFF1E2B3A) : const Color(0xFF151920),
                  borderRadius: BorderRadius.circular(4),
                  border: Border.all(
                    color: canAfford ? const Color(0xFF00E5FF).withValues(alpha: 0.6) : Colors.white12,
                  ),
                ),
                padding: const EdgeInsets.all(4),
                child: Column(
                  mainAxisAlignment: MainAxisAlignment.center,
                  children: [
                    Icon(bDef.icon, color: canAfford ? Colors.cyanAccent : Colors.white30, size: 20),
                    const SizedBox(height: 2),
                    Text(
                      bDef.displayName,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(fontSize: 9, fontWeight: FontWeight.bold, color: canAfford ? Colors.white : Colors.white38),
                    ),
                    Text(
                      '\$${bDef.cost}',
                      style: TextStyle(fontSize: 10, fontFamily: 'monospace', fontWeight: FontWeight.bold, color: canAfford ? const Color(0xFF00FF66) : Colors.redAccent),
                    ),
                  ],
                ),
              ),
            );
          },
        );

      case BuildTab.vehicles:
        final vList = CncDatabase.units.where((u) => 
          u.faction == widget.state.playerFaction && 
          (u.category == UnitCategory.vehicle || u.category == UnitCategory.aircraft) &&
          (widget.state.techLevel >= 3 || (widget.state.techLevel == 2 && u.cost <= 2500) || u.cost <= 1000)
        ).toList();
        return GridView.builder(
          gridDelegate: const SliverGridDelegateWithFixedCrossAxisCount(
            crossAxisCount: 4,
            childAspectRatio: 1.15,
            crossAxisSpacing: 6,
            mainAxisSpacing: 6,
          ),
          itemCount: vList.length,
          itemBuilder: (context, idx) {
            final uDef = vList[idx];
            final canAfford = widget.state.credits >= uDef.cost;
            return InkWell(
              onTap: () {
                widget.state.queueUnit(uDef);
                widget.onStateChanged();
              },
              child: Container(
                decoration: BoxDecoration(
                  color: canAfford ? const Color(0xFF1E2B3A) : const Color(0xFF151920),
                  borderRadius: BorderRadius.circular(4),
                  border: Border.all(
                    color: canAfford ? const Color(0xFF00FF9D).withValues(alpha: 0.6) : Colors.white12,
                  ),
                ),
                padding: const EdgeInsets.all(4),
                child: Column(
                  mainAxisAlignment: MainAxisAlignment.center,
                  children: [
                    Icon(uDef.icon, color: canAfford ? const Color(0xFF00FF9D) : Colors.white30, size: 20),
                    const SizedBox(height: 2),
                    Text(
                      uDef.displayName,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(fontSize: 9, fontWeight: FontWeight.bold, color: canAfford ? Colors.white : Colors.white38),
                    ),
                    Text(
                      '\$${uDef.cost}',
                      style: TextStyle(fontSize: 10, fontFamily: 'monospace', fontWeight: FontWeight.bold, color: canAfford ? const Color(0xFF00FF66) : Colors.redAccent),
                    ),
                  ],
                ),
              ),
            );
          },
        );

      case BuildTab.infantry:
        final iList = CncDatabase.units.where((u) => 
          u.faction == widget.state.playerFaction && 
          u.category == UnitCategory.infantry &&
          (widget.state.techLevel >= 3 || (widget.state.techLevel == 2 && u.cost <= 2500) || u.cost <= 1000)
        ).toList();
        return GridView.builder(
          gridDelegate: const SliverGridDelegateWithFixedCrossAxisCount(
            crossAxisCount: 4,
            childAspectRatio: 1.15,
            crossAxisSpacing: 6,
            mainAxisSpacing: 6,
          ),
          itemCount: iList.length,
          itemBuilder: (context, idx) {
            final uDef = iList[idx];
            final canAfford = widget.state.credits >= uDef.cost;
            return InkWell(
              onTap: () {
                widget.state.queueUnit(uDef);
                widget.onStateChanged();
              },
              child: Container(
                decoration: BoxDecoration(
                  color: canAfford ? const Color(0xFF1E2B3A) : const Color(0xFF151920),
                  borderRadius: BorderRadius.circular(4),
                  border: Border.all(color: canAfford ? Colors.amberAccent.withValues(alpha: 0.6) : Colors.white12),
                ),
                padding: const EdgeInsets.all(4),
                child: Column(
                  mainAxisAlignment: MainAxisAlignment.center,
                  children: [
                    Icon(uDef.icon, color: canAfford ? Colors.amberAccent : Colors.white30, size: 20),
                    const SizedBox(height: 2),
                    Text(uDef.displayName, style: TextStyle(fontSize: 9, fontWeight: FontWeight.bold, color: canAfford ? Colors.white : Colors.white38)),
                    Text('\$${uDef.cost}', style: TextStyle(fontSize: 10, fontFamily: 'monospace', fontWeight: FontWeight.bold, color: canAfford ? const Color(0xFF00FF66) : Colors.redAccent)),
                  ],
                ),
              ),
            );
          },
        );

      case BuildTab.generalPowers:
        final powers = [
          {
            'name': 'ORBITAL ION STRIKE',
            'cost': 2000,
            'icon': Icons.bolt,
            'color': const Color(0xFF00E5FF),
            'action': () {
              final target = widget.state.units.where((u) => u.isEnemy).isNotEmpty
                  ? widget.state.units.firstWhere((u) => u.isEnemy).position
                  : const Offset(1050, 420);
              widget.state.orbitalIonStrike(target);
            },
          },
          {
            'name': 'PLANETARY RADAR UPLINK',
            'cost': 1500,
            'icon': Icons.satellite_alt,
            'color': const Color(0xFF00FF9D),
            'action': () => widget.state.globalRadarUplink(),
          },
          {
            'name': 'NANITE GRID OVERCHARGE',
            'cost': 1800,
            'icon': Icons.healing,
            'color': const Color(0xFFFF9800),
            'action': () => widget.state.naniteGridOvercharge(),
          },
          {
            'name': 'GEOTHERMAL CORE TAP',
            'cost': 2000,
            'icon': Icons.electric_bolt,
            'color': const Color(0xFFFFEB3B),
            'action': () => widget.state.geothermalTap(),
          },
          {
            'name': 'TITAN MECHA OVERDRIVE',
            'cost': 2200,
            'icon': Icons.precision_manufacturing,
            'color': const Color(0xFFFF0055),
            'action': () => widget.state.titanOverdrive(),
          },
        ];

        return GridView.builder(
          gridDelegate: const SliverGridDelegateWithFixedCrossAxisCount(
            crossAxisCount: 5,
            childAspectRatio: 1.1,
            crossAxisSpacing: 6,
            mainAxisSpacing: 6,
          ),
          itemCount: powers.length,
          itemBuilder: (context, idx) {
            final p = powers[idx];
            final name = p['name'] as String;
            final cost = p['cost'] as int;
            final icon = p['icon'] as IconData;
            final color = p['color'] as Color;
            final action = p['action'] as VoidCallback;
            final canAfford = widget.state.credits >= cost;

            return InkWell(
              onTap: () {
                action();
                widget.onStateChanged();
              },
              child: Container(
                decoration: BoxDecoration(
                  color: canAfford ? const Color(0xFF1B2634) : const Color(0xFF13171E),
                  borderRadius: BorderRadius.circular(4),
                  border: Border.all(color: canAfford ? color.withValues(alpha: 0.8) : Colors.white12),
                ),
                padding: const EdgeInsets.all(4),
                child: Column(
                  mainAxisAlignment: MainAxisAlignment.center,
                  children: [
                    Icon(icon, color: canAfford ? color : Colors.white24, size: 22),
                    const SizedBox(height: 2),
                    Text(
                      name,
                      maxLines: 2,
                      textAlign: TextAlign.center,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(fontSize: 8, fontWeight: FontWeight.bold, color: canAfford ? Colors.white : Colors.white38),
                    ),
                    Text(
                      '\$$cost',
                      style: TextStyle(fontSize: 9, fontFamily: 'monospace', fontWeight: FontWeight.bold, color: canAfford ? const Color(0xFF00FF66) : Colors.redAccent),
                    ),
                  ],
                ),
              ),
            );
          },
        );
    }
  }

  Widget _buildUnitSelectionCard(LiveUnit unit) {
    return Row(
      children: [
        // Unit Portrait & Chevrons
        Container(
          width: 75,
          height: 100,
          decoration: BoxDecoration(
            color: const Color(0xFF1A2330),
            border: Border.all(color: const Color(0xFF00FF9D)),
            borderRadius: BorderRadius.circular(4),
          ),
          child: Column(
            mainAxisAlignment: MainAxisAlignment.center,
            children: [
              Icon(unit.def.icon, color: const Color(0xFF00FF9D), size: 34),
              const SizedBox(height: 4),
              const Text('VETERAN', style: TextStyle(color: Colors.amber, fontSize: 9, fontWeight: FontWeight.bold)),
            ],
          ),
        ),
        const SizedBox(width: 14),

        // Unit Stats & Command Buttons
        Expanded(
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            mainAxisAlignment: MainAxisAlignment.center,
            children: [
              Text(
                unit.def.displayName.toUpperCase(),
                style: const TextStyle(fontWeight: FontWeight.bold, fontSize: 14, color: Colors.white, letterSpacing: 0.8),
              ),
              const SizedBox(height: 4),
              // HP Bar
              Row(
                children: [
                  const Text('HULL: ', style: TextStyle(fontSize: 10, color: Colors.white54, fontFamily: 'monospace')),
                  Expanded(
                    child: SizedBox(
                      height: 8,
                      child: ClipRRect(
                        borderRadius: BorderRadius.circular(2),
                        child: LinearProgressIndicator(
                          value: (unit.health / unit.def.maxHp).clamp(0.0, 1.0),
                          backgroundColor: Colors.black54,
                          valueColor: const AlwaysStoppedAnimation<Color>(Color(0xFF00FF66)),
                        ),
                      ),
                    ),
                  ),
                  const SizedBox(width: 8),
                  Text('${unit.health.toInt()} / ${unit.def.maxHp.toInt()} HP', style: const TextStyle(fontSize: 10, color: Colors.white70, fontFamily: 'monospace')),
                ],
              ),
              const SizedBox(height: 8),

              // C&C Action Buttons: [ATTACK] [GUARD] [STOP] [SCATTER]
              Row(
                children: [
                  _buildUnitActionButton('ATTACK (A)', Icons.my_location, Colors.redAccent, () {}),
                  const SizedBox(width: 6),
                  _buildUnitActionButton('GUARD (G)', Icons.security, Colors.cyanAccent, () {}),
                  const SizedBox(width: 6),
                  _buildUnitActionButton('STOP (S)', Icons.stop, Colors.amberAccent, () {
                    unit.targetPosition = null;
                    unit.attackTargetId = null;
                    widget.onStateChanged();
                  }),
                ],
              ),
            ],
          ),
        ),
      ],
    );
  }

  Widget _buildUnitActionButton(String label, IconData icon, Color color, VoidCallback onTap) {
    return ElevatedButton.icon(
      style: ElevatedButton.styleFrom(
        backgroundColor: const Color(0xFF1E2836),
        foregroundColor: color,
        padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
      ),
      onPressed: onTap,
      icon: Icon(icon, size: 14),
      label: Text(label, style: const TextStyle(fontSize: 10, fontWeight: FontWeight.bold)),
    );
  }

  Widget _buildEvaCommandCard() {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Row(
          children: const [
            Icon(Icons.terminal, color: Color(0xFF00FF66), size: 14),
            SizedBox(width: 6),
            Text('EVA TACTICAL AUDIO FEED', style: TextStyle(color: Color(0xFF00FF66), fontWeight: FontWeight.bold, fontSize: 11)),
          ],
        ),
        const Divider(color: Colors.white12, height: 8),
        Expanded(
          child: ListView.builder(
            reverse: true,
            itemCount: widget.state.evaMessages.length,
            itemBuilder: (context, idx) {
              final msg = widget.state.evaMessages[idx];
              return Padding(
                padding: const EdgeInsets.only(bottom: 2),
                child: Text(
                  msg,
                  style: TextStyle(
                    fontSize: 10,
                    fontFamily: 'monospace',
                    color: msg.contains('ALERT') || msg.contains('WARNING')
                        ? Colors.redAccent
                        : msg.contains('SUPPLY')
                            ? const Color(0xFF00FF66)
                            : Colors.white70,
                  ),
                ),
              );
            },
          ),
        ),
      ],
    );
  }
}

class RadarPainter extends CustomPainter {
  final double sweepAngle;
  final List<LiveUnit> units;

  RadarPainter({required this.sweepAngle, required this.units});

  @override
  void paint(Canvas canvas, Size size) {
    final center = Offset(size.width / 2, size.height / 2);
    final radius = size.width / 2;

    // Crosshairs
    final gridPaint = Paint()
      ..color = const Color(0x3300FF66)
      ..strokeWidth = 1.0;
    canvas.drawLine(Offset(center.dx, 0), Offset(center.dx, size.height), gridPaint);
    canvas.drawLine(Offset(0, center.dy), Offset(size.width, center.dy), gridPaint);
    canvas.drawCircle(center, radius * 0.5, gridPaint..style = PaintingStyle.stroke);

    // Sweep cone
    final sweepPaint = Paint()
      ..shader = SweepGradient(
        center: FractionalOffset.center,
        startAngle: 0.0,
        endAngle: 2 * math.pi,
        colors: [
          Colors.transparent,
          const Color(0x0000FF66),
          const Color(0x6600FF66),
        ],
        stops: const [0.0, 0.75, 1.0],
        transform: GradientRotation(sweepAngle),
      ).createShader(Rect.fromCircle(center: center, radius: radius));

    canvas.drawCircle(center, radius, sweepPaint);

    // Units on Radar
    for (final u in units) {
      final normX = center.dx + ((u.position.dx - 600) / 1200.0) * radius;
      final normY = center.dy + ((u.position.dy - 400) / 800.0) * radius;

      canvas.drawCircle(
        Offset(normX, normY),
        u.isEnemy ? 2.5 : 2.0,
        Paint()..color = u.isEnemy ? Colors.redAccent : const Color(0xFF00FF66),
      );
    }
  }

  @override
  bool shouldRepaint(covariant RadarPainter oldDelegate) => true;
}
