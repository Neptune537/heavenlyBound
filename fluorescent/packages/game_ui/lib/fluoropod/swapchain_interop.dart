import 'package:flutter/material.dart';

/// Tracks GPU timeline semaphores without blocking the Flutter UI isolate
class TimelineSemaphoreTracker extends ChangeNotifier {
  int _currentTimelineValue = 0;
  int _lastPresentedValue = 0;

  int get currentTimelineValue => _currentTimelineValue;
  int get lastPresentedValue => _lastPresentedValue;
  bool get hasNewFrame => _currentTimelineValue > _lastPresentedValue;

  void notifyGpuSignaled(int timelineValue) {
    if (timelineValue > _currentTimelineValue) {
      _currentTimelineValue = timelineValue;
      notifyListeners();
    }
  }

  void markPresented() {
    _lastPresentedValue = _currentTimelineValue;
  }
}

/// Zero-copy Texture View widget consuming native Vulkan swapchain textures
class FluorescentTextureView extends StatelessWidget {
  final int textureId;
  final Widget? fallback;

  const FluorescentTextureView({
    super.key,
    required this.textureId,
    this.fallback,
  });

  @override
  Widget build(BuildContext context) {
    if (textureId <= 0) {
      return fallback ?? const SizedBox.expand();
    }
    return Texture(
      textureId: textureId,
      filterQuality: FilterQuality.medium,
    );
  }
}
