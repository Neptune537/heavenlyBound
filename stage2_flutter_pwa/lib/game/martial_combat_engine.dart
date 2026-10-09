import 'dart:math';
import 'package:flutter/material.dart';

enum MartialStance { dragonAscent, shadowMantis, tigerBulwark, craneStriker }

class DamageNumber {
  final double x;
  final double y;
  final int damage;
  final bool isCrit;
  double opacity = 1.0;
  double offsetY = 0.0;

  DamageNumber({required this.x, required this.y, required this.damage, this.isCrit = false});
}

class MartialCombatEngine extends ChangeNotifier {
  // Player Stats
  int maxHp = 1000;
  int currentHp = 920;
  double maxQi = 100.0;
  double currentQi = 85.0;
  int comboCount = 0;
  int totalKills = 14;
  MartialStance currentStance = MartialStance.dragonAscent;

  // Active Combat State
  bool isAttacking = false;
  bool isDashing = false;
  bool isParrying = false;
  String lastSkillUsed = "Ready";

  final List<DamageNumber> damageNumbers = [];

  void setStance(MartialStance stance) {
    currentStance = stance;
    notifyListeners();
  }

  /// Skill 1: Dragon Palm Strike (Light Qi Combo)
  void executeDragonPalm(Function(int damage, bool isCrit) onHit) {
    if (isAttacking) return;
    isAttacking = true;
    lastSkillUsed = "Dragon Palm Strike";

    final rand = Random();
    final isCrit = rand.nextDouble() < 0.35;
    final dmg = isCrit ? 140 : 85;

    comboCount++;
    currentQi = (currentQi + 10).clamp(0.0, maxQi);
    onHit(dmg, isCrit);

    Future.delayed(const Duration(milliseconds: 250), () {
      isAttacking = false;
      notifyListeners();
    });
    notifyListeners();
  }

  /// Skill 2: Gale Sweep Kick (AOE Guard Break)
  void executeGaleSweep(Function(int damage, bool isCrit) onHit) {
    if (currentQi < 20 || isAttacking) return;
    currentQi -= 20;
    isAttacking = true;
    lastSkillUsed = "Gale Sweep Kick";

    comboCount += 2;
    onHit(180, true);

    Future.delayed(const Duration(milliseconds: 350), () {
      isAttacking = false;
      notifyListeners();
    });
    notifyListeners();
  }

  /// Skill 3: Celestial Chi Burst (Projected Qi Wave)
  void executeChiBurst(Function(int damage, bool isCrit) onHit) {
    if (currentQi < 35 || isAttacking) return;
    currentQi -= 35;
    isAttacking = true;
    lastSkillUsed = "Celestial Chi Burst";

    comboCount += 3;
    onHit(320, true);

    Future.delayed(const Duration(milliseconds: 400), () {
      isAttacking = false;
      notifyListeners();
    });
    notifyListeners();
  }

  /// Skill 4: Shadow Step Dash (I-Frame Evasion)
  void executeShadowDash() {
    if (currentQi < 15 || isDashing) return;
    currentQi -= 15;
    isDashing = true;
    lastSkillUsed = "Shadow Step Dash";

    Future.delayed(const Duration(milliseconds: 300), () {
      isDashing = false;
      notifyListeners();
    });
    notifyListeners();
  }

  /// Skill 5: Kinetic Qi Parry (Parry window)
  void executeParry() {
    isParrying = true;
    lastSkillUsed = "Kinetic Qi Parry";

    Future.delayed(const Duration(milliseconds: 500), () {
      isParrying = false;
      notifyListeners();
    });
    notifyListeners();
  }

  void spawnDamageText(double x, double y, int damage, bool isCrit) {
    damageNumbers.add(DamageNumber(x: x, y: y, damage: damage, isCrit: isCrit));
    notifyListeners();
  }

  void updateDamageNumbers(double deltaTime) {
    for (int i = damageNumbers.length - 1; i >= 0; i--) {
      final d = damageNumbers[i];
      d.offsetY -= 40 * deltaTime;
      d.opacity -= 1.2 * deltaTime;
      if (d.opacity <= 0) {
        damageNumbers.removeAt(i);
      }
    }
  }

  void regenerateQi(double deltaTime) {
    if (currentQi < maxQi) {
      currentQi = (currentQi + 8 * deltaTime).clamp(0.0, maxQi);
    }
  }
}
