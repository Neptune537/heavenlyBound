class SanitizedUiSnapshotDart {
  final double playerHealth;
  final double playerShield;
  final double aetherCores;
  final double naniteAlloy;
  final double powerGridLoad;
  final double timeOfDay;
  final int activeRadarBlips;
  final int currentWantedStars;
  final int frameCounter;

  const SanitizedUiSnapshotDart({
    required this.playerHealth,
    required this.playerShield,
    required this.aetherCores,
    required this.naniteAlloy,
    required this.powerGridLoad,
    required this.timeOfDay,
    required this.activeRadarBlips,
    required this.currentWantedStars,
    required this.frameCounter,
  });

  factory SanitizedUiSnapshotDart.defaultSanctum() {
    return const SanitizedUiSnapshotDart(
      playerHealth: 100.0,
      playerShield: 100.0,
      aetherCores: 500.0,
      naniteAlloy: 1000.0,
      powerGridLoad: 65.0,
      timeOfDay: 0.35,
      activeRadarBlips: 4,
      currentWantedStars: 0,
      frameCounter: 0,
    );
  }
}
