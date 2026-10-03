import os
import re
import json

def parse_lua_table(lua_content):
    """Very rudimentary parser for the specific BAR unit lua format"""
    # Remove comments
    lua_content = re.sub(r'--.*', '', lua_content)
    
    unit_data = {}
    
    # Extract keys and values inside the main table
    # Looking for lines like `health = 3700,` or `name = "Commander",`
    pattern = re.compile(r'^\s*([a-zA-Z0-9_]+)\s*=\s*(.+?)[,\n]', re.MULTILINE)
    
    for match in pattern.finditer(lua_content):
        key = match.group(1).strip()
        val = match.group(2).strip()
        
        # Clean up strings
        if val.startswith('"') and val.endswith('"'):
            val = val[1:-1]
        elif val.startswith("'") and val.endswith("'"):
            val = val[1:-1]
        elif val == 'true':
            val = True
        elif val == 'false':
            val = False
        else:
            try:
                val = float(val)
                if val.is_integer():
                    val = int(val)
            except ValueError:
                pass
                
        unit_data[key] = val
        
    return unit_data

def main():
    units_dir = r"C:\Users\blue-\projects\Beyond-All-Reason\units"
    out_file = r"C:\Users\blue-\projects\my_fluorescent_game\fluorescent\packages\game_ui\lib\cnc\bar_database.dart"
    
    parsed_units = []
    
    for filename in os.listdir(units_dir):
        if not filename.endswith('.lua'):
            continue
            
        filepath = os.path.join(units_dir, filename)
        with open(filepath, 'r', encoding='utf-8') as f:
            content = f.read()
            
        unit_data = parse_lua_table(content)
        if 'name' in unit_data and 'health' in unit_data:
            # It's a valid unit we can translate
            parsed_units.append({
                'id': filename.replace('.lua', ''),
                'name': unit_data.get('name', 'Unknown'),
                'health': unit_data.get('health', 100),
                'cost': unit_data.get('buildcostmetal', unit_data.get('buildcostenergy', 500)),
                'speed': unit_data.get('maxvelocity', 0.0) * 10,
                'sight_radius': unit_data.get('sightdistance', 200),
                'is_building': unit_data.get('builder', False) and unit_data.get('maxvelocity', 0.0) == 0,
            })

    # Generate Dart Code
    dart_code = '''// GENERATED CODE - DO NOT MODIFY BY HAND
import 'cnc_game_state.dart';

class BarDatabase {
  static final List<CncUnitDef> units = [
'''
    
    for u in parsed_units:
        if u['is_building']: continue # Skip buildings for the unit list for now
        
        dart_code += f'''    CncUnitDef(
      id: '{u["id"]}',
      displayName: '{u["name"].replace("'", "")}',
      faction: CncFaction.usa, // Placeholder
      category: UnitCategory.vehicle, // Placeholder
      cost: {int(u["cost"])},
      maxHp: {u["health"]}.0,
      speed: {u["speed"]}.0,
      turnRate: 0.1,
      radius: 12.0,
      range: 200.0,
      damage: 10.0,
      cooldown: 1.0,
      quote: "Ready",
    ),
'''

    dart_code += '''  ];
}
'''

    with open(out_file, 'w', encoding='utf-8') as f:
        f.write(dart_code)
        
    print(f"Successfully generated {out_file} with {len(parsed_units)} units.")

if __name__ == '__main__':
    main()
