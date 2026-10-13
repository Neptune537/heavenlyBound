import 'package:flutter/material.dart';

/// Represents a standard HUD overlay menu adhering to Fluorite AAA standards.
class FluoritePopupMenu extends StatelessWidget {
  final VoidCallback? onNavigate;
  final VoidCallback? onSettings;
  final VoidCallback? onToggleHud;
  final VoidCallback? onExit;

  const FluoritePopupMenu({
    super.key,
    this.onNavigate,
    this.onSettings,
    this.onToggleHud,
    this.onExit,
  });

  @override
  Widget build(BuildContext context) {
    return Center(
      child: Material(
        color: const Color(0xFF07121F).withValues(alpha: 0.94),
        borderRadius: BorderRadius.circular(16),
        elevation: 8,
        child: Container(
          width: 320,
          padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 20),
          decoration: BoxDecoration(
            borderRadius: BorderRadius.circular(16),
            border: Border.all(color: Colors.cyanAccent, width: 2),
            boxShadow: [
              BoxShadow(
                color: Colors.cyan.withValues(alpha: 0.3),
                blurRadius: 16,
                spreadRadius: 2,
              ),
            ],
          ),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              Row(
                mainAxisAlignment: MainAxisAlignment.center,
                children: [
                  const Icon(Icons.shield_outlined,
                      color: Colors.cyanAccent, size: 22),
                  const SizedBox(width: 8),
                  const Flexible(
                    child: Text(
                      "FLUORITE MENU",
                      style: TextStyle(
                        color: Colors.cyanAccent,
                        fontSize: 18,
                        fontWeight: FontWeight.bold,
                        letterSpacing: 1.5,
                      ),
                      overflow: TextOverflow.ellipsis,
                    ),
                  ),
                ],
              ),
              const SizedBox(height: 8),
              Divider(color: Colors.cyan.withValues(alpha: 0.4)),
              ListTile(
                leading: const Icon(Icons.explore, color: Colors.cyanAccent),
                title: const Text("Navigate Network",
                    style: TextStyle(color: Colors.white)),
                subtitle: Text(
                  "Map & Relay routes",
                  style: TextStyle(
                      color: Colors.white.withValues(alpha: 0.6), fontSize: 12),
                ),
                onTap: onNavigate,
              ),
              ListTile(
                leading: const Icon(Icons.dashboard_customize,
                    color: Colors.cyanAccent),
                title: const Text("Toggle Tactical HUD",
                    style: TextStyle(color: Colors.white)),
                subtitle: Text(
                  "Visor & Dynamic reticle",
                  style: TextStyle(
                      color: Colors.white.withValues(alpha: 0.6), fontSize: 12),
                ),
                onTap: onToggleHud,
              ),
              ListTile(
                leading: const Icon(Icons.tune, color: Colors.cyanAccent),
                title: const Text("Settings & Hardware",
                    style: TextStyle(color: Colors.white)),
                subtitle: Text(
                  "XR & Automotive FFI",
                  style: TextStyle(
                      color: Colors.white.withValues(alpha: 0.6), fontSize: 12),
                ),
                onTap: onSettings,
              ),
              const SizedBox(height: 8),
              Divider(color: Colors.cyan.withValues(alpha: 0.3)),
              ListTile(
                leading: const Icon(Icons.exit_to_app, color: Colors.redAccent),
                title: const Text("Return to Overview",
                    style: TextStyle(color: Colors.redAccent)),
                onTap: onExit,
              ),
            ],
          ),
        ),
      ),
    );
  }
}
