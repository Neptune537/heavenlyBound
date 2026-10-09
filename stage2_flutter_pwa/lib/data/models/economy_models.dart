/// Wemade MIR4-inspired Player-Driven Economy Models
/// Encapsulates Darksteel mining, refining, marketplace auction books, and gear forging.
library;

enum ItemRarity { common, uncommon, rare, epic, legendary }

enum ItemType { weapon, chassisArmor, martialScroll, refineMaterial }

class MarketItem {
  final String itemId;
  final String name;
  final ItemType type;
  final ItemRarity rarity;
  final int enhancementGrade; // e.g. +0 to +12
  final int basePower;
  final int priceSmi; // Price in $SMI / Tithe Credits
  final String sellerId;
  final String sellerCallsign;
  final String listedAt;

  MarketItem({
    required this.itemId,
    required this.name,
    required this.type,
    this.rarity = ItemRarity.rare,
    this.enhancementGrade = 0,
    required this.basePower,
    required this.priceSmi,
    required this.sellerId,
    required this.sellerCallsign,
    String? listedAt,
  }) : listedAt = listedAt ?? DateTime.now().toIso8601String();

  int get totalPower => basePower + (enhancementGrade * 18);

  MarketItem copyWith({
    String? itemId,
    String? name,
    ItemType? type,
    ItemRarity? rarity,
    int? enhancementGrade,
    int? basePower,
    int? priceSmi,
    String? sellerId,
    String? sellerCallsign,
    String? listedAt,
  }) {
    return MarketItem(
      itemId: itemId ?? this.itemId,
      name: name ?? this.name,
      type: type ?? this.type,
      rarity: rarity ?? this.rarity,
      enhancementGrade: enhancementGrade ?? this.enhancementGrade,
      basePower: basePower ?? this.basePower,
      priceSmi: priceSmi ?? this.priceSmi,
      sellerId: sellerId ?? this.sellerId,
      sellerCallsign: sellerCallsign ?? this.sellerCallsign,
      listedAt: listedAt ?? this.listedAt,
    );
  }

  Map<String, dynamic> toJson() => {
    'item_id': itemId,
    'name': name,
    'type': type.name,
    'rarity': rarity.name,
    'enhancement_grade': enhancementGrade,
    'base_power': basePower,
    'price_smi': priceSmi,
    'seller_id': sellerId,
    'seller_callsign': sellerCallsign,
    'listed_at': listedAt,
  };

  factory MarketItem.fromJson(Map<String, dynamic> json) {
    return MarketItem(
      itemId: json['item_id'] as String,
      name: json['name'] as String,
      type: ItemType.values.firstWhere((t) => t.name == json['type'], orElse: () => ItemType.weapon),
      rarity: ItemRarity.values.firstWhere((r) => r.name == json['rarity'], orElse: () => ItemRarity.rare),
      enhancementGrade: (json['enhancement_grade'] as num?)?.toInt() ?? 0,
      basePower: (json['base_power'] as num?)?.toInt() ?? 50,
      priceSmi: (json['price_smi'] as num?)?.toInt() ?? 100,
      sellerId: json['seller_id'] as String? ?? 'OP-MARKET',
      sellerCallsign: json['seller_callsign'] as String? ?? 'Master-Crafter',
      listedAt: json['listed_at'] as String?,
    );
  }
}

class DarksteelNode {
  final String nodeId;
  final String locationName;
  final double x;
  final double y;
  int remainingOre;
  final int maxOre;
  final bool isContested;

  DarksteelNode({
    required this.nodeId,
    required this.locationName,
    required this.x,
    required this.y,
    this.remainingOre = 500,
    this.maxOre = 500,
    this.isContested = false,
  });

  bool get isDepleted => remainingOre <= 0;

  int harvest(int amount) {
    final gathered = amount.clamp(0, remainingOre);
    remainingOre -= gathered;
    return gathered;
  }
}
