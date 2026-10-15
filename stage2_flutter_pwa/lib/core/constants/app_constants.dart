import 'package:flutter/material.dart';

class AppConstants {
  // App Identifiers
  static const String appName = "Seraphim Unbound";
  static const String appSubtitle = "Stage 2 Tactical PWA Shell";
  static const String appVersion = "v2.0.0-PROD";

  // Networking Endpoints
  static const String defaultHttpBaseUrl = "https://api.seraphim.heavenlybound.internal";
  static const String defaultWsEndpoint = "wss://relay.fluoridian.nexus:443/gossip";
  
  // Storage Keys
  static const String secureStorageJwtKey = "seraphim_operative_jwt";
  static const String secureStorageUuidKey = "seraphim_operative_uuid";
  static const String secureStorageDbKey = "seraphim_sqlcipher_master_key";
  static const String sqliteDbFilename = "seraphim_encrypted_grimoire.db";

  // Cyberpunk Celestial Palette
  static const Color backgroundDark = Color(0xFF030816);
  static const Color surfacePanel = Color(0xFF0A1428);
  static const Color surfacePanelLight = Color(0xFF13223F);
  static const Color cyanNeon = Color(0xFF00F0FF);
  static const Color magentaNeon = Color(0xFFFF0055);
  static const Color amberGold = Color(0xFFF59E0B);
  static const Color emeraldNeon = Color(0xFF10B981);
  static const Color textMain = Color(0xFFE2E8F0);
  static const Color textMuted = Color(0xFF94A3B8);

  // Tactical Rules & DC
  static const int defaultBreachDC = 13;
  static const int maxLifoChainDepth = 5;
  static const Duration wsHeartbeatInterval = Duration(seconds: 15);
  static const Duration wsReconnectBackoff = Duration(seconds: 3);
}
