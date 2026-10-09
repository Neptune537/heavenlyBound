import 'dart:math';
import 'package:flutter/foundation.dart';
import '../data/models/operator_profile.dart';
import '../data/models/seraphim_schema.dart';
import '../core/network/websocket_client.dart';

class TacticalLogEntry {
  final String timestamp;
  final String source; // "TERMINAL-A", "TERMINAL-B", "CO-OP LIFO"
  final String message;
  final bool isSuccess;
  final int? roll;

  TacticalLogEntry({
    required this.source,
    required this.message,
    this.isSuccess = true,
    this.roll,
    String? timestamp,
  }) : timestamp = timestamp ?? DateTime.now().toIso8601String().substring(11, 19);
}

class TerminalProvider extends ChangeNotifier {
  final WebSocketClient _wsClient;

  // Dual Operator Profiles
  OperatorProfile _operatorA = OperatorProfile(
    operatorId: "OP-SOLAR-01",
    callsign: "Solaris-Lead",
    bandRole: "Lead Synth / Breach Specialist",
    clearanceLevel: "OMEGA-1",
    resonancePoints: 100,
  );

  OperatorProfile _operatorB = OperatorProfile(
    operatorId: "OP-LUNAR-02",
    callsign: "Vesper-Aegis",
    bandRole: "Bassline / Kinetic Ward",
    clearanceLevel: "OMEGA-1",
    resonancePoints: 100,
  );

  // Staged tactical prompts
  String _promptA = "";
  String _promptB = "";

  // Dice and Co-op state
  int _lastRollA = 0;
  int _lastRollB = 0;
  int _synergyComboMultiplier = 1;
  int _breachShardsAccumulated = 1450;
  bool _isExecutingCoop = false;

  final List<TacticalLogEntry> _tacticalFeed = [];

  TerminalProvider({required WebSocketClient wsClient}) : _wsClient = wsClient {
    _initTacticalFeed();
  }

  OperatorProfile get operatorA => _operatorA;
  OperatorProfile get operatorB => _operatorB;
  String get promptA => _promptA;
  String get promptB => _promptB;
  int get lastRollA => _lastRollA;
  int get lastRollB => _lastRollB;
  int get synergyComboMultiplier => _synergyComboMultiplier;
  int get breachShardsAccumulated => _breachShardsAccumulated;
  bool get isExecutingCoop => _isExecutingCoop;
  List<TacticalLogEntry> get tacticalFeed => List.unmodifiable(_tacticalFeed);

  void _initTacticalFeed() {
    _tacticalFeed.add(TacticalLogEntry(
      source: "SYSTEM",
      message: "Dual-Observer Neural Link initialized. Awaiting simultaneous inputs.",
    ));
  }

  void updatePromptA(String text) {
    _promptA = text;
    notifyListeners();
  }

  void updatePromptB(String text) {
    _promptB = text;
    notifyListeners();
  }

  void registerOperatorA({required String callsign, required String role}) {
    _operatorA = _operatorA.copyWith(
      callsign: callsign,
      bandRole: role,
      operatorId: "OP-A-${callsign.toUpperCase().replaceAll(' ', '_')}",
    );
    _tacticalFeed.insert(0, TacticalLogEntry(
      source: "TERMINAL-A",
      message: "Operator A Registered: [${_operatorA.callsign}] (${_operatorA.bandRole})",
    ));
    notifyListeners();
  }

  void registerOperatorB({required String callsign, required String role}) {
    _operatorB = _operatorB.copyWith(
      callsign: callsign,
      bandRole: role,
      operatorId: "OP-B-${callsign.toUpperCase().replaceAll(' ', '_')}",
    );
    _tacticalFeed.insert(0, TacticalLogEntry(
      source: "TERMINAL-B",
      message: "Operator B Registered: [${_operatorB.callsign}] (${_operatorB.bandRole})",
    ));
    notifyListeners();
  }

