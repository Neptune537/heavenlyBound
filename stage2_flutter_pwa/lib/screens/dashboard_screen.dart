import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:provider/provider.dart';
import '../core/constants/app_constants.dart';
import '../core/network/websocket_client.dart';
import '../providers/auth_provider.dart';
import '../widgets/mmo_game_canvas.dart';
import 'dart:ui' as ui;

class DashboardScreen extends StatefulWidget {
  const DashboardScreen({super.key});

  @override
  State<DashboardScreen> createState() => _DashboardScreenState();
}

class _DashboardScreenState extends State<DashboardScreen> {
  bool _isMenuOpen = false;

  void _toggleMenu() {
    setState(() {
      _isMenuOpen = !_isMenuOpen;
    });
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      backgroundColor: AppConstants.backgroundDark,
      // Full screen gaming experience, no standard AppBar or BottomNavBar
      body: Stack(
        children: [
          // 1. The Core Game Engine Canvas
          const Positioned.fill(
            child: MmoGameCanvas(),
          ),

          // 2. HUD / Start Button (AAA Style)
          Positioned(
            top: 16,
            right: 16,
            child: SafeArea(
              child: IconButton(
                icon: const Icon(Icons.menu, color: Colors.white, size: 32),
                tooltip: 'Start Menu (Esc)',
                onPressed: _toggleMenu,
              ),
            ),
          ),

          // 3. The "Start Menu" Overlay
          if (_isMenuOpen)
            Positioned.fill(
              child: _buildStartMenu(context),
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
        color: Colors.black.withValues(alpha: 0.6),
        child: BackdropFilter(
          filter: ui.ImageFilter.blur(sigmaX: 8, sigmaY: 8),
          child: Center(
            child: GestureDetector(
              onTap: () {}, // Prevent tap from closing menu
              child: Container(
                width: 320,
                padding: const EdgeInsets.symmetric(vertical: 32, horizontal: 24),
                decoration: BoxDecoration(
                  color: AppConstants.backgroundDark.withValues(alpha: 0.8),
                  borderRadius: BorderRadius.circular(16),
                  border: Border.all(color: AppConstants.cyanNeon.withValues(alpha: 0.3)),
                  boxShadow: [
                    BoxShadow(color: AppConstants.cyanNeon.withValues(alpha: 0.1), blurRadius: 20),
                  ],
                ),
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    const Text(
                      'PAUSED',
                      style: TextStyle(
                        color: Colors.white,
                        fontSize: 24,
                        fontWeight: FontWeight.w900,
                        letterSpacing: 8.0,
                      ),
                    ),
                    const SizedBox(height: 8),
                    Container(height: 1, color: AppConstants.cyanNeon.withValues(alpha: 0.5)),
                    const SizedBox(height: 24),
                    
                    _buildMenuButton(context, 'RESUME', Icons.play_arrow, _toggleMenu),
                    const SizedBox(height: 12),
                    
                    // Connection Status inside menu
                    Container(
                      padding: const EdgeInsets.symmetric(vertical: 12),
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
