import 'dart:io';

void main() async {
  final unitsDir = Directory(r'C:\Users\blue-\projects\Beyond-All-Reason\units');
  final outFile = File(r'C:\Users\blue-\projects\my_fluorescent_game\fluorescent\packages\game_ui\lib\cnc\bar_database.dart');
  
  if (!unitsDir.existsSync()) {
    print('Units directory not found.');
    return;
  }

  final parsedUnits = <Map<String, dynamic>>[];
  final files = unitsDir.listSync(recursive: true).whereType<File>().where((f) => f.path.endsWith('.lua'));

  for (final file in files) {
    final content = await file.readAsString();
    final nameMatch = RegExp(r'name\s*=\s*"([^"]+)"').firstMatch(content);
    final hpMatch = RegExp(r'health\s*=\s*([0-9\.]+)').firstMatch(content);
    final costMatch = RegExp(r'metalcost\s*=\s*([0-9\.]+)').firstMatch(content);
    final energyMatch = RegExp(r'energycost\s*=\s*([0-9\.]+)').firstMatch(content);
    final speedMatch = RegExp(r'speed\s*=\s*([0-9\.]+)').firstMatch(content);

    final id = file.uri.pathSegments.last.replaceAll('.lua', '');
    final name = nameMatch?.group(1) ?? id.toUpperCase();
    
    if (hpMatch == null) continue;
    
    final hp = double.tryParse(hpMatch.group(1)!) ?? 100.0;
    final cost = double.tryParse(costMatch?.group(1) ?? energyMatch?.group(1) ?? '500') ?? 500.0;
    final speed = double.tryParse(speedMatch?.group(1) ?? '0.0') ?? 0.0;
    
    final isBuilding = speed == 0.0;

    if (!isBuilding) {
      final idLower = id.toLowerCase();
      final nameLower = name.toLowerCase();

      String factionCode = 'CncFaction.armada';
      if (idLower.startsWith('cor')) {
        factionCode = 'CncFaction.cortex';
      } else if (idLower.startsWith('leg')) {
        factionCode = 'CncFaction.legion';
      }

      String categoryCode = 'UnitCategory.vehicle';
      String iconCode = 'Icons.shield';
      if (nameLower.contains('bot') || nameLower.contains('kbot') || nameLower.contains('infantry') || 
          nameLower.contains('grunt') || nameLower.contains('peewee') || nameLower.contains('pawn') ||
          nameLower.contains('warrior') || nameLower.contains('raider') || nameLower.contains('walker') ||
          idLower.contains('pw') || idLower.contains('ak') || idLower.contains('rock') || idLower.contains('ham')) {
        categoryCode = 'UnitCategory.infantry';
        iconCode = 'Icons.smart_toy';
      } else if (nameLower.contains('plane') || nameLower.contains('gunship') || nameLower.contains('air') ||
                 nameLower.contains('bomber') || nameLower.contains('fighter') || nameLower.contains('drone') ||
                 idLower.contains('brawl') || idLower.contains('ca')) {
        categoryCode = 'UnitCategory.aircraft';
        iconCode = 'Icons.flight';
      }

      parsedUnits.add({
        'id': id,
        'name': name,
        'hp': hp,
        'cost': cost,
        'speed': speed * 10,
        'faction': factionCode,
        'category': categoryCode,
        'icon': iconCode,
      });
    }
  }

  final buffer = StringBuffer();
  buffer.writeln('// GENERATED CODE - DO NOT MODIFY BY HAND');
  buffer.writeln('import \'package:flutter/material.dart\';\n');
  buffer.writeln('import \'cnc_game_state.dart\';\n');
  buffer.writeln('class BarDatabase {');
  buffer.writeln('  static final List<CncUnitDef> units = [');

  for (final u in parsedUnits) {
    buffer.writeln('    CncUnitDef(');
    buffer.writeln('      id: \'${u['id']}\',');
    buffer.writeln('      displayName: \'${u['name'].replaceAll("'", "\\'")}\',');
    buffer.writeln('      faction: ${u['faction']},');
    buffer.writeln('      category: ${u['category']},');
    buffer.writeln('      cost: ${u['cost'].toInt()},');
    buffer.writeln('      buildTime: 5.0,');
    buffer.writeln('      maxHp: ${u['hp']},');
    buffer.writeln('      speed: ${u['speed']},');
    buffer.writeln('      range: 200.0,');
    buffer.writeln('      damage: 25.0,');
    buffer.writeln('      quote: "Command received.",');
    buffer.writeln('      icon: ${u['icon']},');
    buffer.writeln('    ),');
  }

  buffer.writeln('  ];');
  buffer.writeln('}');

  await outFile.writeAsString(buffer.toString());
  print('Successfully parsed ${parsedUnits.length} units into bar_database.dart');
}
