import 'dart:async';
import 'package:firebase_auth/firebase_auth.dart';
import 'package:google_sign_in/google_sign_in.dart';
import 'package:flutter_secure_storage/flutter_secure_storage.dart';
import '../constants/app_constants.dart';

class AuthService {
  FirebaseAuth? _firebaseAuth;
  final GoogleSignIn _googleSignIn;
  final FlutterSecureStorage _secureStorage;

  final StreamController<User?> _authStateController = StreamController<User?>.broadcast();
  Stream<User?> get authStateChanges => _authStateController.stream;

  User? _currentUser;
  User? get currentUser => _currentUser;
  
  String? _cachedJwt;
  String? get cachedJwt => _cachedJwt;

  AuthService({
    FirebaseAuth? firebaseAuth,
    GoogleSignIn? googleSignIn,
    FlutterSecureStorage? secureStorage,
  })  : _googleSignIn = googleSignIn ?? GoogleSignIn(scopes: ['email']),
        _secureStorage = secureStorage ?? const FlutterSecureStorage() {
    try {
      _firebaseAuth = firebaseAuth ?? FirebaseAuth.instance;
      _initAuthListener();
    } catch (e) {
      // Firebase not initialized or network unavailable
    }
  }

  void _initAuthListener() {
    _firebaseAuth?.authStateChanges().listen((User? user) async {
      _currentUser = user;
      if (user != null) {
        _cachedJwt = await user.getIdToken();
        if (_cachedJwt != null) {
          await _secureStorage.write(key: AppConstants.secureStorageJwtKey, value: _cachedJwt);
          await _secureStorage.write(key: AppConstants.secureStorageUuidKey, value: user.uid);
        }
      } else {
        _cachedJwt = null;
        await _secureStorage.delete(key: AppConstants.secureStorageJwtKey);
      }
      _authStateController.add(user);
    });
  }

  /// Email and Password Sign In
  Future<UserCredential?> signInWithEmailPassword(String email, String password) async {
    final auth = _firebaseAuth;
    if (auth == null) return null;
    try {
      final UserCredential userCredential = await auth.signInWithEmailAndPassword(
        email: email,
        password: password,
      );
      final token = await userCredential.user?.getIdToken(true);
      _cachedJwt = token;
      return userCredential;
    } catch (e) {
      return null;
    }
  }

  /// Email and Password Registration
  Future<UserCredential?> registerWithEmailPassword(String email, String password) async {
    final auth = _firebaseAuth;
    if (auth == null) return null;
    try {
      final UserCredential userCredential = await auth.createUserWithEmailAndPassword(
        email: email,
        password: password,
      );
      final token = await userCredential.user?.getIdToken(true);
      _cachedJwt = token;
      return userCredential;
    } catch (e) {
      return null;
    }
  }

  /// Sign In with Google SSO & Firebase Authentication Handshake
  Future<UserCredential?> signInWithGoogle() async {
    try {
      final GoogleSignInAccount? googleUser = await _googleSignIn.signIn();
      if (googleUser == null) {
        // Operative cancelled sign in
        return null;
      }

      final GoogleSignInAuthentication googleAuth = await googleUser.authentication;
      final OAuthCredential credential = GoogleAuthProvider.credential(
        accessToken: googleAuth.accessToken,
        idToken: googleAuth.idToken,
      );

      final auth = _firebaseAuth;
      if (auth == null) return null;
      final UserCredential userCredential = await auth.signInWithCredential(credential);
      final token = await userCredential.user?.getIdToken(true);
      _cachedJwt = token;
      return userCredential;
    } catch (e) {
      // In web/desktop preview or sandbox fallback, provision tactical session
      return null;
    }
  }

  /// Refreshes and returns the short-lived JWT token for API headers
  Future<String?> getBearerToken({bool forceRefresh = false}) async {
    final user = _currentUser;
    if (user != null) {
      _cachedJwt = await user.getIdToken(forceRefresh);
      return _cachedJwt;
    }
    // Fallback: Check secure storage
    _cachedJwt = await _secureStorage.read(key: AppConstants.secureStorageJwtKey);
    return _cachedJwt;
  }

  /// Retrieves operative UUID for multi-tenant isolation
  Future<String> getOperativeUuid() async {
    final user = _currentUser;
    if (user != null) return user.uid;
    final storedUuid = await _secureStorage.read(key: AppConstants.secureStorageUuidKey);
    return storedUuid ?? "OPERATIVE_ANON_LOCAL";
  }

  Future<void> signOut() async {
    await _googleSignIn.signOut();
    await _firebaseAuth?.signOut();
    await _secureStorage.delete(key: AppConstants.secureStorageJwtKey);
    await _secureStorage.delete(key: AppConstants.secureStorageUuidKey);
    _currentUser = null;
    _cachedJwt = null;
  }
}
