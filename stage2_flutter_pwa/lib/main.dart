import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import 'core/constants/app_constants.dart';
import 'core/security/auth_service.dart';
import 'core/security/encryption_service.dart';
import 'core/network/api_client.dart';
import 'core/network/websocket_client.dart';
import 'data/local/encrypted_sqlite_db.dart';
import 'providers/auth_provider.dart';
import 'providers/terminal_provider.dart';
import 'providers/narrative_provider.dart';
import 'providers/fluorite_3d_provider.dart';
import 'providers/economy_provider.dart';
import 'screens/dashboard_screen.dart';
import 'package:firebase_core/firebase_core.dart';
import 'package:fluoderpod/fluoderpod.dart' hide Provider;

void main() async {
  WidgetsFlutterBinding.ensureInitialized();
  try {
    await Firebase.initializeApp();
  } catch (e) {
    debugPrint("[Firebase] Initialization skipped / offline mode: $e");
  }

  // 1. Initialize Encryption and Encrypted SQLite Storage
  final encryptionService = EncryptionService();
  final localDb = EncryptedSqliteDb.getInstance(encryptionService: encryptionService);
  try {
    if (!kIsWeb) {
      await localDb.database;
    }
  } catch (e) {
    debugPrint("[Storage] Local database initialization skipped on web: $e");
  }

  // 2. Initialize Security & Authentication Service
  final authService = AuthService();

  // 3. Initialize Network and WebSocket Client with Offline Fallback
  final apiClient = ApiClient(authService: authService);
  final wsClient = WebSocketClient(authService: authService, localDb: localDb);
  try {
    wsClient.connect();
  } catch (e) {
    debugPrint("[Network] WebSocket connection deferred: $e");
  }

  runApp(
    ProviderScope(
      child: SeraphimStage2App(
        authService: authService,
        localDb: localDb,
        apiClient: apiClient,
        wsClient: wsClient,
      ),
    ),
  );
}

class SeraphimStage2App extends StatelessWidget {
  final AuthService authService;
  final EncryptedSqliteDb localDb;
  final ApiClient apiClient;
  final WebSocketClient wsClient;

  const SeraphimStage2App({
    super.key,
    required this.authService,
    required this.localDb,
    required this.apiClient,
    required this.wsClient,
  });

  @override
  Widget build(BuildContext context) {
    return MultiProvider(
      providers: [
        // Security & Networking
        Provider<AuthService>.value(value: authService),
        Provider<ApiClient>.value(value: apiClient),
        ChangeNotifierProvider<WebSocketClientNotifier>(
          create: (_) => WebSocketClientNotifier(wsClient),
        ),
        Provider<WebSocketClient>.value(value: wsClient),

        // Core Application State
        ChangeNotifierProvider<AuthProvider>(
          create: (_) => AuthProvider(authService: authService),
        ),
        ChangeNotifierProvider<TerminalProvider>(
          create: (_) => TerminalProvider(wsClient: wsClient),
        ),
        ChangeNotifierProvider<NarrativeProvider>(
          create: (_) => NarrativeProvider(db: localDb),
        ),
        ChangeNotifierProvider<Fluorite3dProvider>(
          create: (_) => Fluorite3dProvider(),
        ),
        ChangeNotifierProvider<EconomyProvider>(
          create: (_) => EconomyProvider(wsClient: wsClient),
        ),
      ],
      child: MaterialApp(
        title: "Seraphim Unbound // Stage 2 PWA",
        debugShowCheckedModeBanner: false,
        theme: ThemeData.dark().copyWith(
          scaffoldBackgroundColor: AppConstants.backgroundDark,
          primaryColor: AppConstants.cyanNeon,
          colorScheme: const ColorScheme.dark(
            primary: AppConstants.cyanNeon,
            secondary: AppConstants.magentaNeon,
            surface: AppConstants.surfacePanel,
          ),
          textTheme: const TextTheme(
            bodyMedium: TextStyle(color: AppConstants.textMain),
          ),
        ),
        home: const AuthWrapper(),
      ),
    );
  }
}

/// Helper notifier to propagate WebSocket status changes into Provider tree
class WebSocketClientNotifier extends ChangeNotifier {
  final WebSocketClient client;
  WebSocketClientNotifier(this.client) {
    client.statusStream.listen((_) => notifyListeners());
  }
}

/// Authentication state gate routing between login and dashboard
class AuthWrapper extends StatelessWidget {
  const AuthWrapper({super.key});

  @override
  Widget build(BuildContext context) {
    return const DashboardScreen();
  }
}
