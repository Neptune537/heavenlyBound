import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import '../core/constants/app_constants.dart';
import '../core/network/websocket_client.dart';
import '../providers/auth_provider.dart';
import '../widgets/mmo_game_canvas.dart';
import '../widgets/fluorite_view.dart';
import '../widgets/fluoridian_vector_globe.dart';
import 'dart:ui' as ui;

class DashboardScreen extends StatefulWidget {
  const DashboardScreen({super.key});

  @override
  State<DashboardScreen> createState() => _DashboardScreenState();
}

class _DashboardScreenState extends State<DashboardScreen> {
  final GlobalKey<MmoGameCanvasState> _canvasKey = GlobalKey<MmoGameCanvasState>();
  bool _isMenuOpen = false;
  bool _showFluoriteInspector = false;
  bool _showVectorGlobe = false;

  void _toggleMenu() {
    setState(() {
      _isMenuOpen = !_isMenuOpen;
    });
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      backgroundColor: AppConstants.backgroundDark,
      body: Stack(
        children: [
          // 1. Core Game Engine Canvas
          Positioned.fill(
            child: MmoGameCanvas(key: _canvasKey),
          ),

          // 2. Glowing Pause / Menu Button (Top-Right)
          Positioned(
            top: 16,
            right: 16,
            child: SafeArea(
              child: Material(
                color: Colors.transparent,
                child: InkWell(
                  onTap: _toggleMenu,
                  borderRadius: BorderRadius.circular(24),
                  child: Container(
                    padding: const EdgeInsets.all(10),
                    decoration: BoxDecoration(
                      color: Colors.black.withValues(alpha: 0.85),
                      shape: BoxShape.circle,
                      border: Border.all(color: AppConstants.cyanNeon, width: 2.0),
                      boxShadow: [
                        BoxShadow(color: AppConstants.cyanNeon.withValues(alpha: 0.35), blurRadius: 10),
                      ],
                    ),
                    child: const Icon(Icons.menu, color: AppConstants.cyanNeon, size: 28),
                  ),
                ),
              ),
            ),
          ),

          // 3. Consolidated Pause Menu Overlay
          if (_isMenuOpen)
            Positioned.fill(
              child: _buildStartMenu(context),
            ),

          // 4. Native Fluorite 3D Vulkan Inspection Overlay
          if (_showFluoriteInspector)
            Positioned.fill(
              child: Container(
                color: Colors.black.withValues(alpha: 0.90),
                padding: const EdgeInsets.all(20),
                child: SafeArea(
                  child: Column(
                    children: [
                      Row(
                        mainAxisAlignment: MainAxisAlignment.spaceBetween,
                        children: [
                          const Row(
                            children: [
                              Icon(Icons.view_in_ar, color: AppConstants.cyanNeon, size: 22),
                              SizedBox(width: 10),
                              Text(
                                "FLUORITE VULKAN 3D CHASSIS INSPECTOR",
                                style: TextStyle(color: AppConstants.cyanNeon, fontSize: 13, fontWeight: FontWeight.bold, letterSpacing: 1.2),
                              ),
                            ],
                          ),
                          IconButton(
                            icon: const Icon(Icons.close, color: Colors.white),
                            onPressed: () => setState(() => _showFluoriteInspector = false),
                          ),
                        ],
                      ),
                      const SizedBox(height: 12),
                      const Expanded(
                        child: FluoriteView(height: double.infinity, showControls: true),
                      ),
                    ],
                  ),
                ),
              ),
            ),

          // 5. Fluoridian 3D MapLibre Vector Globe Overlay
          if (_showVectorGlobe)
            Positioned.fill(
              child: Container(
                color: Colors.black,
                child: SafeArea(
                  child: Stack(
                    children: [
                      const FluoridianVectorGlobe(),
                      Positioned(
                        top: 16,
                        right: 16,
                        child: CircleAvatar(
                          backgroundColor: Colors.black.withValues(alpha: 0.8),
                          child: IconButton(
                            icon: const Icon(Icons.close, color: AppConstants.cyanNeon),
                            onPressed: () => setState(() => _showVectorGlobe = false),
                          ),
                        ),
                      ),
                      Positioned(
                        top: 16,
                        left: 16,
                        child: Container(
                          padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
                          decoration: BoxDecoration(
                            color: Colors.black.withValues(alpha: 0.85),
                            borderRadius: BorderRadius.circular(8),
                            border: Border.all(color: AppConstants.cyanNeon),
                          ),
                          child: const Row(
                            mainAxisSize: MainAxisSize.min,
                            children: [
                              Icon(Icons.public, color: AppConstants.cyanNeon, size: 18),
                              SizedBox(width: 8),
                              Text(
                                "FLUORIDIAN 3D VECTOR GLOBE (MAPLIBRE GL)",
                                style: TextStyle(color: Colors.white, fontSize: 11, fontWeight: FontWeight.bold, letterSpacing: 1.0),
                              ),
                            ],
                          ),
                        ),
                      ),
                    ],
                  ),
                ),
              ),
            ),
        ],
      ),
    );
  }

  Widget _buildStartMenu(BuildContext context) {
    final auth = context.watch<AuthProvider>();
    final ws = context.watch<WebSocketClient>();
    
    return GestureDetector(
      onTap: _toggleMenu,
      child: Container(
        color: Colors.black.withValues(alpha: 0.7),
        child: BackdropFilter(
          filter: ui.ImageFilter.blur(sigmaX: 8, sigmaY: 8),
          child: Center(
            child: GestureDetector(
              onTap: () {}, // Prevent tap inside from closing menu
              child: SingleChildScrollView(
                child: Container(
                  width: 340,
                  padding: const EdgeInsets.symmetric(vertical: 28, horizontal: 24),
                  decoration: BoxDecoration(
                    color: AppConstants.backgroundDark.withValues(alpha: 0.92),
                    borderRadius: BorderRadius.circular(16),
                    border: Border.all(color: AppConstants.cyanNeon.withValues(alpha: 0.4)),
                    boxShadow: [
                      BoxShadow(color: AppConstants.cyanNeon.withValues(alpha: 0.15), blurRadius: 20),
                    ],
                  ),
                  child: Column(
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      const Text(
                        'PAUSED',
                        style: TextStyle(
                          color: Colors.white,
                          fontSize: 22,
                          fontWeight: FontWeight.w900,
                          letterSpacing: 8.0,
                        ),
                      ),
                      const SizedBox(height: 6),
                      Container(height: 1, color: AppConstants.cyanNeon.withValues(alpha: 0.5)),
                      const SizedBox(height: 20),
                      
                      _buildMenuButton(context, 'RESUME', Icons.play_arrow, _toggleMenu),
                      const SizedBox(height: 10),

                      _buildMenuButton(context, 'C&C COMMAND BAR', Icons.view_sidebar, () {
                        _canvasKey.currentState?.toggleCncSidebar();
                        _toggleMenu();
                      }),
                      const SizedBox(height: 10),

                      _buildMenuButton(context, 'BUILDING DECK', Icons.architecture, () {
                        _canvasKey.currentState?.toggleBuildingDeck();
                        _toggleMenu();
                      }),
                      const SizedBox(height: 10),

                      _buildMenuButton(context, 'TACTICAL HUD', Icons.dashboard, () {
                        _canvasKey.currentState?.toggleTacticalHud();
                        _toggleMenu();
                      }),
                      const SizedBox(height: 10),

                      _buildMenuButton(context, 'TOGGLE 3D MODELS', Icons.view_in_ar, () {
                        _canvasKey.currentState?.toggle3dModels();
                        _toggleMenu();
                      }),
                      const SizedBox(height: 10),

                      _buildMenuButton(context, '3D ARMOR INSPECTOR', Icons.shield, () {
                        setState(() {
                          _showFluoriteInspector = true;
                          _isMenuOpen = false;
                        });
                      }),
                      const SizedBox(height: 10),

                      _buildMenuButton(context, 'FLUORIDIAN VECTOR GLOBE', Icons.public, () {
                        setState(() {
                          _showVectorGlobe = true;
                          _isMenuOpen = false;
                        });
                      }),
                      const SizedBox(height: 10),

                      _buildMenuButton(context, 'RE-CENTER ON JULES', Icons.my_location, () {
                        _canvasKey.currentState?.recenterOnPlayer();
                        _toggleMenu();
                      }),
                      const SizedBox(height: 16),
                      
                      // Connection Status inside menu
                      Container(
                        padding: const EdgeInsets.symmetric(vertical: 10),
                        child: Row(
                          mainAxisAlignment: MainAxisAlignment.center,
                          children: [
                            Icon(
                              ws.currentStatus == WsConnectionStatus.connected ? Icons.wifi : Icons.wifi_off,
                              color: ws.currentStatus == WsConnectionStatus.connected
                                  ? AppConstants.emeraldNeon
                                  : AppConstants.amberGold,
                              size: 16,
                            ),
                            const SizedBox(width: 8),
                            Text(
                              ws.currentStatus == WsConnectionStatus.connected ? 'CYAN NETWORK LIVE' : 'OFFLINE',
                              style: TextStyle(
                                color: ws.currentStatus == WsConnectionStatus.connected
                                    ? AppConstants.emeraldNeon
                                    : AppConstants.amberGold,
                                fontWeight: FontWeight.bold,
                                fontSize: 12,
                              ),
                            ),
                          ],
                        ),
                      ),
                      
                      const SizedBox(height: 12),
                      _buildMenuButton(context, 'SEVER LINK (LOGOUT)', Icons.logout, () {
                        _toggleMenu();
                        auth.signOut();
                      }, color: Colors.redAccent),
                    ],
                  ),
                ),
              ),
            ),
          ),
        ),
      ),
    );
  }

  Widget _buildMenuButton(BuildContext context, String title, IconData icon, VoidCallback onTap, {Color color = Colors.white}) {
    return InkWell(
      onTap: onTap,
      borderRadius: BorderRadius.circular(8),
      child: Container(
        padding: const EdgeInsets.symmetric(vertical: 16, horizontal: 16),
        decoration: BoxDecoration(
          color: Colors.white.withValues(alpha: 0.05),
          borderRadius: BorderRadius.circular(8),
          border: Border.all(color: color.withValues(alpha: 0.2)),
        ),
        child: Row(
          children: [
            Icon(icon, color: color, size: 20),
            const SizedBox(width: 16),
            Text(
              title,
              style: TextStyle(
                color: color,
                fontSize: 16,
                fontWeight: FontWeight.bold,
                letterSpacing: 2.0,
              ),
            ),
          ],
        ),
      ),
    );
  }
}
