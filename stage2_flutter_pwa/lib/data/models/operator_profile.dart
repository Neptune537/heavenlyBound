class OperatorProfile {
  final String operatorId;
  final String callsign;
  final String bandRole; // e.g. "Synthesizer / Breach Specialist", "Bass / Kinetic Ward"
  final String clearanceLevel;
  final int resonancePoints;
  final bool isReady;

  OperatorProfile({
    required this.operatorId,
    required this.callsign,
    required this.bandRole,
    this.clearanceLevel = "OMEGA-1",
    this.resonancePoints = 100,
    this.isReady = false,
  });

  OperatorProfile copyWith({
    String? operatorId,
    String? callsign,
    String? bandRole,
    String? clearanceLevel,
    int? resonancePoints,
    bool? isReady,
  }) {
    return OperatorProfile(
      operatorId: operatorId ?? this.operatorId,
      callsign: callsign ?? this.callsign,
      bandRole: bandRole ?? this.bandRole,
      clearanceLevel: clearanceLevel ?? this.clearanceLevel,
      resonancePoints: resonancePoints ?? this.resonancePoints,
      isReady: isReady ?? this.isReady,
    );
  }

  Map<String, dynamic> toJson() => {
    'operator_id': operatorId,
    'callsign': callsign,
    'band_role': bandRole,
    'clearance_level': clearanceLevel,
    'resonance_points': resonancePoints,
    'is_ready': isReady,
  };

  factory OperatorProfile.fromJson(Map<String, dynamic> json) {
    return OperatorProfile(
      operatorId: json['operator_id'] as String? ?? 'OP-DEFAULT',
      callsign: json['callsign'] as String? ?? 'Vanguard-Alpha',
      bandRole: json['band_role'] as String? ?? 'Lead Rhythm / Breach',
      clearanceLevel: json['clearance_level'] as String? ?? 'OMEGA-1',
      resonancePoints: (json['resonance_points'] as num?)?.toInt() ?? 100,
      isReady: json['is_ready'] as bool? ?? false,
    );
  }
}
