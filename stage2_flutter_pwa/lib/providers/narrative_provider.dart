import 'package:flutter/foundation.dart';
import '../data/local/encrypted_sqlite_db.dart';
import '../data/models/narrative_chapter.dart';

class NarrativeProvider extends ChangeNotifier {
  final EncryptedSqliteDb _db;
  List<NarrativeChapter> _chapters = [];
  NarrativeChapter? _selectedChapter;
  DialogueNode? _activeDialogueNode;
  bool _isLoading = false;

  NarrativeProvider({required EncryptedSqliteDb db}) : _db = db {
    _loadOrSeedChapters();
  }

  List<NarrativeChapter> get chapters => List.unmodifiable(_chapters);
  NarrativeChapter? get selectedChapter => _selectedChapter;
  DialogueNode? get activeDialogueNode => _activeDialogueNode;
  bool get isLoading => _isLoading;

  Future<void> _loadOrSeedChapters() async {
    _isLoading = true;
    notifyListeners();

    try {
      _chapters = await _db.getCachedChapters();

      if (_chapters.isEmpty) {
        // Seed default daily narrative chapters into encrypted SQLite
        final seedChapter1 = NarrativeChapter(
          chapterId: "CHAP-001-AETHER-DAWN",
          title: "Chapter I: The Severed Citadel",
          dateCode: "CY-2026.09.04",
          content: "The sky above the Neo-Olympian Grid fractured into iridescent neon fissures. The Seraphim Mark-II armor units hummed with resonant kinetic feedback as the Outie Sanctum initiated telemetry locks...",
          dialogueTree: [
            const DialogueNode(
              nodeId: "NODE-1",
              speaker: "ARCHON SYSTEM",
              dialogue: "Warning: Perimeter firewall breach detected at Sector 7. Operator ID required for severance override.",
              choices: [
                DialogueChoice(text: "Execute Innie Ascent Protocol (\$d20)", nextNodeId: "NODE-2", requirementDC: 12),
                DialogueChoice(text: "Raise Kinetic Bulwark Ward", nextNodeId: "NODE-3", requirementDC: 10),
              ],
            ),
            const DialogueNode(
              nodeId: "NODE-2",
              speaker: "VANGUARD OPERATIVE",
              dialogue: "Neural synch verified. Deploying Super Sentai chassis burst dampeners.",
              choices: [],
            ),
            const DialogueNode(
              nodeId: "NODE-3",
              speaker: "AEGIS SYNTHESIZER",
              dialogue: "Barrier polarized to 432Hz harmonic frequency. Incoming daemon halted.",
              choices: [],
            ),
          ],
        );

        final seedChapter2 = NarrativeChapter(
          chapterId: "CHAP-002-ZODIAC-ECHO",
          title: "Chapter II: Echoes of the Zodiac",
          dateCode: "CY-2026.09.05",
          content: "Inside the Tech Club subterranean workshop, the band adjusted the resonant harmonic frequencies of the Fluorite 3D chassis. Each chassis piece responded to the celestial sign of its wielder...",
          dialogueTree: [],
        );

        await _db.cacheChapter(seedChapter1);
        await _db.cacheChapter(seedChapter2);
        _chapters = await _db.getCachedChapters();
      }

      if (_chapters.isNotEmpty) {
        final firstChapter = _chapters.first;
        _selectedChapter = firstChapter;
        if (firstChapter.dialogueTree.isNotEmpty) {
          _activeDialogueNode = firstChapter.dialogueTree.first;
        }
      }
    } catch (e) {
      debugPrint('[NarrativeProvider] Failed to load chapters: $e');
    }

    _isLoading = false;
    notifyListeners();
  }

  void selectChapter(NarrativeChapter chapter) {
    _selectedChapter = chapter;
    if (chapter.dialogueTree.isNotEmpty) {
      _activeDialogueNode = chapter.dialogueTree.first;
    } else {
      _activeDialogueNode = null;
    }
    notifyListeners();
  }

  void chooseDialogueOption(DialogueChoice choice) {
    final chapter = _selectedChapter;
    if (chapter == null) return;
    try {
      final nextNode = chapter.dialogueTree.firstWhere(
        (node) => node.nodeId == choice.nextNodeId,
      );
      _activeDialogueNode = nextNode;
      notifyListeners();
    } catch (_) {}
  }
}
