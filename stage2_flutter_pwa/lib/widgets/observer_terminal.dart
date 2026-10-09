import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import '../core/constants/app_constants.dart';
import '../providers/terminal_provider.dart';
import 'cyber_controls.dart';

/// Live Multi-Observer Pass-and-Play Split-Screen Terminal
/// Supports tablets, foldables, and mobile screens with dynamic layout orientation.
class ObserverTerminalView extends StatefulWidget {
  const ObserverTerminalView({super.key});

  @override
  State<ObserverTerminalView> createState() => _ObserverTerminalViewState();
}

class _ObserverTerminalViewState extends State<ObserverTerminalView> {
  late TextEditingController _controllerA;
  late TextEditingController _controllerB;

  @override
  void initState() {
    super.initState();
    _controllerA = TextEditingController();
    _controllerB = TextEditingController();
  }

  @override
  void dispose() {
    _controllerA.dispose();
    _controllerB.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final terminalProvider = context.watch<TerminalProvider>();

    return LayoutBuilder(
      builder: (context, constraints) {
        final isWideScreen = constraints.maxWidth >= 720;

        return Column(
          children: [
            // Top Telemetry Banner
            Container(
              padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
              decoration: BoxDecoration(
                color: AppConstants.surfacePanel,
                border: Border(
                  bottom: BorderSide(color: AppConstants.cyanNeon.withValues(alpha: 0.3)),
                ),
              ),
              child: Row(
                mainAxisAlignment: MainAxisAlignment.spaceBetween,
                children: [
                  const Row(
                    children: [
                      Icon(Icons.hub, color: AppConstants.cyanNeon, size: 16),
                      SizedBox(width: 8),
                      Text(
                        "NEURAL LINK: DUAL OBSERVER MODE",
                        style: TextStyle(
                          color: AppConstants.cyanNeon,
                          fontSize: 11,
                          fontWeight: FontWeight.bold,
                          letterSpacing: 1.2,
                        ),
                      ),
                    ],
                  ),
                  Row(
                    children: [
                      Text(
                        "BREACH SHARDS: ${terminalProvider.breachShardsAccumulated}",
                        style: const TextStyle(
                          color: AppConstants.amberGold,
                          fontSize: 11,
                          fontWeight: FontWeight.bold,
                        ),
                      ),
                      const SizedBox(width: 12),
                      Container(
                        padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                        decoration: BoxDecoration(
                          color: AppConstants.magentaNeon.withValues(alpha: 0.2),
                          borderRadius: BorderRadius.circular(4),
                          border: Border.all(color: AppConstants.magentaNeon, width: 0.8),
                        ),
                        child: Text(
                          "COMBO x${terminalProvider.synergyComboMultiplier}",
                          style: const TextStyle(
                            color: AppConstants.magentaNeon,
                            fontSize: 10,
                            fontWeight: FontWeight.bold,
                          ),
                        ),
                      ),
                    ],
                  ),
                ],
              ),
            ),

            // Dynamic Split Layout (Horizontal for Tablet/Foldable, Vertical for Compact Mobile)
            Expanded(
              child: isWideScreen
                  ? Row(
                      crossAxisAlignment: CrossAxisAlignment.stretch,
                      children: [
                        Expanded(
                          child: _buildOperatorPane(
                            context: context,
                            title: "OBSERVER TERMINAL A",
                            themeColor: AppConstants.cyanNeon,
                            operatorId: terminalProvider.operatorA.operatorId,
                            callsign: terminalProvider.operatorA.callsign,
                            role: terminalProvider.operatorA.bandRole,
                            controller: _controllerA,
                            lastRoll: terminalProvider.lastRollA,
                            onChanged: terminalProvider.updatePromptA,
                            onSubmit: () {
                              terminalProvider.submitTerminalAction('A');
                              _controllerA.clear();
                            },
                          ),
                        ),
                        _buildDivider(isVertical: true),
                        Expanded(
                          child: _buildOperatorPane(
                            context: context,
                            title: "OBSERVER TERMINAL B",
                            themeColor: AppConstants.magentaNeon,
                            operatorId: terminalProvider.operatorB.operatorId,
                            callsign: terminalProvider.operatorB.callsign,
                            role: terminalProvider.operatorB.bandRole,
                            controller: _controllerB,
                            lastRoll: terminalProvider.lastRollB,
                            onChanged: terminalProvider.updatePromptB,
                            onSubmit: () {
                              terminalProvider.submitTerminalAction('B');
                              _controllerB.clear();
                            },
                          ),
                        ),
                      ],
                    )
                  : Column(
                      children: [
                        Expanded(
                          child: _buildOperatorPane(
                            context: context,
                            title: "OBSERVER TERMINAL A",
                            themeColor: AppConstants.cyanNeon,
                            operatorId: terminalProvider.operatorA.operatorId,
                            callsign: terminalProvider.operatorA.callsign,
                            role: terminalProvider.operatorA.bandRole,
                            controller: _controllerA,
                            lastRoll: terminalProvider.lastRollA,
                            onChanged: terminalProvider.updatePromptA,
                            onSubmit: () {
                              terminalProvider.submitTerminalAction('A');
                              _controllerA.clear();
                            },
                          ),
                        ),
                        _buildDivider(isVertical: false),
                        Expanded(
                          child: _buildOperatorPane(
                            context: context,
                            title: "OBSERVER TERMINAL B",
                            themeColor: AppConstants.magentaNeon,
                            operatorId: terminalProvider.operatorB.operatorId,
                            callsign: terminalProvider.operatorB.callsign,
                            role: terminalProvider.operatorB.bandRole,
                            controller: _controllerB,
                            lastRoll: terminalProvider.lastRollB,
                            onChanged: terminalProvider.updatePromptB,
                            onSubmit: () {
                              terminalProvider.submitTerminalAction('B');
                              _controllerB.clear();
                            },
                          ),
                        ),
                      ],
                    ),
            ),

            // Simultaneous Co-Op Maneuver Bar & Tactical Feed
            _buildCoopExecutionPanel(context, terminalProvider),
          ],
        );
      },
    );
  }

