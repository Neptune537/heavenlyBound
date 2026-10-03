import 'package:flutter/material.dart';

class NarrativeDeckPanel extends StatelessWidget {
  final String activeDirective;
  final List<String> codexLogs;

  const NarrativeDeckPanel({
    super.key,
    required this.activeDirective,
    required this.codexLogs,
  });

  @override
  Widget build(BuildContext context) {
    return Container(
      width: 320,
      padding: const EdgeInsets.all(12),
      decoration: BoxDecoration(
        color: const Color(0xEE0A121D),
        borderRadius: BorderRadius.circular(8),
        border: Border.all(color: const Color(0xFF00E5FF).withAlpha(100)),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        mainAxisSize: MainAxisSize.min,
        children: [
          Row(
            children: const [
              Icon(Icons.assignment, color: Color(0xFF00E5FF), size: 16),
              SizedBox(width: 8),
              Text('MISSION DIRECTIVE', style: TextStyle(fontWeight: FontWeight.bold, fontSize: 12, letterSpacing: 1.1)),
            ],
          ),
          const SizedBox(height: 6),
          Text(activeDirective, style: const TextStyle(fontSize: 11, color: Colors.white70)),
          const Divider(color: Colors.white24, height: 16),
          const Text('EPISODIC INTEL FEED', style: TextStyle(fontSize: 10, color: Colors.white38, fontFamily: 'monospace')),
          const SizedBox(height: 6),
          ...codexLogs.map((log) => Padding(
            padding: const EdgeInsets.only(bottom: 4),
            child: Text('• $log', style: const TextStyle(fontSize: 10, fontFamily: 'monospace', color: Colors.cyanAccent)),
          )),
        ],
      ),
    );
  }
}
