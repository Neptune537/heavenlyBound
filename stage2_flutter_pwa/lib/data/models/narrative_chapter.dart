import 'dart:convert';

class DialogueChoice {
  final String text;
  final String nextNodeId;
  final int requirementDC;

  const DialogueChoice({
    required this.text,
    required this.nextNodeId,
    this.requirementDC = 0,
  });

  Map<String, dynamic> toJson() => {
    'text': text,
    'next_node_id': nextNodeId,
    'requirement_dc': requirementDC,
  };

  factory DialogueChoice.fromJson(Map<String, dynamic> json) {
    return DialogueChoice(
      text: json['text'] as String? ?? '',
      nextNodeId: json['next_node_id'] as String? ?? '',
      requirementDC: (json['requirement_dc'] as num?)?.toInt() ?? 0,
    );
  }
}

class DialogueNode {
  final String nodeId;
  final String speaker;
  final String dialogue;
  final List<DialogueChoice> choices;

  const DialogueNode({
    required this.nodeId,
    required this.speaker,
    required this.dialogue,
    required this.choices,
  });

  Map<String, dynamic> toJson() => {
    'node_id': nodeId,
    'speaker': speaker,
    'dialogue': dialogue,
    'choices': choices.map((c) => c.toJson()).toList(),
  };

  factory DialogueNode.fromJson(Map<String, dynamic> json) {
    return DialogueNode(
      nodeId: json['node_id'] as String? ?? 'NODE-0',
      speaker: json['speaker'] as String? ?? 'ARCHON',
      dialogue: json['dialogue'] as String? ?? '...',
      choices: (json['choices'] as List<dynamic>?)
              ?.map((c) => DialogueChoice.fromJson(c as Map<String, dynamic>))
              .toList() ??
          [],
    );
  }
}

class NarrativeChapter {
  final String chapterId;
  final String title;
  final String dateCode;
  final String content;
  final List<DialogueNode> dialogueTree;
  final bool isEncrypted;
  final DateTime cachedAt;

  NarrativeChapter({
    required this.chapterId,
    required this.title,
    required this.dateCode,
    required this.content,
    required this.dialogueTree,
    this.isEncrypted = false,
    DateTime? cachedAt,
  }) : cachedAt = cachedAt ?? DateTime.now();

  Map<String, dynamic> toMap() => {
    'chapter_id': chapterId,
    'title': title,
    'date_code': dateCode,
    'content': content,
    'dialogue_tree_json': jsonEncode(dialogueTree.map((n) => n.toJson()).toList()),
    'is_encrypted': isEncrypted ? 1 : 0,
    'cached_at': cachedAt.toIso8601String(),
  };

  factory NarrativeChapter.fromMap(Map<String, dynamic> map) {
    List<DialogueNode> parsedTree = [];
    if (map['dialogue_tree_json'] != null) {
      try {
        final decoded = jsonDecode(map['dialogue_tree_json'] as String) as List;
        parsedTree = decoded.map((item) => DialogueNode.fromJson(item as Map<String, dynamic>)).toList();
      } catch (_) {}
    }

    return NarrativeChapter(
      chapterId: map['chapter_id'] as String,
      title: map['title'] as String,
      dateCode: map['date_code'] as String,
      content: map['content'] as String,
      dialogueTree: parsedTree,
      isEncrypted: (map['is_encrypted'] as int?) == 1,
      cachedAt: DateTime.tryParse(map['cached_at'] as String? ?? '') ?? DateTime.now(),
    );
  }
}
