import 'package:flutter/foundation.dart';
import 'bridge.dart';
import 'gc_firewall.dart';

class FluoriteStateHub extends ChangeNotifier {
  SanitizedUiSnapshotDart _snapshot = SanitizedUiSnapshotDart.defaultSanctum();
  String _activeWeatherState = 'Ion Mist & Acid Rain';
  bool _stormActive = true;

  SanitizedUiSnapshotDart get snapshot => _snapshot;
  String get activeWeatherState => _activeWeatherState;
  bool get stormActive => _stormActive;

  void updateSnapshot(SanitizedUiSnapshotDart newSnapshot) {
    _snapshot = newSnapshot;
    notifyListeners();
  }

  void toggleStorm() {
    _stormActive = !_stormActive;
    _activeWeatherState = _stormActive ? 'Ion Mist & Acid Rain' : 'Clear Stratosphere';
    if (FluoriteBridge.instance.isAvailable) {
      FluoriteBridge.instance.setWeather(
        weatherType: _stormActive ? FluoriteWeatherType.ionStorm.value : FluoriteWeatherType.clear.value,
        intensity: _stormActive ? 0.85 : 0.0,
        windSpeed: _stormActive ? 45.0 : 0.0,
      );
    }
    notifyListeners();
  }

  void spendCores(double cost) {
    if (_snapshot.aetherCores >= cost) {
      _snapshot = SanitizedUiSnapshotDart(
        playerHealth: _snapshot.playerHealth,
        playerShield: _snapshot.playerShield,
        aetherCores: _snapshot.aetherCores - cost,
        naniteAlloy: _snapshot.naniteAlloy,
        powerGridLoad: _snapshot.powerGridLoad,
        timeOfDay: _snapshot.timeOfDay,
        activeRadarBlips: _snapshot.activeRadarBlips,
        currentWantedStars: _snapshot.currentWantedStars,
        frameCounter: _snapshot.frameCounter + 1,
      );
      notifyListeners();
    }
  }
}
