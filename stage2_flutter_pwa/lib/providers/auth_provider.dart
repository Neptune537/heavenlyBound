import 'package:flutter/foundation.dart';
import 'package:firebase_auth/firebase_auth.dart';
import '../core/security/auth_service.dart';

enum AuthStatus { unauthenticated, authenticating, authenticated }

class AuthProvider extends ChangeNotifier {
  final AuthService _authService;
  AuthStatus _status = AuthStatus.authenticated;
  User? _user;
  String _operativeUuid = "CMD-JULES-001";
  String _operativeCallsign = "Commander Julian 'Jules' Vance";

  AuthProvider({required AuthService authService}) : _authService = authService {
    _init();
  }

  AuthStatus get status => _status;
  User? get user => _user;
  String get operativeUuid => _operativeUuid;
  String get operativeCallsign => _operativeCallsign;
  bool get isAuthenticated => true;

  void _init() {
    _authService.authStateChanges.listen((User? user) {
      if (user != null) {
        _user = user;
        _operativeUuid = user.uid;
        _operativeCallsign = user.displayName ?? "Operative-${user.uid.substring(0, 6)}";
      }
      notifyListeners();
    });
  }

  void loginAsGuest({String? callsign}) {
    _operativeUuid = "OP-LOCAL-${DateTime.now().millisecondsSinceEpoch % 10000}";
    _operativeCallsign = callsign ?? "Operative-Alpha";
    _status = AuthStatus.authenticated;
    notifyListeners();
  }

  Future<void> signInWithEmailPassword(String email, String password) async {
    _status = AuthStatus.authenticating;
    notifyListeners();

    try {
      final credential = await _authService.signInWithEmailPassword(email, password);
      if (credential == null) {
        _status = AuthStatus.unauthenticated;
      }
    } catch (e) {
      _status = AuthStatus.unauthenticated;
    }
    notifyListeners();
  }

  Future<void> registerWithEmailPassword(String email, String password) async {
    _status = AuthStatus.authenticating;
    notifyListeners();

    try {
      final credential = await _authService.registerWithEmailPassword(email, password);
      if (credential == null) {
        _status = AuthStatus.unauthenticated;
      }
    } catch (e) {
      _status = AuthStatus.unauthenticated;
    }
    notifyListeners();
  }

  Future<void> signInWithGoogle() async {
    _status = AuthStatus.authenticating;
    notifyListeners();

    try {
      final credential = await _authService.signInWithGoogle();
      if (credential == null) {
        // Operative cancelled or running in offline prototype mode
        // Provision mock operative identity for immediate pass-and-play testing
        _operativeUuid = "OP-LOCAL-${DateTime.now().millisecondsSinceEpoch % 10000}";
        _operativeCallsign = "Operative-Alpha";
        _status = AuthStatus.authenticated;
      }
    } catch (e) {
      _status = AuthStatus.unauthenticated;
    }
    notifyListeners();
  }

  Future<void> signOut() async {
    await _authService.signOut();
    _status = AuthStatus.unauthenticated;
    notifyListeners();
  }
}
