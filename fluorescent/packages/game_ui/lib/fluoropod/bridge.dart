// lib/fluoropod/bridge.dart
import 'dart:convert';
import 'dart:ffi';
import 'dart:io';
import 'dart:math' as math;
import 'dart:typed_data';
import 'telemetry_stream.dart';

// --- Native C-ABI Function Signatures matching fluorite_core/src/ffi.rs ---
typedef FluoriteInitNative = Int32 Function(Uint32 width, Uint32 height);
typedef FluoriteInitDart = int Function(int width, int height);

typedef FluoriteShutdownNative = Void Function();
typedef FluoriteShutdownDart = void Function();

typedef FluoriteLoadModelNative = Int32 Function(Pointer<Int8> utf8Filepath);
typedef FluoriteLoadModelDart = int Function(Pointer<Int8> utf8Filepath);

typedef FluoriteLoadModelBytesNative = Int32 Function(Pointer<Uint8> bytes, Uint32 byteLen);
typedef FluoriteLoadModelBytesDart = int Function(Pointer<Uint8> bytes, int byteLen);

typedef FluoriteSetCameraNative = Void Function(Float yaw, Float pitch, Float altitude, Float fov);
typedef FluoriteSetCameraDart = void Function(double yaw, double pitch, double altitude, double fov);

typedef FluoriteSetWeatherNative = Void Function(Int32 weatherType, Float intensity, Float windSpeed);
typedef FluoriteSetWeatherDart = void Function(int weatherType, double intensity, double windSpeed);

typedef FluoriteRenderFrameNative = Int32 Function(
  Pointer<Uint8> outRgbaBuffer,
  Uint32 bufferLen,
  Uint32 width,
  Uint32 height,
);
typedef FluoriteRenderFrameDart = int Function(
  Pointer<Uint8> outRgbaBuffer,
  int bufferLen,
  int width,
  int height,
);

typedef FluoritePollTelemetryNative = Uint64 Function(Pointer<Uint8> outPacket, Uint32 bufferLen);
typedef FluoritePollTelemetryDart = int Function(Pointer<Uint8> outPacket, int bufferLen);

// --- Cross-platform Zero-Dependency Native Allocator ---
typedef _CallocNative = Pointer<Void> Function(IntPtr count, IntPtr size);
typedef _FreeNative = Void Function(Pointer<Void> ptr);

class NativeMemory {
  static final NativeMemory instance = NativeMemory._();
  late final DynamicLibrary _crt;
  late final Pointer<Void> Function(int, int) _calloc;
  late final void Function(Pointer<Void>) _free;

  NativeMemory._() {
    if (Platform.isWindows) {
      try {
        _crt = DynamicLibrary.open('msvcrt.dll');
      } catch (_) {
        _crt = DynamicLibrary.process();
      }
    } else {
      _crt = DynamicLibrary.process();
    }
    _calloc = _crt.lookupFunction<_CallocNative, Pointer<Void> Function(int, int)>('calloc');
    _free = _crt.lookupFunction<_FreeNative, void Function(Pointer<Void>)>('free');
  }

  Pointer<T> allocate<T extends NativeType>(int byteCount) {
    final ptr = _calloc(byteCount, 1);
    if (ptr == nullptr) {
      throw OutOfMemoryError();
    }
    return ptr.cast<T>();
  }

  void free(Pointer<dynamic> ptr) {
    if (ptr != nullptr) {
      _free(ptr.cast<Void>());
    }
  }
}

class CallocAllocator {
  const CallocAllocator();

  Pointer<T> call<T extends NativeType>([int count = 1]) {
    int elemSize = 1;
    if (T == Int16 || T == Uint16) {
      elemSize = 2;
    } else if (T == Int32 || T == Uint32 || T == Float) {
      elemSize = 4;
    } else if (T == Int64 || T == Uint64 || T == Double) {
      elemSize = 8;
    }
    return NativeMemory.instance.allocate<T>(count * elemSize);
  }

  void free(Pointer<dynamic> ptr) {
    NativeMemory.instance.free(ptr);
  }
}

const calloc = CallocAllocator();

extension StringUtf8Pointer on String {
  Pointer<Int8> toNativeUtf8({CallocAllocator allocator = calloc}) {
    final units = utf8.encode(this);
    final ptr = allocator<Uint8>(units.length + 1).cast<Int8>();
    final nativeList = ptr.cast<Uint8>().asTypedList(units.length + 1);
    nativeList.setAll(0, units);
    nativeList[units.length] = 0; // null-terminated
    return ptr;
  }
}

