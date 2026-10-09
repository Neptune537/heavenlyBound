import 'dart:convert';

/// Strict JSON data contract parity with Stage 1 (GitHub Pages / JS Validator)
/// and Stage 3 (GCP Cloud Run / Gemini API).
class ZodiacProfile {
  final String sign;
  final String element;
  final String affinity;

  const ZodiacProfile({
    required this.sign,
    required this.element,
    required this.affinity,
  });

  factory ZodiacProfile.fromJson(Map<String, dynamic> json) {
    return ZodiacProfile(
      sign: json['sign'] as String? ?? 'Scorpio',
      element: json['element'] as String? ?? 'Water',
      affinity: json['affinity'] as String? ?? 'Void / Stalker ICE',
    );
  }

  Map<String, dynamic> toJson() => {
    'sign': sign,
    'element': element,
    'affinity': affinity,
  };

  static const ZodiacProfile defaultProfile = ZodiacProfile(
    sign: 'Scorpio',
    element: 'Water',
    affinity: 'Void / Stalker ICE',
  );
}

class SeraphimPayload {
  final String playerId;
  final ZodiacProfile zodiacProfile;
  final String action;
  final int shardCount;
  final String timestamp;
  
  // Tactical action extensions
  final int? result;
  final int? baseRoll;
  final int? targetDc;
  final String? outcome;
  final String? daemon;
  final Map<String, dynamic>? metadata;

  SeraphimPayload({
    required this.playerId,
    required this.zodiacProfile,
    required this.action,
    required this.shardCount,
    String? timestamp,
    this.result,
    this.baseRoll,
    this.targetDc,
    this.outcome,
    this.daemon,
    this.metadata,
  }) : timestamp = timestamp ?? DateTime.now().toUtc().toIso8601String();

  factory SeraphimPayload.fromJson(Map<String, dynamic> json) {
    if (json['player_id'] == null || (json['player_id'] as String).trim().isEmpty) {
      throw const FormatException('Field "player_id" must be a non-empty string.');
    }
    if (json['zodiac_profile'] == null || json['zodiac_profile'] is! Map) {
      throw const FormatException('Field "zodiac_profile" must be an object.');
    }
    if (json['action'] == null || json['action'] is! String) {
      throw const FormatException('Field "action" must be a string.');
    }
    if (json['shard_count'] == null || (json['shard_count'] as num) < 0) {
      throw const FormatException('Field "shard_count" must be a non-negative number.');
    }
    if (json['timestamp'] == null || DateTime.tryParse(json['timestamp'] as String) == null) {
      throw const FormatException('Field "timestamp" must be a valid ISO 8601 date string.');
    }

    return SeraphimPayload(
      playerId: json['player_id'] as String,
      zodiacProfile: ZodiacProfile.fromJson(Map<String, dynamic>.from(json['zodiac_profile'] as Map)),
      action: json['action'] as String,
      shardCount: (json['shard_count'] as num).toInt(),
      timestamp: json['timestamp'] as String,
      result: json['result'] as int?,
      baseRoll: json['base_roll'] as int?,
      targetDc: json['target_dc'] as int?,
      outcome: json['outcome'] as String?,
      daemon: json['daemon'] as String?,
      metadata: json['metadata'] != null ? Map<String, dynamic>.from(json['metadata'] as Map) : null,
    );
  }

  Map<String, dynamic> toJson() {
    final map = <String, dynamic>{
      'player_id': playerId,
      'zodiac_profile': zodiacProfile.toJson(),
      'action': action,
      'shard_count': shardCount,
      'timestamp': timestamp,
    };
    if (result != null) map['result'] = result;
    if (baseRoll != null) map['base_roll'] = baseRoll;
    if (targetDc != null) map['target_dc'] = targetDc;
    if (outcome != null) map['outcome'] = outcome;
    if (daemon != null) map['daemon'] = daemon;
    if (metadata != null) map['metadata'] = metadata;
    return map;
  }

  String toRawJson() => jsonEncode(toJson());
}
