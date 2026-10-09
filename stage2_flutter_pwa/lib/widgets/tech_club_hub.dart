import 'package:flutter/material.dart';
import '../core/constants/app_constants.dart';
import 'cyber_controls.dart';

class AcademyGlitch {
  final String id;
  final String title;
  final String severity; // CRITICAL, MODERATE, LOW
  final String sector;
  final int rewardShards;
  bool isResolved;

  AcademyGlitch({
    required this.id,
    required this.title,
    required this.severity,
    required this.sector,
    required this.rewardShards,
    this.isResolved = false,
  });
}

class TechClubHubView extends StatefulWidget {
  const TechClubHubView({super.key});

  @override
  State<TechClubHubView> createState() => _TechClubHubViewState();
}

class _TechClubHubViewState extends State<TechClubHubView> {
  final List<AcademyGlitch> _glitches = [
    AcademyGlitch(
      id: "GLITCH-701",
      title: "Resonant Matrix Overload in Sector 4",
      severity: "CRITICAL",
      sector: "Audio-Visual Lab",
      rewardShards: 250,
    ),
    AcademyGlitch(
      id: "GLITCH-702",
      title: "Desynchronized LIFO Chain Buffers",
      severity: "MODERATE",
      sector: "Cyber Gym Stance Rig",
      rewardShards: 120,
    ),
    AcademyGlitch(
      id: "GLITCH-703",
      title: "Aetherial Grounding Leak in Band Rehearsal Hall",
      severity: "LOW",
      sector: "Sub-level 2",
      rewardShards: 60,
    ),
  ];

  final List<String> _bandSchedule = [
    "18:00 UTC - Seraphic Distortion Tuning (Synthesizer Calibration)",
    "20:00 UTC - Cooperative Stance Synchronization (Fluorite 3D)",
    "22:30 UTC - Late Night Innie Ascent d20 Tabletop Crawl",
  ];

  @override
  Widget build(BuildContext context) {
    return SingleChildScrollView(
      padding: const EdgeInsets.all(16),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          // Header Card
          const CyberCard(
            borderColor: AppConstants.amberGold,
            child: Row(
              children: [
                Icon(Icons.school, color: AppConstants.amberGold, size: 28),
                SizedBox(width: 12),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        "NEO-OLYMPIA TECH CLUB // HQ",
                        style: TextStyle(
                          color: Colors.white,
                          fontSize: 16,
                          fontWeight: FontWeight.w900,
                          letterSpacing: 1.2,
                        ),
                      ),
                      Text(
                        "Academy Glitch Monitoring & Band Rehearsal Operations",
                        style: TextStyle(color: AppConstants.textMuted, fontSize: 11),
                      ),
                    ],
                  ),
                ),
              ],
            ),
          ),
          const SizedBox(height: 16),

          // Glitches Management Section
          Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              Text(
                "ACTIVE ACADEMY GLITCHES (${_glitches.where((g) => !g.isResolved).length})",
                style: const TextStyle(
                  color: AppConstants.cyanNeon,
                  fontSize: 12,
                  fontWeight: FontWeight.bold,
                  letterSpacing: 1.2,
                ),
              ),
              CyberButton(
                label: "SCAN GRID",
                icon: Icons.radar,
                color: AppConstants.cyanNeon,
                onPressed: () {
                  ScaffoldMessenger.of(context).showSnackBar(
                    const SnackBar(content: Text("Grid sweep complete. No new anomalies detected.")),
                  );
                },
              ),
            ],
          ),
          const SizedBox(height: 8),

          ..._glitches.map((glitch) => Padding(
                padding: const EdgeInsets.only(bottom: 8),
                child: CyberCard(
                  borderColor: glitch.isResolved
                      ? AppConstants.emeraldNeon.withValues(alpha: 0.4)
                      : (glitch.severity == 'CRITICAL' ? AppConstants.magentaNeon : AppConstants.cyanNeon.withValues(alpha: 0.4)),
                  child: Row(
                    children: [
                      Icon(
                        glitch.isResolved ? Icons.check_circle : Icons.warning_amber_rounded,
                        color: glitch.isResolved
                            ? AppConstants.emeraldNeon
                            : (glitch.severity == 'CRITICAL' ? AppConstants.magentaNeon : AppConstants.amberGold),
                        size: 20,
                      ),
                      const SizedBox(width: 12),
                      Expanded(
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            Text(
                              "[${glitch.id}] ${glitch.title}",
                              style: TextStyle(
                                color: Colors.white,
                                fontSize: 13,
                                fontWeight: FontWeight.w600,
                                decoration: glitch.isResolved ? TextDecoration.lineThrough : null,
                              ),
                            ),
                            Text(
                              "Sector: ${glitch.sector} // Bounty: +${glitch.rewardShards} Shards",
                              style: const TextStyle(color: AppConstants.textMuted, fontSize: 10),
                            ),
                          ],
                        ),
                      ),
                      CyberButton(
                        label: glitch.isResolved ? "RESOLVED" : "PATCH",
                        color: glitch.isResolved ? AppConstants.emeraldNeon : AppConstants.cyanNeon,
                        onPressed: glitch.isResolved
                            ? null
                            : () {
                                setState(() {
                                  glitch.isResolved = true;
                                });
                              },
                      ),
                    ],
                  ),
                ),
              )),

          const SizedBox(height: 16),

          // Band Session Schedules
          const Text(
            "BAND REHEARSALS & SIMULATION LABS",
            style: TextStyle(
              color: AppConstants.magentaNeon,
              fontSize: 12,
              fontWeight: FontWeight.bold,
              letterSpacing: 1.2,
            ),
          ),
          const SizedBox(height: 8),
          CyberCard(
            borderColor: AppConstants.magentaNeon.withValues(alpha: 0.4),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: _bandSchedule.map((session) {
                return Padding(
                  padding: const EdgeInsets.symmetric(vertical: 6),
                  child: Row(
                    children: [
                      const Icon(Icons.music_note, color: AppConstants.magentaNeon, size: 16),
                      const SizedBox(width: 8),
                      Expanded(
                        child: Text(
                          session,
                          style: const TextStyle(color: Colors.white, fontSize: 12),
                        ),
                      ),
                    ],
                  ),
                );
              }).toList(),
            ),
          ),
        ],
      ),
    );
  }
}