/// Weather presets matching fluorite_core WeatherType enum
enum FluoriteWeatherType {
  clear(0),
  rain(1),
  ionStorm(2),
  snow(3);

  final int value;
  const FluoriteWeatherType(this.value);
}

/// High-level Singleton bridge managing communication between Flutter and fluorite_core.dll
class FluoriteBridge {
  static FluoriteBridge? _instance;
  static FluoriteBridge get instance => _instance ??= FluoriteBridge._();

  DynamicLibrary? _dylib;
  String? _loadedLibraryPath;
  bool _isInitialized = false;

  // Bound Native Functions
  late final FluoriteInitDart _fluoriteInit;
  late final FluoriteShutdownDart _fluoriteShutdown;
  late final FluoriteLoadModelDart _fluoriteLoadModel;
  late final FluoriteLoadModelBytesDart _fluoriteLoadModelBytes;
  late final FluoriteSetCameraDart _fluoriteSetCamera;
  late final FluoriteSetWeatherDart _fluoriteSetWeather;
  late final FluoriteRenderFrameDart _fluoriteRenderFrame;
  late final FluoritePollTelemetryDart _fluoritePollTelemetry;

  // Persistent Native Buffers (Allocated once, reused per-frame)
  Pointer<Uint8>? _cachedFrameBuffer;
  int _cachedFrameBufferSize = 0;
  Pointer<Uint8>? _cachedTelemetryBuffer;

  // Telemetry broadcast service
  final TelemetryStreamService telemetryService = TelemetryStreamService();

  FluoriteBridge._() {
    _initLibrary();
  }

  /// Factory constructor allowing explicit dynamic library path configuration
  factory FluoriteBridge.fromPath(String customPath) {
    _instance?.dispose();
    final bridge = FluoriteBridge._fromPath(customPath);
    _instance = bridge;
    return bridge;
  }

  FluoriteBridge._fromPath(String customPath) {
    _dylib = DynamicLibrary.open(customPath);
    _loadedLibraryPath = customPath;
    _bindFunctions();
  }

  bool get isAvailable => _dylib != null;
  bool get isInitialized => _isInitialized;
  String? get loadedLibraryPath => _loadedLibraryPath;

  /// DynamicLibrary search and resolution across Windows runner, test, and build targets
  void _initLibrary() {
    final candidatePaths = <String>[];

    // 1. Executable Directory (Flutter Windows runner)
    try {
      final exeDir = File(Platform.resolvedExecutable).parent.path;
      candidatePaths.add('$exeDir${Platform.pathSeparator}fluorite_core.dll');
      candidatePaths.add('$exeDir${Platform.pathSeparator}..${Platform.pathSeparator}fluorite_core.dll');
    } catch (_) {}

    // 2. Working directory & typical Flutter build / test locations
    final cwd = Directory.current.path;
    final sep = Platform.pathSeparator;
    candidatePaths.addAll([
      '$cwd${sep}fluorite_core.dll',
      '$cwd${sep}build${sep}windows${sep}x64${sep}runner${sep}Debug${sep}fluorite_core.dll',
      '$cwd${sep}build${sep}windows${sep}x64${sep}runner${sep}Release${sep}fluorite_core.dll',
      '$cwd${sep}..${sep}..${sep}fluorite_core${sep}target${sep}release${sep}fluorite_core.dll',
      '$cwd${sep}..${sep}..${sep}fluorite_core${sep}target${sep}debug${sep}fluorite_core.dll',
      '$cwd${sep}fluorite_core${sep}target${sep}release${sep}fluorite_core.dll',
      '$cwd${sep}fluorite_core${sep}target${sep}debug${sep}fluorite_core.dll',
      'C:${sep}Users${sep}blue-${sep}projects${sep}my_fluorescent_game${sep}fluorescent${sep}packages${sep}game_ui${sep}fluorite_core.dll',
      'C:${sep}Users${sep}blue-${sep}projects${sep}my_fluorescent_game${sep}fluorite_core${sep}target${sep}release${sep}fluorite_core.dll',
    ]);

    // 3. Fallback to bare DLL name (OS system search path)
    candidatePaths.add('fluorite_core.dll');

    for (final candidate in candidatePaths) {
      if (candidate == 'fluorite_core.dll') {
        try {
          _dylib = DynamicLibrary.open(candidate);
          _loadedLibraryPath = candidate;
          break;
        } catch (_) {}
      } else {
        final f = File(candidate);
        if (f.existsSync()) {
          try {
            _dylib = DynamicLibrary.open(f.absolute.path);
            _loadedLibraryPath = f.absolute.path;
            break;
          } catch (_) {}
        }
      }
    }

    if (_dylib != null) {
      _bindFunctions();
    }
  }

