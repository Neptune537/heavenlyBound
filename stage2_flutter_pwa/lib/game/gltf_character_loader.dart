import 'dart:async';
import 'package:flutter/services.dart';
import 'package:flutter/foundation.dart';

/// Character Animation States mapped to Mixamo / VRoid clip names
enum CharacterAnimationState {
  idle,
  run,
  walk,
  attackPrimary,
  nirvanaKick,
  dragonPalm,
  galeSweep,
  shadowDash,
  airLeap,
  hitReact,
  death,
}

class AnimationClipBinding {
  final String clipName; // e.g. "mixamo.com/Martial_Nirvana_Kick"
  final double speed;
  final bool loop;
  final double hitFrameTime; // Timestamp in seconds where the damage frame hits

  const AnimationClipBinding({
    required this.clipName,
    this.speed = 1.0,
    this.loop = false,
    this.hitFrameTime = 0.25,
  });
}

class CharacterModelConfig {
  final String id;
  final String name;
  final String glbAssetPath;
  final Map<CharacterAnimationState, AnimationClipBinding> animations;
  final double modelScale;
  final double shadowRadius;

  const CharacterModelConfig({
    required this.id,
    required this.name,
    required this.glbAssetPath,
    required this.animations,
    this.modelScale = 1.0,
    this.shadowRadius = 1.2,
  });

  /// Default configuration for tritonSama (VRoid Studio -> Mixamo -> GLB)
  static CharacterModelConfig defaultHero() {
    return const CharacterModelConfig(
      id: "HERO_TRITONSAMA",
      name: "tritonSama // Astral Vanguard",
      glbAssetPath: "assets/models/characters/hero.glb",
      modelScale: 1.0,
      animations: {
        CharacterAnimationState.idle: AnimationClipBinding(clipName: "Idle_Wuxia_Ready", loop: true),
        CharacterAnimationState.run: AnimationClipBinding(clipName: "Sprint_Martial", loop: true, speed: 1.2),
        CharacterAnimationState.attackPrimary: AnimationClipBinding(clipName: "Slash_Crescent_Combo", hitFrameTime: 0.18),
        CharacterAnimationState.nirvanaKick: AnimationClipBinding(clipName: "Martial_Nirvana_Kick", hitFrameTime: 0.28),
        CharacterAnimationState.dragonPalm: AnimationClipBinding(clipName: "Chi_Dragon_Palm", hitFrameTime: 0.20),
        CharacterAnimationState.galeSweep: AnimationClipBinding(clipName: "Low_Gale_Sweep", hitFrameTime: 0.24),
        CharacterAnimationState.shadowDash: AnimationClipBinding(clipName: "Dodge_Shadow_Dash", speed: 1.5),
        CharacterAnimationState.airLeap: AnimationClipBinding(clipName: "Air_Leap_Ascent"),
        CharacterAnimationState.hitReact: AnimationClipBinding(clipName: "Stagger_Hit"),
        CharacterAnimationState.death: AnimationClipBinding(clipName: "Defeat_Fall"),
      },
    );
  }

  /// Default configuration for Boar Fiend Boss (Mixamo Demon / Minotaur -> GLB)
  static CharacterModelConfig defaultBoss() {
    return const CharacterModelConfig(
      id: "BOSS_BOAR_FIEND",
      name: "Boar Fiend's Bullface Fiend Slave",
      glbAssetPath: "assets/models/monsters/bullface_fiend.glb",
      modelScale: 1.8,
      animations: {
        CharacterAnimationState.idle: AnimationClipBinding(clipName: "Demon_Roar_Idle", loop: true),
        CharacterAnimationState.run: AnimationClipBinding(clipName: "Bull_Charge_Run", loop: true, speed: 1.1),
        CharacterAnimationState.attackPrimary: AnimationClipBinding(clipName: "Cleaver_Heavy_Slash", hitFrameTime: 0.35),
        CharacterAnimationState.hitReact: AnimationClipBinding(clipName: "Demon_Hit_Flinch"),
        CharacterAnimationState.death: AnimationClipBinding(clipName: "Demon_Death_Collapse"),
      },
    );
  }
}

/// Manages loading GLTF/GLB files, checking asset presence, and binding to Fluorite / Filament
class GltfCharacterLoader {
  static final Map<String, Uint8List> _assetCache = {};

  /// Preloads and parses a GLB asset buffer from Flutter root bundle
  static Future<Uint8List?> loadGlbAsset(String assetPath) async {
    if (_assetCache.containsKey(assetPath)) {
      return _assetCache[assetPath];
    }

    try {
      final ByteData data = await rootBundle.load(assetPath);
      final Uint8List bytes = data.buffer.asUint8List();
      _assetCache[assetPath] = bytes;
      debugPrint('[GltfLoader] Successfully loaded GLB: $assetPath (${bytes.lengthInBytes} bytes)');
      return bytes;
    } catch (e) {
      // In early development before VRoid GLB is placed in assets folder,
      // loader reports fallback status gracefully.
      debugPrint('[GltfLoader] Asset not yet dropped into "$assetPath". Falling back to Fluorite procedural mesh: $e');
      return null;
    }
  }

  /// Checks whether a production GLB is present in the filesystem/bundle
  static Future<bool> hasGlbAsset(String assetPath) async {
    try {
      await rootBundle.load(assetPath);
      return true;
    } catch (_) {
      return false;
    }
  }
}

/// State machine controller managing smooth cross-fades between Mixamo animations
class SkeletalAnimationController extends ChangeNotifier {
  final CharacterModelConfig config;
  CharacterAnimationState _currentState = CharacterAnimationState.idle;
  CharacterAnimationState? _previousState;
  double _crossFadeWeight = 1.0;
  double _playbackTime = 0.0;
  bool _isAnimationLocked = false;

  SkeletalAnimationController({required this.config});

  CharacterAnimationState get currentState => _currentState;
  CharacterAnimationState? get previousState => _previousState;
  double get playbackTime => _playbackTime;
  bool get isAnimationLocked => _isAnimationLocked;

  /// Plays an animation state with cross-fading and hit-frame callbacks
  void playState(
    CharacterAnimationState newState, {
    double fadeDuration = 0.15,
    VoidCallback? onHitFrame,
    VoidCallback? onComplete,
  }) {
    if (_currentState == newState && config.animations[newState]?.loop == true) {
      return;
    }

    _previousState = _currentState;
    _currentState = newState;
    _playbackTime = 0.0;
    _crossFadeWeight = 0.0;

    final binding = config.animations[newState];
    final isAction = binding?.loop == false;

    if (isAction) {
      _isAnimationLocked = true;
      notifyListeners();

      // Schedule Hit-frame event (e.g. sword connects with enemy)
      final hitDelayMs = ((binding?.hitFrameTime ?? 0.2) * 1000).toInt();
      Timer(Duration(milliseconds: hitDelayMs), () {
        if (onHitFrame != null) onHitFrame();
      });

      // Schedule action completion (return to idle)
      const actionDurationMs = 450;
      Timer(const Duration(milliseconds: actionDurationMs), () {
        _isAnimationLocked = false;
        _currentState = CharacterAnimationState.idle;
        if (onComplete != null) onComplete();
        notifyListeners();
      });
    } else {
      _isAnimationLocked = false;
      notifyListeners();
    }
  }

  /// Ticks the animation playback timer and updates bone weights
  void updateTick(double deltaTime) {
    _playbackTime += deltaTime;
    if (_crossFadeWeight < 1.0) {
      _crossFadeWeight = (_crossFadeWeight + deltaTime * 6.0).clamp(0.0, 1.0);
    }
  }
}
