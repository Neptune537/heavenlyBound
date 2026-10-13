import 'package:flutter/material.dart';
import 'fluorite_menu.dart';
import 'tactical_hud.dart';

/// Available visualization modes within the Cyan Network Dashboard.
enum ViewMode { overview, immersive, tactical }

/// Unified layout combining overview globe, immersive 3D/Auto view,
/// tactical HUD, and Fluorite menus.
class CyanDashboard extends StatefulWidget {
  final Widget globeWidget;
  final Widget immersiveAppWidget;
  final bool initialHudVisible;

  const CyanDashboard({
    super.key,
    required this.globeWidget,
    required this.immersiveAppWidget,
    this.initialHudVisible = true,
  });

  @override
  State<CyanDashboard> createState() => _CyanDashboardState();
}

class _CyanDashboardState extends State<CyanDashboard> {
  ViewMode _currentMode = ViewMode.overview;
  double _scale = 1.0;
  bool _showMenu = false;
  late bool _showHud;

  @override
  void initState() {
    super.initState();
    _showHud = widget.initialHudVisible;
  }

  void _handleScaleUpdate(ScaleUpdateDetails details) {
    setState(() {
      _scale = details.scale.clamp(1.0, 5.0);
      if (_scale > 3.0 && _currentMode == ViewMode.overview) {
        _currentMode = ViewMode.immersive;
      } else if (_scale < 1.5 && _currentMode != ViewMode.overview) {
        _currentMode = ViewMode.overview;
        _showMenu = false;
      }
    });
  }

  void _setMode(ViewMode mode) {
    setState(() {
      _currentMode = mode;
      _scale = mode == ViewMode.overview ? 1.0 : 3.5;
      _showMenu = false;
    });
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      backgroundColor: Colors.black,
      body: GestureDetector(
        onScaleUpdate: _handleScaleUpdate,
        onTap: () {
          if (_currentMode != ViewMode.overview) {
            setState(() {
              _showMenu = !_showMenu;
            });
          }
        },
        child: Stack(
          children: [
            AnimatedSwitcher(
              duration: const Duration(milliseconds: 400),
              child: _currentMode == ViewMode.overview
                  ? _buildOverview(context)
                  : _buildImmersiveOrTactical(context),
            ),

            // Top Navigation Control Bar
            Positioned(
              top: 40,
              left: 20,
              right: 20,
              child: _buildControlBar(),
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildControlBar() {
    return Row(
      mainAxisAlignment: MainAxisAlignment.spaceBetween,
      children: [
        // Mode Selector Pills
        Container(
          padding: const EdgeInsets.all(4),
          decoration: BoxDecoration(
            color: Colors.black.withValues(alpha: 0.7),
            borderRadius: BorderRadius.circular(24),
            border: Border.all(color: Colors.cyanAccent.withValues(alpha: 0.5)),
          ),
          child: Row(
            mainAxisSize: MainAxisSize.min,
            children: [
              _buildModeButton("Overview", ViewMode.overview),
              _buildModeButton("Immersive", ViewMode.immersive),
              _buildModeButton("Tactical", ViewMode.tactical),
            ],
          ),
        ),

        // Quick Actions
        Row(
          children: [
            if (_currentMode != ViewMode.overview) ...[
              IconButton(
                icon: Icon(
                  _showHud ? Icons.visibility : Icons.visibility_off,
                  color: Colors.cyanAccent,
                ),
                tooltip: "Toggle HUD",
                onPressed: () {
                  setState(() {
                    _showHud = !_showHud;
                  });
                },
              ),
              IconButton(
                icon: Icon(
                  _showMenu ? Icons.menu_open : Icons.menu,
                  color: Colors.cyanAccent,
                ),
                tooltip: "Fluorite Menu",
                onPressed: () {
                  setState(() {
                    _showMenu = !_showMenu;
                  });
                },
              ),
            ],
          ],
        ),
      ],
    );
  }

  Widget _buildModeButton(String label, ViewMode mode) {
    final isSelected = _currentMode == mode;
    return GestureDetector(
      onTap: () => _setMode(mode),
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 8),
        decoration: BoxDecoration(
          color: isSelected ? Colors.cyanAccent : Colors.transparent,
          borderRadius: BorderRadius.circular(20),
        ),
        child: Text(
          label,
          style: TextStyle(
            color: isSelected ? Colors.black : Colors.white70,
            fontSize: 12,
            fontWeight: FontWeight.bold,
          ),
        ),
      ),
    );
  }

  Widget _buildOverview(BuildContext context) {
    return Stack(
      key: const ValueKey("overview"),
      children: [
        Positioned.fill(
          child: Container(color: const Color(0xFF020713)),
        ),
        Center(
          child: Transform.scale(
            scale: _scale,
            child: SizedBox(
              width: 320,
              height: 320,
              child: widget.globeWidget,
            ),
          ),
        ),
        Positioned(
          bottom: 30,
          left: 20,
          right: 20,
          child: Text(
            "Pinch out or select mode above to enter Immersive XR view",
            style: TextStyle(
                color: Colors.white.withValues(alpha: 0.6), fontSize: 13),
            textAlign: TextAlign.center,
          ),
        ),
      ],
    );
  }

  Widget _buildImmersiveOrTactical(BuildContext context) {
    Widget content = widget.immersiveAppWidget;

    if (_showHud || _currentMode == ViewMode.tactical) {
      content = CyanTacticalHud(child: content);
    }

    return Stack(
      key: const ValueKey("immersive"),
      children: [
        Positioned.fill(child: content),
        if (_showMenu)
          Positioned.fill(
            child: Container(
              color: Colors.black.withValues(alpha: 0.65),
              child: FluoritePopupMenu(
                onToggleHud: () {
                  setState(() {
                    _showHud = !_showHud;
                  });
                },
                onExit: () => _setMode(ViewMode.overview),
              ),
            ),
          ),
      ],
    );
  }
}