  void _bindFunctions() {
    final lib = _dylib!;
    _fluoriteInit = lib.lookupFunction<FluoriteInitNative, FluoriteInitDart>('fluorite_init');
    _fluoriteShutdown = lib.lookupFunction<FluoriteShutdownNative, FluoriteShutdownDart>('fluorite_shutdown');
    _fluoriteLoadModel = lib.lookupFunction<FluoriteLoadModelNative, FluoriteLoadModelDart>('fluorite_load_model');
    _fluoriteLoadModelBytes = lib.lookupFunction<FluoriteLoadModelBytesNative, FluoriteLoadModelBytesDart>('fluorite_load_model_bytes');
    _fluoriteSetCamera = lib.lookupFunction<FluoriteSetCameraNative, FluoriteSetCameraDart>('fluorite_set_camera');
    _fluoriteSetWeather = lib.lookupFunction<FluoriteSetWeatherNative, FluoriteSetWeatherDart>('fluorite_set_weather');
    _fluoriteRenderFrame = lib.lookupFunction<FluoriteRenderFrameNative, FluoriteRenderFrameDart>('fluorite_render_frame');
    _fluoritePollTelemetry = lib.lookupFunction<FluoritePollTelemetryNative, FluoritePollTelemetryDart>('fluorite_poll_telemetry');
  }

  // --- Public API Methods ---

  /// Initializes the Vulkan engine with the target framebuffer dimensions.
  int initialize(int width, int height) {
    if (!isAvailable || width <= 0 || height <= 0) return -1;
    final res = _fluoriteInit(width, height);
    if (res == 0) {
      _isInitialized = true;
    }
    return res;
  }

  /// Shuts down the engine and releases native GPU resources.
  void shutdown() {
    if (!isAvailable) return;
    _fluoriteShutdown();
    _isInitialized = false;
  }

  /// Loads a glTF 2.0 3D model asset from a filesystem path.
  int loadModel(String filePath) {
    if (!isAvailable) return -1;
    if (filePath.trim().isEmpty) return -1;

    final nativeUtf8 = filePath.toNativeUtf8(allocator: calloc);
    try {
      return _fluoriteLoadModel(nativeUtf8);
    } finally {
      calloc.free(nativeUtf8);
    }
  }

  /// Loads a glTF 2.0 3D model directly from an in-memory byte buffer.
  int loadModelBytes(Uint8List bytes) {
    if (!isAvailable || bytes.isEmpty) return -1;

    final nativeBytes = calloc<Uint8>(bytes.length);
    try {
      nativeBytes.asTypedList(bytes.length).setAll(0, bytes);
      return _fluoriteLoadModelBytes(nativeBytes, bytes.length);
    } finally {
      calloc.free(nativeBytes);
    }
  }

  /// Updates camera orientation, altitude, and field-of-view with defensive clamping.
  /// Expects angles in degrees (yawDegrees, pitchDegrees, fovDegrees).
  void setCamera({
    double? yaw,
    double? pitch,
    double? yawDegrees,
    double? pitchDegrees,
    required double altitude,
    double? fov,
    double? fovDegrees,
  }) {
    if (!isAvailable) return;

    final rawYaw = yawDegrees ?? yaw ?? 0.0;
    final rawPitch = pitchDegrees ?? pitch ?? 0.0;
    final rawFov = fovDegrees ?? fov ?? 60.0;

    var safeYaw = rawYaw % 360.0;
    if (safeYaw < 0.0) safeYaw += 360.0;
    if (safeYaw.isNaN || safeYaw.isInfinite) safeYaw = 0.0;

    var safePitch = rawPitch;
    if (safePitch.isNaN || safePitch.isInfinite) safePitch = 0.0;
    safePitch = safePitch.clamp(-89.0, 89.0);

    var safeAlt = altitude;
    if (safeAlt.isNaN || safeAlt.isInfinite || safeAlt < 0.0) safeAlt = 0.0;

    var safeFov = rawFov;
    if (safeFov.isNaN || safeFov.isInfinite) safeFov = 60.0;
    safeFov = safeFov.clamp(1.0, 179.0);

    _fluoriteSetCamera(safeYaw, safePitch, safeAlt, safeFov);
  }

