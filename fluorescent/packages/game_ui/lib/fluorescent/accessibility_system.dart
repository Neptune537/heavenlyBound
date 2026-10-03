import 'package:flutter/material.dart';

class AccessibilityConfig extends ChangeNotifier {
  bool highContrastMode = false;
  double uiScale = 1.0;
  bool showSoundEffectCues = true;
  String currentSubtitleSpeaker = '';
  String currentSubtitleText = '';

  void toggleHighContrast() {
    highContrastMode = !highContrastMode;
    notifyListeners();
  }

  void setUiScale(double scale) {
    uiScale = scale.clamp(0.8, 1.5);
    notifyListeners();
  }

  void showSubtitle(String speaker, String text) {
    currentSubtitleSpeaker = speaker;
    currentSubtitleText = text;
    notifyListeners();
  }

  void clearSubtitle() {
    currentSubtitleSpeaker = '';
    currentSubtitleText = '';
    notifyListeners();
  }
}

class SubtitlePresenter extends StatelessWidget {
  final AccessibilityConfig config;

  const SubtitlePresenter({super.key, required this.config});

  @override
  Widget build(BuildContext context) {
    if (config.currentSubtitleText.isEmpty) {
      return const SizedBox.shrink();
    }

    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
      decoration: BoxDecoration(
        color: Colors.black.withAlpha(220),
        borderRadius: BorderRadius.circular(6),
        border: config.highContrastMode ? Border.all(color: Colors.yellowAccent, width: 2) : null,
      ),
      child: RichText(
        text: TextSpan(
          children: [
            if (config.currentSubtitleSpeaker.isNotEmpty)
              TextSpan(
                text: '${config.currentSubtitleSpeaker}: ',
                style: TextStyle(
                  color: config.highContrastMode ? Colors.yellowAccent : const Color(0xFF00FF9D),
                  fontWeight: FontWeight.bold,
                  fontSize: 13 * config.uiScale,
                ),
              ),
            TextSpan(
              text: config.currentSubtitleText,
              style: TextStyle(
                color: Colors.white,
                fontSize: 13 * config.uiScale,
              ),
            ),
          ],
        ),
      ),
    );
  }
}
