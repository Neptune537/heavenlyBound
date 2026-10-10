// lib/core/fluoderpod/fluoderpod_bridge_web.dart

import 'dart:typed_data';
import 'package:flutter/foundation.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

final fluoderpodBridgeProvider = Provider<FluoderpodBridge>((ref) => FluoderpodBridge());

class FluoderpodBridge {
  final int _textureId = -1;
  final bool _isInitialized = false;

  Future<bool> initialize({required int width, required int height}) async {
    return false;
  }
  
  void pan(double dx, double dy) {}
  void zoom(double scale) {}
  void raycast(double x, double y) {}

  void resize(int width, int height) {}

  void ingestBatch(Uint8List rawEntityData) {}

  int get textureId => _textureId;
  bool get isInitialized => _isInitialized;
}