  Widget _buildDivider({required bool isVertical}) {
    return Container(
      width: isVertical ? 2 : double.infinity,
      height: isVertical ? double.infinity : 2,
      decoration: BoxDecoration(
        gradient: LinearGradient(
          colors: const [AppConstants.cyanNeon, AppConstants.magentaNeon],
          begin: isVertical ? Alignment.topCenter : Alignment.centerLeft,
          end: isVertical ? Alignment.bottomCenter : Alignment.centerRight,
        ),
        boxShadow: [
          BoxShadow(
            color: AppConstants.cyanNeon.withValues(alpha: 0.4),
            blurRadius: 4,
          ),
        ],
      ),
    );
  }

  Widget _buildOperatorPane({
    required BuildContext context,
    required String title,
    required Color themeColor,
    required String operatorId,
    required String callsign,
    required String role,
    required TextEditingController controller,
    required int lastRoll,
    required Function(String) onChanged,
    required VoidCallback onSubmit,
  }) {
    return Container(
      padding: const EdgeInsets.all(12),
      color: AppConstants.backgroundDark,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          // Operator Header & ID Registration
          Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    title,
                    style: TextStyle(
                      color: themeColor,
                      fontSize: 12,
                      fontWeight: FontWeight.w900,
                      letterSpacing: 1.5,
                    ),
                  ),
                  Text(
                    "$callsign // $operatorId",
                    style: const TextStyle(
                      color: Colors.white,
                      fontSize: 13,
                      fontWeight: FontWeight.bold,
                    ),
                  ),
                ],
              ),
              Container(
                padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
                decoration: BoxDecoration(
                  color: themeColor.withValues(alpha: 0.15),
                  border: Border.all(color: themeColor, width: 1),
                  borderRadius: BorderRadius.circular(4),
                ),
                child: Text(
                  role,
                  style: TextStyle(
                    color: themeColor,
                    fontSize: 9,
                    fontWeight: FontWeight.w700,
                  ),
                ),
              ),
            ],
          ),
          const SizedBox(height: 12),

          // Tactical Prompt Input Area
          Expanded(
            child: Container(
              padding: const EdgeInsets.all(8),
              decoration: BoxDecoration(
                color: AppConstants.surfacePanel,
                borderRadius: BorderRadius.circular(6),
                border: Border.all(color: themeColor.withValues(alpha: 0.3)),
              ),
              child: TextField(
                controller: controller,
                onChanged: onChanged,
                maxLines: null,
                style: const TextStyle(color: Colors.white, fontSize: 13),
                decoration: InputDecoration(
                  hintText: "Enter tactical prompt (e.g. Innie Ascent Breach d20, Kinetic Stride)...",
                  hintStyle: TextStyle(color: Colors.white.withValues(alpha: 0.3), fontSize: 11),
                  border: InputBorder.none,
                ),
              ),
            ),
          ),
          const SizedBox(height: 8),

          // Roll Metric & Individual Dispatch Button
          Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              Row(
                children: [
                  const Text(
                    "LAST d20: ",
                    style: TextStyle(color: AppConstants.textMuted, fontSize: 10),
                  ),
                  Text(
                    lastRoll > 0 ? "$lastRoll" : "--",
                    style: TextStyle(
                      color: lastRoll >= 12 ? AppConstants.emeraldNeon : AppConstants.magentaNeon,
                      fontSize: 14,
                      fontWeight: FontWeight.bold,
                    ),
                  ),
                ],
              ),
              CyberButton(
                label: "DISPATCH SOLO",
                color: themeColor,
                onPressed: onSubmit,
              ),
            ],
          ),
        ],
      ),
    );
  }

  Widget _buildCoopExecutionPanel(BuildContext context, TerminalProvider provider) {
    return Container(
      padding: const EdgeInsets.all(12),
      decoration: BoxDecoration(
        color: AppConstants.surfacePanel,
        border: Border(top: BorderSide(color: AppConstants.cyanNeon.withValues(alpha: 0.4))),
      ),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          // Simultaneous Co-op Action Trigger
          SizedBox(
            width: double.infinity,
            height: 44,
            child: ElevatedButton(
              style: ElevatedButton.styleFrom(
                backgroundColor: AppConstants.surfacePanelLight,
                side: const BorderSide(color: AppConstants.cyanNeon, width: 1.5),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(6)),
                elevation: 4,
              ),
              onPressed: provider.isExecutingCoop
                  ? null
                  : () {
                      provider.executeSimultaneousCoopManeuver();
                      _controllerA.clear();
                      _controllerB.clear();
                    },
              child: Row(
                mainAxisAlignment: MainAxisAlignment.center,
                children: [
                  const Icon(Icons.flash_on, color: AppConstants.amberGold, size: 18),
                  const SizedBox(width: 8),
                  Text(
                    provider.isExecutingCoop
                        ? "RESOLVING LIFO CHAIN COMBO..."
                        : "EXECUTE SIMULTANEOUS COOPERATIVE MANEUVER",
                    style: const TextStyle(
                      color: Colors.white,
                      fontSize: 12,
                      fontWeight: FontWeight.w900,
                      letterSpacing: 1.4,
                    ),
                  ),
                ],
              ),
            ),
          ),
          const SizedBox(height: 8),

          // Mini Feed Logs (Latest 2 Entries)
          Container(
            height: 52,
            width: double.infinity,
            padding: const EdgeInsets.all(6),
            decoration: BoxDecoration(
              color: Colors.black45,
              borderRadius: BorderRadius.circular(4),
            ),
            child: ListView.builder(
              reverse: true,
              itemCount: provider.tacticalFeed.take(3).length,
              itemBuilder: (context, index) {
                final entry = provider.tacticalFeed[index];
                return Padding(
                  padding: const EdgeInsets.symmetric(vertical: 1),
                  child: Text(
                    "[${entry.timestamp}] [${entry.source}] ${entry.message}",
                    style: TextStyle(
                      color: entry.isSuccess ? AppConstants.cyanNeon : AppConstants.magentaNeon,
                      fontSize: 9,
                      fontFamily: 'monospace',
                    ),
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                  ),
                );
              },
            ),
          ),
        ],
      ),
    );
  }
}
