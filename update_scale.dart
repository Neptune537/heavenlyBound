import 'dart:io';

void main() {
  final file = File('fluoderpod/lib/src/ui/cyan_globe.dart');
  String content = file.readAsStringSync();
  
  // Replace 10ft with 37ft
  content = content.replaceAll('10ft Titan', '37ft Titan');
  content = content.replaceAll('10-foot Titans', '37-foot Titans');
  
  // Update scale factor to be massive (e.g., from 2.5 to 5.5)
  content = content.replaceAll('node.isTitan ? ((z + 1.2) / 2.2) * 2.5 : (z + 1.2) / 2.2;', 'node.isTitan ? ((z + 1.2) / 2.2) * 5.5 : (z + 1.2) / 2.2;');
  
  // Also bump the icon size and blur radius for Titans to match their new size
  content = content.replaceAll('size: node.isTitan ? 16', 'size: node.isTitan ? 28');
  content = content.replaceAll('blurRadius: 8 + 4 * pulse', 'blurRadius: (node.isTitan ? 20 : 8) + (node.isTitan ? 12 : 4) * pulse');
  
  file.writeAsStringSync(content);
  print("Updated titans to 37 feet tall");
}
