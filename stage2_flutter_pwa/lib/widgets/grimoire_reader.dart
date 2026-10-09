import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import '../core/constants/app_constants.dart';
import '../providers/narrative_provider.dart';
import 'cyber_controls.dart';

class GrimoireReaderView extends StatelessWidget {
  const GrimoireReaderView({super.key});

  @override
  Widget build(BuildContext context) {
    final narrative = context.watch<NarrativeProvider>();

    if (narrative.isLoading) {
      return const Center(
        child: CircularProgressIndicator(color: AppConstants.cyanNeon),
      );
    }

    final selected = narrative.selectedChapter;

    return Row(
      children: [
        // Chapters Master List (Sidebar / Drawer)
        Material(
          color: AppConstants.surfacePanel,
          child: SizedBox(
            width: 240,
            child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              const Padding(
                padding: EdgeInsets.all(12),
                child: Row(
                  children: [
                    Icon(Icons.auto_stories, color: AppConstants.cyanNeon, size: 18),
                    SizedBox(width: 8),
                    Text(
                      "ENCRYPTED GRIMOIRE",
                      style: TextStyle(
                        color: AppConstants.cyanNeon,
                        fontSize: 11,
                        fontWeight: FontWeight.bold,
                        letterSpacing: 1.2,
                      ),
                    ),
                  ],
                ),
              ),
              const Divider(color: Colors.white24, height: 1),
              Expanded(
                child: ListView.builder(
                  itemCount: narrative.chapters.length,
                  itemBuilder: (context, index) {
                    final chapter = narrative.chapters[index];
                    final isSelected = selected?.chapterId == chapter.chapterId;

                    return ListTile(
                      dense: true,
                      selected: isSelected,
                      selectedTileColor: AppConstants.cyanNeon.withValues(alpha: 0.15),
                      leading: Icon(
                        chapter.isEncrypted ? Icons.lock : Icons.lock_open,
                        color: isSelected ? AppConstants.cyanNeon : Colors.white38,
                        size: 16,
                      ),
                      title: Text(
                        chapter.title,
                        style: TextStyle(
                          color: isSelected ? Colors.white : Colors.white70,
                          fontSize: 12,
                          fontWeight: isSelected ? FontWeight.bold : FontWeight.normal,
                        ),
                      ),
                      subtitle: Text(
                        chapter.dateCode,
                        style: const TextStyle(color: AppConstants.textMuted, fontSize: 10),
                      ),
                      onTap: () => narrative.selectChapter(chapter),
                    );
                  },
                ),
              ),
            ],
          ),
        ),
      ),

        const VerticalDivider(color: Colors.white24, width: 1),

        // Chapter Content & Dialogue Tree Reader
        Expanded(
          child: selected == null
              ? const Center(
                  child: Text("Select a chapter from the grimoire", style: TextStyle(color: Colors.white38)),
                )
              : SingleChildScrollView(
                  padding: const EdgeInsets.all(20),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Row(
                        mainAxisAlignment: MainAxisAlignment.spaceBetween,
                        children: [
                          Column(
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: [
                              Text(
                                selected.title.toUpperCase(),
                                style: const TextStyle(
                                  color: Colors.white,
                                  fontSize: 18,
                                  fontWeight: FontWeight.w900,
                                  letterSpacing: 1.2,
                                ),
                              ),
                              Text(
                                "Datecode: ${selected.dateCode} // Cached locally via SQLite",
                                style: const TextStyle(color: AppConstants.amberGold, fontSize: 11),
                              ),
                            ],
                          ),
                          Container(
                            padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
                            decoration: BoxDecoration(
                              color: AppConstants.emeraldNeon.withValues(alpha: 0.2),
                              borderRadius: BorderRadius.circular(4),
                              border: Border.all(color: AppConstants.emeraldNeon, width: 1),
                            ),
                            child: const Row(
                              children: [
                                Icon(Icons.offline_bolt, color: AppConstants.emeraldNeon, size: 14),
                                SizedBox(width: 4),
                                Text(
                                  "OFFLINE READY",
                                  style: TextStyle(
                                    color: AppConstants.emeraldNeon,
                                    fontSize: 10,
                                    fontWeight: FontWeight.bold,
                                  ),
                                ),
                              ],
                            ),
                          ),
                        ],
                      ),
                      const SizedBox(height: 16),
                      Text(
                        selected.content,
                        style: const TextStyle(color: AppConstants.textMain, fontSize: 14, height: 1.6),
                      ),
                      const SizedBox(height: 24),

                      // Interactive Dialogue Tree
                      if (narrative.activeDialogueNode != null) ...[
                        const Divider(color: Colors.white24),
                        const SizedBox(height: 12),
                        CyberCard(
                          borderColor: AppConstants.cyanNeon,
                          child: Column(
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: [
                              Text(
                                narrative.activeDialogueNode!.speaker,
                                style: const TextStyle(
                                  color: AppConstants.cyanNeon,
                                  fontSize: 11,
                                  fontWeight: FontWeight.bold,
                                  letterSpacing: 1.2,
                                ),
                              ),
                              const SizedBox(height: 4),
                              Text(
                                narrative.activeDialogueNode!.dialogue,
                                style: const TextStyle(color: Colors.white, fontSize: 13, fontStyle: FontStyle.italic),
                              ),
                              const SizedBox(height: 12),
                              ...narrative.activeDialogueNode!.choices.map((choice) => Padding(
                                    padding: const EdgeInsets.only(top: 6),
                                    child: SizedBox(
                                      width: double.infinity,
                                      child: CyberButton(
                                        label: "${choice.text} (DC ${choice.requirementDC})",
                                        color: AppConstants.amberGold,
                                        onPressed: () => narrative.chooseDialogueOption(choice),
                                      ),
                                    ),
                                  )),
                            ],
                          ),
                        ),
                      ],
                    ],
                  ),
                ),
        ),
      ],
    );
  }
}
