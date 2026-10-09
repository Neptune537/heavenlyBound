import 'dart:convert';
import 'package:flutter/foundation.dart';
import 'package:sqflite_common_ffi/sqflite_ffi.dart';
import '../models/narrative_chapter.dart';
import '../models/seraphim_schema.dart';
import '../../core/security/encryption_service.dart';
import '../../core/constants/app_constants.dart';

class EncryptedSqliteDb {
  static EncryptedSqliteDb? _instance;
  Database? _database;
  final EncryptionService _encryptionService;
  String? _masterKey;

  final Map<String, NarrativeChapter> _inMemoryChapters = {};
  final List<Map<String, dynamic>> _inMemoryMutations = [];

  EncryptedSqliteDb._internal(this._encryptionService);

  static EncryptedSqliteDb getInstance({EncryptionService? encryptionService}) {
    _instance ??= EncryptedSqliteDb._internal(encryptionService ?? EncryptionService());
    return _instance!;
  }

  Future<Database?> get database async {
    if (kIsWeb) return null;
    if (_database != null) return _database;
    try {
      _database = await _initDatabase();
      return _database;
    } catch (e) {
      debugPrint("[EncryptedSqliteDb] Local database error: $e");
      return null;
    }
  }

  Future<Database> _initDatabase() async {
    if (kIsWeb) {
      throw UnsupportedError("SQLite database is not supported on web");
    }
    _masterKey = await _encryptionService.getOrCreateMasterDbKey();

    // Use FFI on desktop platforms if applicable
    if (defaultTargetPlatform == TargetPlatform.windows || defaultTargetPlatform == TargetPlatform.linux) {
      sqfliteFfiInit();
      databaseFactory = databaseFactoryFfi;
    }

    final dbPath = await getDatabasesPath();
    final path = "$dbPath/${AppConstants.sqliteDbFilename}";

    return await openDatabase(
      path,
      version: 1,
      onCreate: (db, version) async {
        // Encrypted local grimoire chapters
        await db.execute('''
          CREATE TABLE IF NOT EXISTS grimoire_chapters (
            chapter_id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            date_code TEXT NOT NULL,
            content TEXT NOT NULL,
            dialogue_tree_json TEXT NOT NULL,
            is_encrypted INTEGER NOT NULL DEFAULT 1,
            cached_at TEXT NOT NULL
          )
        ''');

        // Zodiac & Operative profiles
        await db.execute('''
          CREATE TABLE IF NOT EXISTS zodiac_profiles (
            player_id TEXT PRIMARY KEY,
            sign TEXT NOT NULL,
            element TEXT NOT NULL,
            affinity TEXT NOT NULL,
            shard_count INTEGER NOT NULL,
            last_synced TEXT NOT NULL
          )
        ''');

        // Offline mutation queue for WebSocket reconnection replay
        await db.execute('''
          CREATE TABLE IF NOT EXISTS offline_mutation_queue (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            action_payload TEXT NOT NULL,
            created_at TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'PENDING'
          )
        ''');
      },
    );
  }

  // --- Grimoire Operations ---

  Future<void> cacheChapter(NarrativeChapter chapter) async {
    if (kIsWeb) {
      _inMemoryChapters[chapter.chapterId] = chapter;
      return;
    }
    final db = await database;
    if (db == null) {
      _inMemoryChapters[chapter.chapterId] = chapter;
      return;
    }
    final key = _masterKey ?? await _encryptionService.getOrCreateMasterDbKey();

    // Encrypt chapter content before committing to disk
    final encryptedContent = _encryptionService.encryptText(chapter.content, key);

    await db.insert(
      'grimoire_chapters',
      {
        'chapter_id': chapter.chapterId,
        'title': chapter.title,
        'date_code': chapter.dateCode,
        'content': encryptedContent,
        'dialogue_tree_json': jsonEncode(chapter.dialogueTree.map((d) => d.toJson()).toList()),
        'is_encrypted': 1,
        'cached_at': DateTime.now().toIso8601String(),
      },
      conflictAlgorithm: ConflictAlgorithm.replace,
    );
  }

  Future<List<NarrativeChapter>> getCachedChapters() async {
    if (kIsWeb) {
      return _inMemoryChapters.values.toList();
    }
    final db = await database;
    if (db == null) return _inMemoryChapters.values.toList();
    final key = _masterKey ?? await _encryptionService.getOrCreateMasterDbKey();
    final List<Map<String, dynamic>> maps = await db.query('grimoire_chapters', orderBy: 'date_code DESC');

    return maps.map((map) {
      String content = map['content'] as String;
      if ((map['is_encrypted'] as int) == 1) {
        try {
          content = _encryptionService.decryptText(content, key);
        } catch (_) {
          // Decryption fallback if already raw
        }
      }
      return NarrativeChapter(
        chapterId: map['chapter_id'] as String,
        title: map['title'] as String,
        dateCode: map['date_code'] as String,
        content: content,
        dialogueTree: (jsonDecode(map['dialogue_tree_json'] as String) as List)
            .map((e) => DialogueNode.fromJson(e as Map<String, dynamic>))
            .toList(),
        isEncrypted: (map['is_encrypted'] as int) == 1,
        cachedAt: DateTime.parse(map['cached_at'] as String),
      );
    }).toList();
  }

  // --- Offline Mutation Queue ---

  Future<void> enqueueOfflineMutation(SeraphimPayload payload) async {
    if (kIsWeb) {
      _inMemoryMutations.add({
        'id': _inMemoryMutations.length + 1,
        'action_payload': payload.toRawJson(),
        'created_at': DateTime.now().toIso8601String(),
        'status': 'PENDING',
      });
      return;
    }
    final db = await database;
    if (db == null) return;
    await db.insert('offline_mutation_queue', {
      'action_payload': payload.toRawJson(),
      'created_at': DateTime.now().toIso8601String(),
      'status': 'PENDING',
    });
  }

  Future<List<Map<String, dynamic>>> getPendingMutations() async {
    if (kIsWeb) {
      return List.from(_inMemoryMutations.where((m) => m['status'] == 'PENDING'));
    }
    final db = await database;
    if (db == null) return [];
    return await db.query(
      'offline_mutation_queue',
      where: 'status = ?',
      whereArgs: ['PENDING'],
      orderBy: 'id ASC',
    );
  }

  Future<void> markMutationResolved(int id) async {
    if (kIsWeb) {
      _inMemoryMutations.removeWhere((m) => m['id'] == id);
      return;
    }
    final db = await database;
    if (db == null) return;
    await db.delete('offline_mutation_queue', where: 'id = ?', whereArgs: [id]);
  }
}
