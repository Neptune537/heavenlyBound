import 'dart:math';
import 'package:flutter/material.dart';

enum ObserverMode {
  sentinelDrone,       // Airborne Tactical Recon Drone tracking the player
  rivalDuelist,        // Opponent's eyes staring directly at YOU
  terminalPartner,     // Dual-terminal co-op partner's watchtower viewpoint
}

class SecondPersonCamera {
  ObserverMode mode;
  double observerX;
  double observerY;
  double observerHeight; // Simulated Z elevation
  double targetAngle; // Angle towards player
  double fovZoom;

  SecondPersonCamera({
    this.mode = ObserverMode.sentinelDrone,
    this.observerX = 0,
    this.observerY = -120,
    this.observerHeight = 180,
    this.targetAngle = 0,
    this.fovZoom = 1.0,
  });

  /// Updates observer positioning relative to player's coordinates
  void updateObserverTracking(double playerX, double playerY, double deltaTime) {
    if (mode == ObserverMode.sentinelDrone) {
      // Drone orbits slightly behind and above player with smooth inertia
      final desiredX = playerX + 90 * cos(targetAngle);
      final desiredY = playerY + 90 * sin(targetAngle);
      observerX += (desiredX - observerX) * 0.1;
      observerY += (desiredY - observerY) * 0.1;
      targetAngle += 0.3 * deltaTime;
    } else if (mode == ObserverMode.rivalDuelist) {
      // Rival faces player from a combat standoff distance of 140px
      final dx = playerX - observerX;
      final dy = playerY - observerY;
      final dist = sqrt(dx * dx + dy * dy);
      if (dist > 160) {
        observerX += (dx / dist) * 40 * deltaTime;
        observerY += (dy / dist) * 40 * deltaTime;
      }
    } else if (mode == ObserverMode.terminalPartner) {
      // Fixed watchtower overlook
      observerX = 0;
      observerY = -240;
      observerHeight = 260;
    }
  }

  /// Converts world (x,y) to second-person screen viewport coordinates
  Offset worldToScreen(double x, double y, Size screenSize) {
    final centerX = screenSize.width / 2;
    final centerY = screenSize.height / 2;

    // View translation relative to the external observer
    final relX = (x - observerX) * fovZoom;
    final relY = (y - observerY) * fovZoom;

    // Perspective foreshortening
    final perspectiveFactor = (observerHeight / 180).clamp(0.6, 1.8);

    return Offset(
      centerX + relX,
      centerY + (relY * perspectiveFactor),
    );
  }

  String get observerDescription {
    switch (mode) {
      case ObserverMode.sentinelDrone:
        return "OBSERVER: SENTINEL DRONE // TACTICAL OVERLOOK";
      case ObserverMode.rivalDuelist:
        return "OBSERVER: RIVAL DUELIST // VIEW FROM OPPONENT'S EYES";
      case ObserverMode.terminalPartner:
        return "OBSERVER: TERMINAL-B PARTNER // OVERWATCH";
    }
  }
}
