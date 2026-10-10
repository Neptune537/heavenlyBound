import 'dart:io';

void main() {
  final file = File('fluoderpod/lib/src/ui/cyan_globe.dart');
  String content = file.readAsStringSync();
  
  // Quick regex replacement
  final regex = RegExp(r'List<Widget> _buildNodeMarker[\s\S]+?\];\s+?\}', multiLine: true);
  
  final newStr = '''List<Widget> _buildNodeMarker(CyanNode node, double sphereSize, double pulse) {
    // Project node position based on rotation & pitch
    double roamingLongOffset = 0.0;
    double roamingLatOffset = 0.0;
    if (node.isTitan) {
       final time = DateTime.now().millisecondsSinceEpoch / 1000.0;
       final speed = 0.8;
       roamingLongOffset = math.sin(time * speed + node.id.hashCode) * 90.0;
       roamingLatOffset = math.cos(time * speed * 0.6 + node.id.hashCode) * 30.0;
    }

    final effectiveLong = ((node.longitude + roamingLongOffset) * (math.pi / 180.0)) + _rotationAngle;
    final latRad = ((node.latitude + roamingLatOffset) * (math.pi / 180.0)) + _pitchAngle;

    // 3D sphere coordinate projection
    final x = math.cos(latRad) * math.sin(effectiveLong);
    final z = math.cos(latRad) * math.cos(effectiveLong);
    final y = -math.sin(latRad);

    // Front-facing check (z > -0.2 is visible)
    if (z < -0.2) return [];

    final isSelected = widget.selectedNodeId == node.id;
    final scale = node.isTitan ? ((z + 1.2) / 2.2) * 2.5 : (z + 1.2) / 2.2;
    final alpha = (z + 0.2).clamp(0.0, 1.0);

    final radius = (sphereSize / 2) * 0.75;
    final posX = (sphereSize / 2) + (x * radius);
    final posY = (sphereSize / 2) + (y * radius);

    Color titanColor = Colors.deepPurple;
    IconData titanIcon = Icons.warning_amber_rounded;
    if (node.titanElement == 'Flame' || node.titanElement == 'Radiance') {
      titanColor = Colors.orangeAccent;
      titanIcon = Icons.local_fire_department;
    } else if (node.titanElement == 'Tide') {
      titanColor = Colors.blueAccent;
      titanIcon = Icons.water_drop;
    } else if (node.titanElement == 'Storm' || node.titanElement == 'Gale') {
      titanColor = Colors.yellowAccent;
      titanIcon = Icons.storm;
    } else if (node.titanElement == 'Shadow') {
      titanColor = Colors.purpleAccent;
      titanIcon = Icons.nights_stay;
    }

    return [
      Positioned(
        left: posX - 14,
        top: posY - 14,
        child: Opacity(
          opacity: alpha,
          child: Transform.scale(
            scale: scale,
            child: GestureDetector(
              onTap: () => widget.onNodeSelected?.call(node),
              child: Tooltip(
                message: '\${node.isHomebase ? "★ HOMEBASE ★ " : ""}\${node.name} \${node.isTitan ? "TITAN" : "(\${node.latencyMs}ms)"}',
                child: Container(
                  padding: const EdgeInsets.all(4),
                  decoration: BoxDecoration(
                    shape: BoxShape.circle,
                    color: node.isTitan ? titanColor.withValues(alpha: 0.8) : node.isHomebase
                        ? Colors.amberAccent
                        : isSelected
                            ? Colors.cyanAccent
                            : Colors.blue.shade800,
                    border: Border.all(
                      color: node.isTitan ? Colors.red : Colors.white,
                      width: isSelected || node.isHomebase || node.isTitan ? 2.0 : 1.0,
                    ),
                    boxShadow: [
                      BoxShadow(
                        color: (node.isTitan ? titanColor : node.isHomebase
                                ? Colors.amber
                                : isSelected
                                    ? Colors.cyanAccent
                                    : Colors.cyan)
                            .withValues(alpha: 0.6),
                        blurRadius: 8 + 4 * pulse,
                        spreadRadius: 2,
                      ),
                    ],
                  ),
                  child: Icon(
                    node.isTitan ? titanIcon : node.isHomebase ? Icons.star : Icons.circle,
                    size: node.isTitan ? 16 : node.isHomebase ? 14 : isSelected ? 12 : 8,
                    color: node.isTitan ? Colors.white : node.isHomebase
                        ? Colors.black87
                        : node.isOnline
                            ? Colors.white
                            : Colors.redAccent,
                  ),
                ),
              ),
            ),
          ),
        ),
      ),
    ];
  }''';

  if (regex.hasMatch(content)) {
    content = content.replaceFirst(regex, newStr);
    file.writeAsStringSync(content);
    print("Successfully replaced _buildNodeMarker");
  } else {
    print("Could not find _buildNodeMarker match");
  }
}
