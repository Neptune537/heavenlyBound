import 'package:flutter/foundation.dart';
import '../data/models/chassis_config.dart';

class Fluorite3dProvider extends ChangeNotifier {
  KineticChassisConfig _config = KineticChassisConfig.defaultSentai();
  bool _isAutoRotating = true;
  double _zoomLevel = 1.0;

  KineticChassisConfig get config => _config;
  bool get isAutoRotating => _isAutoRotating;
  double get zoomLevel => _zoomLevel;
  CombatStance get currentStance => _config.activeStance;

  void updateOrbit(double deltaAngle, double deltaElevation) {
    _config = _config.copyWith(
      cameraOrbitAngle: (_config.cameraOrbitAngle + deltaAngle) % 360,
      cameraElevation: (_config.cameraElevation + deltaElevation).clamp(-1.0, 1.0),
    );
    notifyListeners();
  }

  void toggleAutoRotate() {
    _isAutoRotating = !_isAutoRotating;
    notifyListeners();
  }

  void setCombatStance(CombatStance stance) {
    _config = _config.copyWith(activeStance: stance);
    notifyListeners();
  }

  void toggleArmorPiece(String pieceId) {
    final updatedPieces = _config.pieces.map((p) {
      if (p.id == pieceId) {
        return p.copyWith(isEquipped: !p.isEquipped);
      }
      return p;
    }).toList();

    _config = _config.copyWith(pieces: updatedPieces);
    notifyListeners();
  }

  void updateZoom(double delta) {
    _zoomLevel = (_zoomLevel + delta).clamp(0.5, 2.5);
    notifyListeners();
  }
}
