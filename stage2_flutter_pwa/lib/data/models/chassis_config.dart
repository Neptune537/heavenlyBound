enum CombatStance {
  seraphAscent,
  voidStalker,
  kineticBulwark,
  sentaiStriker,
  celestialOverdrive,
}

class ChassisPiece {
  final String id;
  final String slot; // Helm, Pauldrons, Cuirass, Gauntlets, Greaves, WingRig
  final String modelMesh;
  final String materialPreset; // ChromeVoid, GoldCelestial, ObsidianCarbon
  final double metallic;
  final double roughness;
  final double glowIntensity;
  final bool isEquipped;

  ChassisPiece({
    required this.id,
    required this.slot,
    required this.modelMesh,
    this.materialPreset = 'ChromeVoid',
    this.metallic = 0.9,
    this.roughness = 0.2,
    this.glowIntensity = 1.5,
    this.isEquipped = true,
  });

  ChassisPiece copyWith({
    String? id,
    String? slot,
    String? modelMesh,
    String? materialPreset,
    double? metallic,
    double? roughness,
    double? glowIntensity,
    bool? isEquipped,
  }) {
    return ChassisPiece(
      id: id ?? this.id,
      slot: slot ?? this.slot,
      modelMesh: modelMesh ?? this.modelMesh,
      materialPreset: materialPreset ?? this.materialPreset,
      metallic: metallic ?? this.metallic,
      roughness: roughness ?? this.roughness,
      glowIntensity: glowIntensity ?? this.glowIntensity,
      isEquipped: isEquipped ?? this.isEquipped,
    );
  }
}

class KineticChassisConfig {
  final String chassisId;
  final String name;
  final CombatStance activeStance;
  final List<ChassisPiece> pieces;
  final double cameraOrbitAngle;
  final double cameraElevation;
  final double coreResonanceOutput;

  KineticChassisConfig({
    required this.chassisId,
    required this.name,
    this.activeStance = CombatStance.seraphAscent,
    required this.pieces,
    this.cameraOrbitAngle = 0.0,
    this.cameraElevation = 0.15,
    this.coreResonanceOutput = 98.4,
  });

  factory KineticChassisConfig.defaultSentai() {
    return KineticChassisConfig(
      chassisId: "CHASSIS-SERAPH-V2",
      name: "Seraphim Mark-II Kinetic Aegis",
      activeStance: CombatStance.seraphAscent,
      pieces: [
        ChassisPiece(id: "CP-01", slot: "Cuirass", modelMesh: "cuirass_sentai_v2.glb", metallic: 0.95, roughness: 0.15),
        ChassisPiece(id: "CP-02", slot: "Helm", modelMesh: "visage_archon_v2.glb", metallic: 0.9, roughness: 0.2, glowIntensity: 2.0),
        ChassisPiece(id: "CP-03", slot: "Pauldrons", modelMesh: "pauldrons_heavy_v2.glb", metallic: 0.85, roughness: 0.3),
        ChassisPiece(id: "CP-04", slot: "WingRig", modelMesh: "wings_aether_thruster.glb", metallic: 0.8, roughness: 0.1, glowIntensity: 3.5),
        ChassisPiece(id: "CP-05", slot: "Gauntlets", modelMesh: "gauntlets_kinetic_v2.glb", metallic: 0.9, roughness: 0.25),
      ],
    );
  }

  KineticChassisConfig copyWith({
    String? chassisId,
    String? name,
    CombatStance? activeStance,
    List<ChassisPiece>? pieces,
    double? cameraOrbitAngle,
    double? cameraElevation,
    double? coreResonanceOutput,
  }) {
    return KineticChassisConfig(
      chassisId: chassisId ?? this.chassisId,
      name: name ?? this.name,
      activeStance: activeStance ?? this.activeStance,
      pieces: pieces ?? this.pieces,
      cameraOrbitAngle: cameraOrbitAngle ?? this.cameraOrbitAngle,
      cameraElevation: cameraElevation ?? this.cameraElevation,
      coreResonanceOutput: coreResonanceOutput ?? this.coreResonanceOutput,
    );
  }
}
