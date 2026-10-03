// lib/cnc/cnc_main_menu.dart
import 'dart:math' as math;
import 'package:flutter/material.dart';
import 'cnc_game_state.dart';

enum MenuState { main, skirmishSetup }

class CncMainMenuScreen extends StatefulWidget {
  final Function(CncFaction faction, int startingCredits) onStartGame;
  final VoidCallback? onResumeGame;
  final bool hasActiveGame;

  const CncMainMenuScreen({
    super.key,
    required this.onStartGame,
    this.onResumeGame,
    this.hasActiveGame = false,
  });

  @override
  State<CncMainMenuScreen> createState() => _CncMainMenuScreenState();
}

class _CncMainMenuScreenState extends State<CncMainMenuScreen> with SingleTickerProviderStateMixin {
  MenuState _state = MenuState.main;
  CncFaction _selectedFaction = CncFaction.usa;
  int _startingCredits = 10000;
  String _selectedMap = 'Tournament Desert';

  late AnimationController _radarController;

  @override
  void initState() {
    super.initState();
    _radarController = AnimationController(vsync: this, duration: const Duration(seconds: 4))..repeat();
  }

  @override
  void dispose() {
    _radarController.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      backgroundColor: const Color(0xFF090D13),
      body: Stack(
        fit: StackFit.expand,
        children: [
          // 1. Tactical Military Background with Animated Radar Sweep
          CustomPaint(
            size: Size.infinite,
            painter: MainMenuBackgroundPainter(animation: _radarController),
          ),

          // 2. Menu Content
          Center(
            child: _state == MenuState.main ? _buildMainMenu() : _buildSkirmishSetup(),
          ),

          // 3. Version & Engine Footer
          Positioned(
            bottom: 16,
            left: 24,
            right: 24,
            child: SingleChildScrollView(
              scrollDirection: Axis.horizontal,
              child: Row(
                mainAxisAlignment: MainAxisAlignment.spaceBetween,
                children: const [
                  Text(
                    'FLUORIDIAN SAGE ENGINE v1.4 | VULKAN 1.3 MESH SHADER CORE',
                    style: TextStyle(color: Colors.white38, fontSize: 10, fontFamily: 'monospace', letterSpacing: 1.0),
                  ),
                  SizedBox(width: 24),
                  Text(
                    'COMMAND & CONQUER GENERALS (RUST REWRITE)',
                    style: TextStyle(color: Colors.cyanAccent, fontSize: 10, fontFamily: 'monospace', fontWeight: FontWeight.bold),
                  ),
                ],
              ),
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildMainMenu() {
    return Container(
      width: 480,
      padding: const EdgeInsets.symmetric(horizontal: 32, vertical: 36),
      decoration: BoxDecoration(
        color: const Color(0xE60D141E),
        borderRadius: BorderRadius.circular(8),
        border: Border.all(color: const Color(0xFF2C3E50), width: 2),
        boxShadow: const [
          BoxShadow(color: Colors.black87, blurRadius: 24, spreadRadius: 4),
        ],
      ),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          // Title Banner
          Row(
            mainAxisAlignment: MainAxisAlignment.center,
            children: const [
              Icon(Icons.precision_manufacturing, color: Color(0xFF00FF9D), size: 28),
              SizedBox(width: 10),
              Text(
                'FLUORESCENT RTS',
                style: TextStyle(
                  fontSize: 20,
                  fontWeight: FontWeight.w900,
                  letterSpacing: 2.0,
                  color: Colors.white,
                ),
              ),
            ],
          ),
          const SizedBox(height: 4),
          const Text(
            'COMMAND & BEYOND ALL REASON',
            style: TextStyle(
              fontSize: 13,
              fontWeight: FontWeight.bold,
              letterSpacing: 2.5,
              color: Color(0xFF00E5FF),
              fontFamily: 'monospace',
            ),
          ),
          const SizedBox(height: 24),
          const Divider(color: Color(0xFF2C3E50), height: 1),
          const SizedBox(height: 24),

          // Menu Buttons
          if (widget.hasActiveGame && widget.onResumeGame != null) ...[
            _buildHighlightMenuButton('RESUME ACTIVE BATTLE', Icons.play_circle_filled, widget.onResumeGame!),
            const SizedBox(height: 12),
          ],
          _buildMenuButton('SINGLE PLAYER / SKIRMISH (NEW GAME)', Icons.play_arrow, () {
            setState(() => _state = MenuState.skirmishSetup);
          }),
          const SizedBox(height: 12),
          _buildMenuButton('CAMPAIGN', Icons.military_tech, () {
            setState(() => _state = MenuState.skirmishSetup);
          }),
          const SizedBox(height: 12),
          _buildMenuButton('MULTIPLAYER (LAN / ONLINE)', Icons.hub, () {}),
          const SizedBox(height: 12),
          _buildMenuButton('OPTIONS (AUDIO & VULKAN)', Icons.settings, () {}),
          const SizedBox(height: 12),
          _buildMenuButton('EXIT TO DESKTOP', Icons.power_settings_new, () {}),
        ],
      ),
    );
  }

  Widget _buildSkirmishSetup() {
    return Container(
      width: 720,
      padding: const EdgeInsets.symmetric(horizontal: 32, vertical: 24),
      decoration: BoxDecoration(
        color: const Color(0xEE0D141E),
        borderRadius: BorderRadius.circular(8),
        border: Border.all(color: const Color(0xFF00E5FF), width: 1.5),
        boxShadow: const [
          BoxShadow(color: Colors.black87, blurRadius: 28, spreadRadius: 4),
        ],
      ),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              const Text(
                'SKIRMISH BATTLE SETUP',
                style: TextStyle(fontSize: 18, fontWeight: FontWeight.w900, letterSpacing: 1.5, color: Color(0xFF00FF9D)),
              ),
              IconButton(
                icon: const Icon(Icons.arrow_back, color: Colors.white70),
                onPressed: () => setState(() => _state = MenuState.main),
              ),
            ],
          ),
          const Divider(color: Color(0xFF2C3E50), height: 16),
          const SizedBox(height: 8),

          // 1. Select Faction - 2 rows for all 6 factions (BAR + C&C)
          const Text('SELECT FACTION (BEYOND ALL REASON + C&C GENERALS):', style: TextStyle(color: Colors.white54, fontSize: 11, fontWeight: FontWeight.bold, fontFamily: 'monospace')),
          const SizedBox(height: 8),
          Row(
            children: [
              _buildFactionCard(CncFaction.armada, 'ARMADA (BAR)', Icons.smart_toy, const Color(0xFF00FFCC)),
              const SizedBox(width: 8),
              _buildFactionCard(CncFaction.cortex, 'CORTEX (BAR)', Icons.memory, const Color(0xFFFF9100)),
              const SizedBox(width: 8),
              _buildFactionCard(CncFaction.legion, 'LEGION (BAR)', Icons.hub, const Color(0xFFD500F9)),
            ],
          ),
          const SizedBox(height: 8),
          Row(
            children: [
              _buildFactionCard(CncFaction.usa, 'USA VANGUARD', Icons.shield, const Color(0xFF00E5FF)),
              const SizedBox(width: 8),
              _buildFactionCard(CncFaction.china, 'CHINA REPUBLIC', Icons.star, const Color(0xFFFF5252)),
              const SizedBox(width: 8),
              _buildFactionCard(CncFaction.gla, 'GLA CELL', Icons.security, const Color(0xFF7CB342)),
            ],
          ),
          const SizedBox(height: 16),

          // 2. Map & Starting Funds
          Row(
            children: [
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    const Text('BATTLEFIELD MAP:', style: TextStyle(color: Colors.white54, fontSize: 11, fontWeight: FontWeight.bold, fontFamily: 'monospace')),
                    const SizedBox(height: 6),
                    Container(
                      padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
                      decoration: BoxDecoration(
                        color: const Color(0xFF16212E),
                        borderRadius: BorderRadius.circular(4),
                        border: Border.all(color: Colors.white24),
                      ),
                      child: Row(
                        children: [
                          const Icon(Icons.map, size: 16, color: Colors.cyanAccent),
                          const SizedBox(width: 8),
                          Text(_selectedMap, style: const TextStyle(color: Colors.white, fontSize: 12, fontWeight: FontWeight.bold)),
                        ],
                      ),
                    ),
                  ],
                ),
              ),
              const SizedBox(width: 20),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    const Text('STARTING CREDITS:', style: TextStyle(color: Colors.white54, fontSize: 11, fontWeight: FontWeight.bold, fontFamily: 'monospace')),
                    const SizedBox(height: 6),
                    Container(
                      padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
                      decoration: BoxDecoration(
                        color: const Color(0xFF16212E),
                        borderRadius: BorderRadius.circular(4),
                        border: Border.all(color: Colors.white24),
                      ),
                      child: Row(
                        children: [
                          const Icon(Icons.attach_money, size: 16, color: Color(0xFF00FF66)),
                          const SizedBox(width: 4),
                          Text('\$$_startingCredits', style: const TextStyle(color: Color(0xFF00FF66), fontSize: 13, fontWeight: FontWeight.bold, fontFamily: 'monospace')),
                        ],
                      ),
                    ),
                  ],
                ),
              ),
            ],
          ),
          const SizedBox(height: 20),

          // 3. Launch Battle Button
          SizedBox(
            width: double.infinity,
            height: 48,
            child: ElevatedButton.icon(
              style: ElevatedButton.styleFrom(
                backgroundColor: const Color(0xFF00A36C),
                foregroundColor: Colors.white,
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(4)),
                elevation: 6,
              ),
              onPressed: () {
                widget.onStartGame(_selectedFaction, _startingCredits);
              },
              icon: const Icon(Icons.rocket_launch, size: 20),
              label: Text(
                widget.hasActiveGame ? 'RESUME / REINFORCE ACTIVE BATTLE' : 'COMMENCE BATTLE',
                style: const TextStyle(fontWeight: FontWeight.w900, fontSize: 13, letterSpacing: 1.5),
              ),
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildFactionCard(CncFaction faction, String title, IconData icon, Color color) {
    final isSelected = _selectedFaction == faction;
    return Expanded(
      child: InkWell(
        onTap: () => setState(() => _selectedFaction = faction),
        child: Container(
          padding: const EdgeInsets.all(12),
          decoration: BoxDecoration(
            color: isSelected ? color.withValues(alpha: 0.18) : const Color(0xFF131B26),
            borderRadius: BorderRadius.circular(6),
            border: Border.all(
              color: isSelected ? color : Colors.white12,
              width: isSelected ? 2 : 1,
            ),
          ),
          child: Column(
            children: [
              Icon(icon, color: color, size: 28),
              const SizedBox(height: 8),
              Text(
                title,
                textAlign: TextAlign.center,
                style: TextStyle(
                  color: isSelected ? Colors.white : Colors.white60,
                  fontWeight: FontWeight.bold,
                  fontSize: 10,
                  letterSpacing: 0.5,
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }

  Widget _buildHighlightMenuButton(String label, IconData icon, VoidCallback onTap) {
    return SizedBox(
      width: double.infinity,
      height: 48,
      child: ElevatedButton.icon(
        style: ElevatedButton.styleFrom(
          backgroundColor: const Color(0xFF00E5FF),
          foregroundColor: const Color(0xFF090D13),
          alignment: Alignment.centerLeft,
          padding: const EdgeInsets.symmetric(horizontal: 18),
          elevation: 6,
          shape: RoundedRectangleBorder(
            borderRadius: BorderRadius.circular(4),
            side: const BorderSide(color: Color(0xFF00FF9D), width: 2),
          ),
        ),
        onPressed: onTap,
        icon: Icon(icon, size: 22, color: const Color(0xFF090D13)),
        label: Text(
          label,
          style: const TextStyle(fontWeight: FontWeight.w900, fontSize: 13, letterSpacing: 1.5),
        ),
      ),
    );
  }

  Widget _buildMenuButton(String label, IconData icon, VoidCallback onTap) {
    return SizedBox(
      width: double.infinity,
      height: 44,
      child: ElevatedButton.icon(
        style: ElevatedButton.styleFrom(
          backgroundColor: const Color(0xFF1A2636),
          foregroundColor: Colors.white,
          alignment: Alignment.centerLeft,
          padding: const EdgeInsets.symmetric(horizontal: 18),
          shape: RoundedRectangleBorder(
            borderRadius: BorderRadius.circular(4),
            side: const BorderSide(color: Color(0xFF2E4057)),
          ),
        ),
        onPressed: onTap,
        icon: Icon(icon, size: 18, color: const Color(0xFF00FF9D)),
        label: Text(
          label,
          style: const TextStyle(fontWeight: FontWeight.bold, fontSize: 12, letterSpacing: 1.2),
        ),
      ),
    );
  }
}

class MainMenuBackgroundPainter extends CustomPainter {
  final Animation<double> animation;

  MainMenuBackgroundPainter({required this.animation}) : super(repaint: animation);

  @override
  void paint(Canvas canvas, Size size) {
    // Top-to-bottom dark military gradient
    final bgPaint = Paint()
      ..shader = const LinearGradient(
        begin: Alignment.topCenter,
        end: Alignment.bottomCenter,
        colors: [Color(0xFF0D1520), Color(0xFF06090E)],
      ).createShader(Rect.fromLTWH(0, 0, size.width, size.height));
    canvas.drawRect(Rect.fromLTWH(0, 0, size.width, size.height), bgPaint);

    // Global tactical coordinate grid
    final gridPaint = Paint()
      ..color = const Color(0x1400E5FF)
      ..strokeWidth = 1.0;
    const spacing = 48.0;
    for (double x = 0; x < size.width; x += spacing) {
      canvas.drawLine(Offset(x, 0), Offset(x, size.height), gridPaint);
    }
    for (double y = 0; y < size.height; y += spacing) {
      canvas.drawLine(Offset(0, y), Offset(size.width, y), gridPaint);
    }

    // Rotating Radar Sweep in background
    final center = Offset(size.width * 0.5, size.height * 0.45);
    final sweepAngle = animation.value * 2 * math.pi;
    final sweepPaint = Paint()
      ..shader = SweepGradient(
        center: FractionalOffset(center.dx / size.width, center.dy / size.height),
        startAngle: 0.0,
        endAngle: 2 * math.pi,
        colors: [
          Colors.transparent,
          const Color(0x0000FF9D),
          const Color(0x2200FF9D),
        ],
        stops: const [0.0, 0.75, 1.0],
        transform: GradientRotation(sweepAngle),
      ).createShader(Rect.fromCircle(center: center, radius: 400));

    canvas.drawCircle(center, 400, sweepPaint);
  }

  @override
  bool shouldRepaint(covariant MainMenuBackgroundPainter oldDelegate) => true;
}
