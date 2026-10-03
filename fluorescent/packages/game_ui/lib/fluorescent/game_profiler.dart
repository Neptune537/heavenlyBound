import 'package:flutter/material.dart';

class GameProfilerHud extends StatelessWidget {
  final double fps;
  final double frameTimeMs;
  final int vramUsageMb;
  final int drawCalls;
  final VoidCallback? onShaderReload;

  const GameProfilerHud({
    super.key,
    required this.fps,
    required this.frameTimeMs,
    required this.vramUsageMb,
    required this.drawCalls,
    this.onShaderReload,
  });

  @override
  Widget build(BuildContext context) {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
      decoration: BoxDecoration(
        color: Colors.black.withAlpha(200),
        border: Border.all(color: Colors.white24),
        borderRadius: BorderRadius.circular(6),
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          _buildStat('FPS', fps.toStringAsFixed(1), fps >= 58 ? Colors.greenAccent : Colors.orangeAccent),
          const SizedBox(width: 12),
          _buildStat('FRAME', '${frameTimeMs.toStringAsFixed(1)}ms', frameTimeMs <= 16.7 ? Colors.greenAccent : Colors.redAccent),
          const SizedBox(width: 12),
          _buildStat('VRAM', '${vramUsageMb}MB', Colors.cyanAccent),
          const SizedBox(width: 12),
          _buildStat('DRAWS', drawCalls.toString(), Colors.white70),
          if (onShaderReload != null) ...[
            const SizedBox(width: 12),
            IconButton(
              icon: const Icon(Icons.refresh, color: Colors.cyanAccent, size: 16),
              tooltip: 'Hot-Reload Shaders',
              onPressed: onShaderReload,
              padding: EdgeInsets.zero,
              constraints: const BoxConstraints(),
            ),
          ],
        ],
      ),
    );
  }

  Widget _buildStat(String label, String value, Color color) {
    return Column(
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(label, style: const TextStyle(fontSize: 8, color: Colors.white54, fontFamily: 'monospace')),
        Text(value, style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: color, fontFamily: 'monospace')),
      ],
    );
  }
}
