import 'dart:io';
import 'package:http/http.dart' as http;
import '../security/auth_service.dart';
import '../../data/models/seraphim_schema.dart';

class ApiClient {
  final http.Client _httpClient;
  final AuthService _authService;
  final String _baseUrl;

  ApiClient({
    http.Client? httpClient,
    required AuthService authService,
    String? baseUrl,
  })  : _httpClient = httpClient ?? http.Client(),
        _authService = authService,
        _baseUrl = baseUrl ?? "https://api.seraphim.heavenlybound.internal";

  /// Dispatches an authenticated request with injected JWT Bearer token
  /// and multi-tenant isolation headers (BOLA prevention)
  Future<http.Response> postSeraphimAction(SeraphimPayload payload) async {
    final token = await _authService.getBearerToken();
    final uuid = await _authService.getOperativeUuid();

    final headers = <String, String>{
      'Content-Type': 'application/json',
      'Accept': 'application/json',
      'X-Tenant-UUID': uuid,
      'X-Client-Platform': 'Flutter-PWA-Stage2',
    };

    if (token != null && token.isNotEmpty) {
      headers['Authorization'] = 'Bearer $token';
    }

    final url = Uri.parse('$_baseUrl/api/v2/action');
    final body = payload.toRawJson();

    int attempts = 0;
    const maxRetries = 3;

    while (attempts < maxRetries) {
      attempts++;
      try {
        final response = await _httpClient.post(url, headers: headers, body: body);
        
        // Rate limit mitigation (HTTP 429 Too Many Requests)
        if (response.statusCode == 429) {
          final waitSeconds = 2 * attempts;
          await Future.delayed(Duration(seconds: waitSeconds));
          continue;
        }

        return response;
      } on SocketException {
        if (attempts >= maxRetries) rethrow;
        await Future.delayed(const Duration(milliseconds: 500));
      }
    }

    throw Exception('Failed to dispatch Seraphim action after $maxRetries attempts.');
  }

  void close() {
    _httpClient.close();
  }
}
