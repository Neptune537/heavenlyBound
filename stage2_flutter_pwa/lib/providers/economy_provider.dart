import 'dart:math';
import 'package:flutter/foundation.dart';
import '../data/models/economy_models.dart';
import '../core/network/websocket_client.dart';
import '../data/models/seraphim_schema.dart';

class EconomyProvider extends ChangeNotifier {
  final WebSocketClient _wsClient;

  // Player Stash & Currencies
  int _darksteelOre = 850;
  int _smiBullion = 340; // $SMI
  int _aetherShards = 1450;
  bool _isMining = false;
  bool _isSmelting = false;

  // Active Mining Nodes in the MMO World
  final List<DarksteelNode> _nodes = [
    DarksteelNode(nodeId: "NODE-VALLEY-01", locationName: "Bicheon Valley Outpost", x: 120, y: 80, remainingOre: 420),
    DarksteelNode(nodeId: "NODE-VOID-02", locationName: "Seraph Severance Ridge", x: -160, y: 140, remainingOre: 310),
    DarksteelNode(nodeId: "NODE-SANCTUM-03", locationName: "Celestial Quarry Core", x: 60, y: -200, remainingOre: 500),
  ];

  // Active Player Marketplace Listings
  final List<MarketItem> _marketItems = [
    MarketItem(
      itemId: "MKT-WPN-01",
      name: "Dragon-Ascent Azure Glaive",
      type: ItemType.weapon,
      rarity: ItemRarity.epic,
      enhancementGrade: 7,
      basePower: 120,
      priceSmi: 280,
      sellerId: "OP-GUILD-LEADER",
      sellerCallsign: "Grandmaster-Tao",
    ),
    MarketItem(
      itemId: "MKT-ARM-02",
      name: "Super Sentai Kinetic Pauldrons",
      type: ItemType.chassisArmor,
      rarity: ItemRarity.rare,
      enhancementGrade: 5,
      basePower: 85,
      priceSmi: 150,
      sellerId: "OP-VANGUARD",
      sellerCallsign: "Aegis-Striker",
    ),
    MarketItem(
      itemId: "MKT-SCR-03",
      name: "Xianxia Void Qi Manual [Vol. III]",
      type: ItemType.martialScroll,
      rarity: ItemRarity.legendary,
      enhancementGrade: 0,
      basePower: 200,
      priceSmi: 650,
      sellerId: "OP-MERCHANT-09",
      sellerCallsign: "SilkRoad-Oracle",
    ),
  ];

  EconomyProvider({required WebSocketClient wsClient}) : _wsClient = wsClient;

  int get darksteelOre => _darksteelOre;
  int get smiBullion => _smiBullion;
  int get aetherShards => _aetherShards;
  bool get isMining => _isMining;
  bool get isSmelting => _isSmelting;
  List<DarksteelNode> get nodes => List.unmodifiable(_nodes);
  List<MarketItem> get marketItems => List.unmodifiable(_marketItems);

  /// Mine Darksteel from an active field node
  Future<int> mineNode(String nodeId) async {
    _isMining = true;
    notifyListeners();

    await Future.delayed(const Duration(milliseconds: 600));
    final nodeIndex = _nodes.indexWhere((n) => n.nodeId == nodeId);
    int harvested = 0;

    if (nodeIndex != -1) {
      harvested = _nodes[nodeIndex].harvest(40);
      _darksteelOre += harvested;
    }

    _isMining = false;
    notifyListeners();

    // Dispatch telemetry
    _wsClient.dispatchAction(SeraphimPayload(
      playerId: "LOCAL-OPERATIVE",
      zodiacProfile: const ZodiacProfile(sign: "Taurus", element: "Earth", affinity: "Darksteel Resonance"),
      action: "darksteel_mined",
      shardCount: _aetherShards,
      metadata: {'node_id': nodeId, 'harvested': harvested, 'total_ore': _darksteelOre},
    ));

    return harvested;
  }

  /// Wemade-style Smelting: Refine Darksteel Ore into $SMI Bullion
  /// (Rate: 100 Darksteel Ore -> 10 $SMI)
  Future<bool> smeltDarksteel(int oreAmount) async {
    if (_darksteelOre < oreAmount || oreAmount < 100) return false;

    _isSmelting = true;
    notifyListeners();

    await Future.delayed(const Duration(milliseconds: 800));

    final smiYield = (oreAmount / 10).floor();
    _darksteelOre -= oreAmount;
    _smiBullion += smiYield;

    _isSmelting = false;
    notifyListeners();

    _wsClient.dispatchAction(SeraphimPayload(
      playerId: "LOCAL-OPERATIVE",
      zodiacProfile: const ZodiacProfile(sign: "Aries", element: "Fire", affinity: "Alchemical Smelting"),
      action: "smelt_darksteel",
      shardCount: _aetherShards,
      metadata: {'ore_spent': oreAmount, 'smi_gained': smiYield, 'smi_balance': _smiBullion},
    ));

    return true;
  }

  /// Purchase an item from the decentralized player marketplace
  Future<bool> buyMarketItem(String itemId) async {
    final index = _marketItems.indexWhere((i) => i.itemId == itemId);
    if (index == -1) return false;

    final item = _marketItems[index];
    if (_smiBullion < item.priceSmi) return false;

    _smiBullion -= item.priceSmi;
    _marketItems.removeAt(index);
    notifyListeners();

    _wsClient.dispatchAction(SeraphimPayload(
      playerId: "LOCAL-OPERATIVE",
      zodiacProfile: const ZodiacProfile(sign: "Scorpio", element: "Water", affinity: "Commerce Exchange"),
      action: "market_purchase",
      shardCount: _aetherShards,
      metadata: {'item_id': item.itemId, 'price_smi': item.priceSmi, 'seller': item.sellerId},
    ));

    return true;
  }

  /// List an item onto the marketplace
  void listMarketItem(MarketItem item) {
    _marketItems.insert(0, item);
    notifyListeners();
  }

  /// Enhancement Forge: Upgrade equipment grade (+0 to +12)
  Map<String, dynamic> enhanceEquipment(MarketItem item) {
    if (_darksteelOre < 50 || _aetherShards < 30) {
      return {'success': false, 'message': 'Insufficient Darksteel or Aether Shards for forge.'};
    }

    _darksteelOre -= 50;
    _aetherShards -= 30;

    final rand = Random();
    final roll = rand.nextInt(100);
    // Success rate decreases as grade increases
    final successThreshold = max(25, 90 - (item.enhancementGrade * 8));

    if (roll < successThreshold) {
      final upgraded = item.copyWith(enhancementGrade: item.enhancementGrade + 1);
      final index = _marketItems.indexWhere((i) => i.itemId == item.itemId);
      if (index != -1) _marketItems[index] = upgraded;
      notifyListeners();
      return {'success': true, 'item': upgraded, 'message': 'SUCCESS! Grade enhanced to +${upgraded.enhancementGrade}!'};
    } else {
      notifyListeners();
      return {'success': false, 'item': item, 'message': 'Enhancement failed. Ore consumed, item intact.'};
    }
  }
}
