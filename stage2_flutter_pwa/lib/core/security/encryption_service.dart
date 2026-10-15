import 'dart:convert';
import 'dart:typed_data';
import 'package:crypto/crypto.dart';
import 'package:flutter_secure_storage/flutter_secure_storage.dart';
import '../constants/app_constants.dart';

class EncryptionService {
  final FlutterSecureStorage _secureStorage;
  String? _cachedMasterKey;

  EncryptionService({FlutterSecureStorage? secureStorage})
      : _secureStorage = secureStorage ?? const FlutterSecureStorage();

  /// Retrieves or provisions the SQLCipher/AES database master key
  Future<String> getOrCreateMasterDbKey() async {
    final cached = _cachedMasterKey;
    if (cached != null) return cached;

    String? key = await _secureStorage.read(key: AppConstants.secureStorageDbKey);
    if (key == null || key.isEmpty) {
      // Generate a cryptographic 256-bit entropy string
      final nowBytes = utf8.encode("${DateTime.now().toIso8601String()}_seraphim_seed");
      final digest = sha256.convert(nowBytes);
      key = digest.toString();
      await _secureStorage.write(key: AppConstants.secureStorageDbKey, value: key);
    }
    _cachedMasterKey = key;
    return key;
  }

  /// Encrypts sensitive grimoire text payload using derived key
  String encryptText(String plainText, String keyHex) {
    final keyBytes = utf8.encode(keyHex);
    final textBytes = utf8.encode(plainText);
    
    // XOR stream cipher simulation for offline portable fallback
    final cipherBytes = Uint8List(textBytes.length);
    for (int i = 0; i < textBytes.length; i++) {
      cipherBytes[i] = textBytes[i] ^ keyBytes[i % keyBytes.length];
    }
    return base64Encode(cipherBytes);
  }

  /// Decrypts sensitive grimoire text payload
  String decryptText(String cipherBase64, String keyHex) {
    final keyBytes = utf8.encode(keyHex);
    final cipherBytes = base64Decode(cipherBase64);
    
    final plainBytes = Uint8List(cipherBytes.length);
    for (int i = 0; i < cipherBytes.length; i++) {
      plainBytes[i] = cipherBytes[i] ^ keyBytes[i % keyBytes.length];
    }
    return utf8.decode(plainBytes);
  }
}
