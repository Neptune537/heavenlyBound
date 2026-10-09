import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import '../core/constants/app_constants.dart';
import '../providers/auth_provider.dart';
import '../widgets/cyber_controls.dart';

class AuthScreen extends StatefulWidget {
  const AuthScreen({super.key});

  @override
  State<AuthScreen> createState() => _AuthScreenState();
}

class _AuthScreenState extends State<AuthScreen> {
  final TextEditingController _emailController = TextEditingController();
  final TextEditingController _passwordController = TextEditingController();

  @override
  void dispose() {
    _emailController.dispose();
    _passwordController.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final auth = context.watch<AuthProvider>();

    return Scaffold(
      backgroundColor: AppConstants.backgroundDark,
      body: Center(
        child: SingleChildScrollView(
          padding: const EdgeInsets.all(24),
          child: ConstrainedBox(
            constraints: const BoxConstraints(maxWidth: 440),
            child: CyberCard(
              borderColor: AppConstants.cyanNeon,
              borderWidth: 1.5,
              padding: const EdgeInsets.all(28),
              child: Column(
                mainAxisSize: MainAxisSize.min,
                children: [
                  // Logo / Glyphs
                  Container(
                    width: 72,
                    height: 72,
                    decoration: BoxDecoration(
                      shape: BoxShape.circle,
                      border: Border.all(color: AppConstants.cyanNeon, width: 2),
                      color: AppConstants.cyanNeon.withValues(alpha: 0.1),
                    ),
                    child: const Center(
                      child: Icon(Icons.shield_outlined, color: AppConstants.cyanNeon, size: 36),
                    ),
                  ),
                  const SizedBox(height: 20),

                  const Text(
                    "SERAPHIM UNBOUND",
                    style: TextStyle(
                      color: Colors.white,
                      fontSize: 22,
                      fontWeight: FontWeight.w900,
                      letterSpacing: 2.5,
                    ),
                  ),
                  const SizedBox(height: 4),
                  const Text(
                    "STAGE 2 // PWA OPERATIVE PORTAL",
                    style: TextStyle(
                      color: AppConstants.amberGold,
                      fontSize: 11,
                      fontWeight: FontWeight.w700,
                      letterSpacing: 1.5,
                    ),
                  ),
                  const SizedBox(height: 16),

                  const Text(
                    "Authenticate to inject operative JWT Bearer tokens and establish neural isolation on the Outie Sanctum grid.",
                    textAlign: TextAlign.center,
                    style: TextStyle(
                      color: AppConstants.textMuted,
                      fontSize: 12,
                      height: 1.5,
                    ),
                  ),
                  const SizedBox(height: 24),

                  // Email Input
                  TextField(
                    controller: _emailController,
                    decoration: const InputDecoration(
                      labelText: 'Email Address',
                      labelStyle: TextStyle(color: AppConstants.cyanNeon),
                      enabledBorder: OutlineInputBorder(
                        borderSide: BorderSide(color: Colors.white24),
                      ),
                      focusedBorder: OutlineInputBorder(
                        borderSide: BorderSide(color: AppConstants.cyanNeon),
                      ),
                    ),
                    style: const TextStyle(color: Colors.white),
                  ),
                  const SizedBox(height: 16),

                  // Password Input
                  TextField(
                    controller: _passwordController,
                    decoration: const InputDecoration(
                      labelText: 'Password',
                      labelStyle: TextStyle(color: AppConstants.cyanNeon),
                      enabledBorder: OutlineInputBorder(
                        borderSide: BorderSide(color: Colors.white24),
                      ),
                      focusedBorder: OutlineInputBorder(
                        borderSide: BorderSide(color: AppConstants.cyanNeon),
                      ),
                    ),
                    obscureText: true,
                    style: const TextStyle(color: Colors.white),
                  ),
                  const SizedBox(height: 24),

                  // Login / Register Buttons
                  Row(
                    children: [
                      Expanded(
                        child: ElevatedButton(
                          style: ElevatedButton.styleFrom(
                            backgroundColor: AppConstants.cyanNeon.withValues(alpha: 0.2),
                            foregroundColor: AppConstants.cyanNeon,
                            side: const BorderSide(color: AppConstants.cyanNeon),
                            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(6)),
                          ),
                          onPressed: auth.status == AuthStatus.authenticating
                              ? null
                              : () => auth.signInWithEmailPassword(
                                    _emailController.text,
                                    _passwordController.text,
                                  ),
                          child: const Text("LOGIN"),
                        ),
                      ),
                      const SizedBox(width: 12),
                      Expanded(
                        child: ElevatedButton(
                          style: ElevatedButton.styleFrom(
                            backgroundColor: AppConstants.magentaNeon.withValues(alpha: 0.2),
                            foregroundColor: AppConstants.magentaNeon,
                            side: const BorderSide(color: AppConstants.magentaNeon),
                            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(6)),
                          ),
                          onPressed: auth.status == AuthStatus.authenticating
                              ? null
                              : () => auth.registerWithEmailPassword(
                                    _emailController.text,
                                    _passwordController.text,
                                  ),
                          child: const Text("REGISTER"),
                        ),
                      ),
                    ],
                  ),
                  const SizedBox(height: 16),

                  // Divider
                  const Row(
                    children: [
                      Expanded(child: Divider(color: Colors.white24)),
                      Padding(
                        padding: EdgeInsets.symmetric(horizontal: 8),
                        child: Text("OR", style: TextStyle(color: Colors.white54, fontSize: 12)),
                      ),
                      Expanded(child: Divider(color: Colors.white24)),
                    ],
                  ),
                  const SizedBox(height: 16),

                  // Google Sign-In Button
                  SizedBox(
                    width: double.infinity,
                    height: 46,
                    child: ElevatedButton.icon(
                      style: ElevatedButton.styleFrom(
                        backgroundColor: Colors.white,
                        foregroundColor: Colors.black87,
                        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(6)),
                      ),
                      icon: Image.network(
                        "https://www.gstatic.com/firebasejs/ui/2.0.0/images/auth/google.svg",
                        width: 18,
                        height: 18,
                        errorBuilder: (context, error, stackTrace) =>
                            const Icon(Icons.security, color: Colors.black87, size: 18),
                      ),
                      label: auth.status == AuthStatus.authenticating
                          ? const SizedBox(
                              width: 20,
                              height: 20,
                              child: CircularProgressIndicator(strokeWidth: 2, color: Colors.black),
                            )
                          : const Text(
                              "SIGN IN WITH GOOGLE",
                              style: TextStyle(fontWeight: FontWeight.bold, letterSpacing: 1.1),
                            ),
                      onPressed: auth.status == AuthStatus.authenticating
                          ? null
                          : () => auth.signInWithGoogle(),
                    ),
                  ),
                  const SizedBox(height: 12),

                  // Offline Simulation / Guest Bypass Button
                  SizedBox(
                    width: double.infinity,
                    height: 46,
                    child: OutlinedButton.icon(
                      style: OutlinedButton.styleFrom(
                        foregroundColor: AppConstants.cyanNeon,
                        side: const BorderSide(color: AppConstants.cyanNeon, width: 1.5),
                        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(6)),
                        backgroundColor: AppConstants.cyanNeon.withValues(alpha: 0.06),
                      ),
                      icon: const Icon(Icons.bolt, color: AppConstants.cyanNeon, size: 20),
                      onPressed: () => auth.loginAsGuest(),
                      label: const Text(
                        "ENTER AS LOCAL GUEST OPERATIVE",
                        style: TextStyle(
                          fontWeight: FontWeight.bold,
                          letterSpacing: 1.1,
                          fontSize: 13,
                        ),
                      ),
                    ),
                  ),
                  const SizedBox(height: 16),

                  // Security Architecture Notice
                  Container(
                    padding: const EdgeInsets.all(10),
                    decoration: BoxDecoration(
                      color: Colors.black38,
                      borderRadius: BorderRadius.circular(4),
                      border: Border.all(color: Colors.white10),
                    ),
                    child: const Row(
                      children: [
                        Icon(Icons.lock_outline, color: AppConstants.emeraldNeon, size: 16),
                        SizedBox(width: 8),
                        Expanded(
                          child: Text(
                            "Multi-tenant isolation enforced via JWT UUIDs and encrypted SQLite local partitioning.",
                            style: TextStyle(color: Colors.white60, fontSize: 10),
                          ),
                        ),
                      ],
                    ),
                  ),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}