  /// Helper method converting radian camera angles to degrees before forwarding to native core.
  void setCameraRadians({
    required double yawRad,
    required double pitchRad,
    required double altitude,
    double fovRad = 1.0471975512, // ~60 degrees
  }) {
    final yawDeg = yawRad * (180.0 / math.pi);
    final pitchDeg = pitchRad * (180.0 / math.pi);
    final fovDeg = fovRad * (180.0 / math.pi);

    setCamera(
      yawDegrees: yawDeg,
      pitchDegrees: pitchDeg,
      altitude: altitude,
      fovDegrees: fovDeg,
    );
  }

  /// Updates weather parameters with defensive normalization.
  void setWeather({
    required int weatherType,
    required double intensity,
    required double windSpeed,
  }) {
    if (!isAvailable) return;

    var safeType = weatherType;
    if (safeType < 0 || safeType > 3) safeType = 0;

    var safeIntensity = intensity;
    if (safeIntensity.isNaN || safeIntensity.isInfinite) safeIntensity = 0.0;
    safeIntensity = safeIntensity.clamp(0.0, 1.0);

    var safeWind = windSpeed;
    if (safeWind.isNaN || safeWind.isInfinite) safeWind = 0.0;
    safeWind = safeWind.clamp(-1000.0, 1000.0);

    _fluoriteSetWeather(safeType, safeIntensity, safeWind);
  }

  Pointer<Uint8> _ensureFrameBuffer(int requiredBytes) {
    if (_cachedFrameBuffer == null || _cachedFrameBufferSize < requiredBytes) {
      if (_cachedFrameBuffer != null) {
        calloc.free(_cachedFrameBuffer!);
      }
      _cachedFrameBuffer = calloc<Uint8>(requiredBytes);
      _cachedFrameBufferSize = requiredBytes;
    }
    return _cachedFrameBuffer!;
  }

  /// Zero-copy byte view of the current native frame buffer
  Uint8List? get currentFrameBytes {
    if (_cachedFrameBuffer == null || _cachedFrameBufferSize == 0) return null;
    return _cachedFrameBuffer!.asTypedList(_cachedFrameBufferSize);
  }

  /// Renders a frame directly to an external or managed native buffer.
  int renderFrame({
    required int width,
    required int height,
    Pointer<Uint8>? customBuffer,
    int? customBufferLen,
  }) {
    if (!isAvailable || width <= 0 || height <= 0) return -1;
    final requiredBytes = width * height * 4;
    final buffer = customBuffer ?? _ensureFrameBuffer(requiredBytes);
    final bufferLen = customBufferLen ?? _cachedFrameBufferSize;

    return _fluoriteRenderFrame(buffer, bufferLen, width, height);
  }

  /// Renders a frame and copies pixel data into a managed Uint8List.
  Uint8List? renderFrameToBytes(int width, int height) {
    if (!isAvailable || width <= 0 || height <= 0) return null;
    final requiredBytes = width * height * 4;
    final buffer = _ensureFrameBuffer(requiredBytes);

    final res = _fluoriteRenderFrame(buffer, _cachedFrameBufferSize, width, height);
    if (res != 0) return null;

    return Uint8List.fromList(buffer.asTypedList(requiredBytes));
  }

  /// Polls the latest 424-byte TelemetryPacket from the native SPSC ring buffer.
  TelemetryPacketDart? pollTelemetry() {
    if (!isAvailable) return null;

    _cachedTelemetryBuffer ??= calloc<Uint8>(424);
    final seq = _fluoritePollTelemetry(_cachedTelemetryBuffer!, 424);
    if (seq == 0) return null;

    final byteData = ByteData.sublistView(_cachedTelemetryBuffer!.asTypedList(424));
    final packet = TelemetryPacketDart.fromByteData(byteData, 0);
    telemetryService.ingestPacket(packet);
    return packet;
  }

  /// Releases all cached native buffers and shuts down the engine.
  void dispose() {
    if (_cachedFrameBuffer != null) {
      calloc.free(_cachedFrameBuffer!);
      _cachedFrameBuffer = null;
      _cachedFrameBufferSize = 0;
    }
    if (_cachedTelemetryBuffer != null) {
      calloc.free(_cachedTelemetryBuffer!);
      _cachedTelemetryBuffer = null;
    }
    telemetryService.dispose();
    if (_isInitialized) {
      shutdown();
    }
  }
}