  /// Individual Terminal tactical prompt submission
  Future<void> submitTerminalAction(String terminal) async {
    final rand = Random();
    final roll = 1 + rand.nextInt(20);
    final isSuccess = roll >= 12;

    if (terminal == 'A') {
      _lastRollA = roll;
      final actionText = _promptA.isNotEmpty ? _promptA : "Kinetic Burst Strike";
      _promptA = "";
      
      _tacticalFeed.insert(0, TacticalLogEntry(
        source: "TERMINAL-A",
        message: "$actionText -> d20 Roll: $roll [${isSuccess ? 'PASS' : 'FAIL'}]",
        isSuccess: isSuccess,
        roll: roll,
      ));

      // Dispatch contract-compliant payload
      final payload = SeraphimPayload(
        playerId: _operatorA.operatorId,
        zodiacProfile: const ZodiacProfile(sign: "Aries", element: "Fire", affinity: "Solar / Burst ICE"),
        action: "terminal_prompt_a",
        shardCount: _breachShardsAccumulated += (isSuccess ? 50 : 10),
        result: roll,
        baseRoll: roll,
        targetDc: 12,
        outcome: isSuccess ? "SUCCESS" : "FAILURE",
      );
      await _wsClient.dispatchAction(payload);
    } else {
      _lastRollB = roll;
      final actionText = _promptB.isNotEmpty ? _promptB : "Aether Barrier Modulation";
      _promptB = "";

      _tacticalFeed.insert(0, TacticalLogEntry(
        source: "TERMINAL-B",
        message: "$actionText -> d20 Roll: $roll [${isSuccess ? 'PASS' : 'FAIL'}]",
        isSuccess: isSuccess,
        roll: roll,
      ));

      final payload = SeraphimPayload(
        playerId: _operatorB.operatorId,
        zodiacProfile: const ZodiacProfile(sign: "Scorpio", element: "Water", affinity: "Void / Stalker ICE"),
        action: "terminal_prompt_b",
        shardCount: _breachShardsAccumulated += (isSuccess ? 50 : 10),
        result: roll,
        baseRoll: roll,
        targetDc: 12,
        outcome: isSuccess ? "SUCCESS" : "FAILURE",
      );
      await _wsClient.dispatchAction(payload);
    }

    notifyListeners();
  }

  /// Executes simultaneous dual-operator LIFO Chain cooperative maneuver
  Future<void> executeSimultaneousCoopManeuver() async {
    if (_isExecutingCoop) return;
    _isExecutingCoop = true;
    notifyListeners();

    final rand = Random();
    _lastRollA = 1 + rand.nextInt(20);
    _lastRollB = 1 + rand.nextInt(20);

    final combinedRoll = _lastRollA + _lastRollB;
    final isCritSuccess = combinedRoll >= 24;

    _synergyComboMultiplier = isCritSuccess ? 3 : 2;
    final shardsEarned = isCritSuccess ? 300 : 150;
    _breachShardsAccumulated += shardsEarned;

    final actionAName = _promptA.isNotEmpty ? _promptA : "Solar Flare";
    final actionBName = _promptB.isNotEmpty ? _promptB : "Void Aegis";
    _promptA = "";
    _promptB = "";

    // LIFO Chain Resolution: Terminal B stacks then Terminal A triggers
    _tacticalFeed.insert(0, TacticalLogEntry(
      source: "CO-OP LIFO",
      message: "LIFO STACK: [$actionBName] + [$actionAName] // Dual Rolls: $_lastRollA & $_lastRollB (Total $combinedRoll) // ${isCritSuccess ? 'CRITICAL RESONANCE' : 'COOPERATIVE BREACH'}",
      isSuccess: true,
      roll: combinedRoll,
    ));

    final coopPayload = SeraphimPayload(
      playerId: "${_operatorA.operatorId}+${_operatorB.operatorId}",
      zodiacProfile: const ZodiacProfile(sign: "Sagittarius", element: "Fire/Water", affinity: "Harmonic Celestial ICE"),
      action: "simultaneous_coop_lifo",
      shardCount: _breachShardsAccumulated,
      result: combinedRoll,
      baseRoll: max(_lastRollA, _lastRollB),
      targetDc: 20,
      outcome: isCritSuccess ? "CRITICAL_SUCCESS" : "SUCCESS",
      daemon: "ARCHON SENTINEL-9 DEFEATED",
      metadata: {
        'operator_a_prompt': actionAName,
        'operator_b_prompt': actionBName,
        'multiplier': _synergyComboMultiplier,
      },
    );

    await _wsClient.dispatchAction(coopPayload);

    _isExecutingCoop = false;
    notifyListeners();
  }
}
