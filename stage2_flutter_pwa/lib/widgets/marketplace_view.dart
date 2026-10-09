import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import '../core/constants/app_constants.dart';
import '../data/models/economy_models.dart';
import '../providers/economy_provider.dart';
import 'cyber_controls.dart';

class MarketplaceView extends StatefulWidget {
  const MarketplaceView({super.key});

  @override
  State<MarketplaceView> createState() => _MarketplaceViewState();
}

class _MarketplaceViewState extends State<MarketplaceView> {
  int _activeTab = 0; // 0: Browse, 1: Smelting Forge, 2: Gear Enhancement

  @override
  Widget build(BuildContext context) {
    final economy = context.watch<EconomyProvider>();

    return Container(
      color: AppConstants.backgroundDark,
      child: Column(
        children: [
          // Top Economy Currency Header (Wemade MIR4-style Wallet)
          Container(
            padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 10),
            decoration: BoxDecoration(
              color: AppConstants.surfacePanel,
              border: Border(bottom: BorderSide(color: AppConstants.cyanNeon.withValues(alpha: 0.3))),
            ),
            child: Row(
              mainAxisAlignment: MainAxisAlignment.spaceBetween,
              children: [
                const Row(
                  children: [
                    Icon(Icons.storefront, color: AppConstants.cyanNeon, size: 18),
                    SizedBox(width: 8),
                    Text(
                      "DECENTRALIZED BAZAAR // WEMADE ECONOMY",
                      style: TextStyle(color: Colors.white, fontSize: 11, fontWeight: FontWeight.w900, letterSpacing: 1.2),
                    ),
                  ],
                ),
                Wrap(
                  spacing: 14,
                  children: [
                    _buildBalancePill("DARKSTEEL ORE", "${economy.darksteelOre}", const Color(0xFF94A3B8), Icons.terrain),
                    _buildBalancePill("\$SMI BULLION", "${economy.smiBullion}", AppConstants.amberGold, Icons.monetization_on),
                    _buildBalancePill("AETHER SHARDS", "${economy.aetherShards}", AppConstants.cyanNeon, Icons.diamond),
                  ],
                ),
              ],
            ),
          ),

          // Economy Sub-navigation
          Container(
            color: AppConstants.surfacePanelLight,
            child: Row(
              children: [
                _buildSubNavTab(0, "MARKETPLACE AUCTIONS"),
                _buildSubNavTab(1, "DARKSTEEL SMELTER (10:1 \$SMI)"),
                _buildSubNavTab(2, "ENHANCEMENT FORGE (+1 TO +12)"),
              ],
            ),
          ),

          // Active Sub-view
          Expanded(
            child: IndexedStack(
              index: _activeTab,
              children: [
                _buildMarketList(context, economy),
                _buildSmeltingPanel(context, economy),
                _buildEnhancementForge(context, economy),
              ],
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildBalancePill(String label, String amount, Color color, IconData icon) {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
      decoration: BoxDecoration(
        color: color.withValues(alpha: 0.12),
        borderRadius: BorderRadius.circular(4),
        border: Border.all(color: color.withValues(alpha: 0.5), width: 0.8),
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          Icon(icon, color: color, size: 12),
          const SizedBox(width: 6),
          Text("$label: ", style: TextStyle(color: color.withValues(alpha: 0.8), fontSize: 9, fontWeight: FontWeight.bold)),
          Text(amount, style: TextStyle(color: color, fontSize: 11, fontWeight: FontWeight.w900)),
        ],
      ),
    );
  }

  Widget _buildSubNavTab(int index, String title) {
    final isSelected = _activeTab == index;
    return Expanded(
      child: InkWell(
        onTap: () => setState(() => _activeTab = index),
        child: Container(
          padding: const EdgeInsets.symmetric(vertical: 10),
          decoration: BoxDecoration(
            border: Border(bottom: BorderSide(color: isSelected ? AppConstants.cyanNeon : Colors.transparent, width: 2)),
          ),
          child: Center(
            child: Text(
              title,
              style: TextStyle(
                color: isSelected ? AppConstants.cyanNeon : Colors.white54,
                fontSize: 10,
                fontWeight: isSelected ? FontWeight.w900 : FontWeight.w600,
                letterSpacing: 1.1,
              ),
            ),
          ),
        ),
      ),
    );
  }

  Widget _buildMarketList(BuildContext context, EconomyProvider economy) {
    return ListView.builder(
      padding: const EdgeInsets.all(16),
      itemCount: economy.marketItems.length,
      itemBuilder: (context, index) {
        final item = economy.marketItems[index];

        return Padding(
          padding: const EdgeInsets.only(bottom: 10),
          child: CyberCard(
            borderColor: item.rarity == ItemRarity.legendary ? AppConstants.amberGold : AppConstants.cyanNeon,
            child: Row(
              children: [
                Container(
                  width: 44,
                  height: 44,
                  decoration: BoxDecoration(
                    color: Colors.black38,
                    borderRadius: BorderRadius.circular(6),
                    border: Border.all(color: Colors.white24),
                  ),
                  child: Center(
                    child: Text(
                      "+${item.enhancementGrade}",
                      style: const TextStyle(color: AppConstants.amberGold, fontWeight: FontWeight.w900, fontSize: 14),
                    ),
                  ),
                ),
                const SizedBox(width: 14),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Row(
                        children: [
                          Text(
                            item.name,
                            style: const TextStyle(color: Colors.white, fontSize: 13, fontWeight: FontWeight.bold),
                          ),
                          const SizedBox(width: 8),
                          Container(
                            padding: const EdgeInsets.symmetric(horizontal: 5, vertical: 1),
                            decoration: BoxDecoration(
                              color: AppConstants.magentaNeon.withValues(alpha: 0.2),
                              borderRadius: BorderRadius.circular(3),
                            ),
                            child: Text(
                              item.rarity.name.toUpperCase(),
                              style: const TextStyle(color: AppConstants.magentaNeon, fontSize: 8, fontWeight: FontWeight.bold),
                            ),
                          ),
                        ],
                      ),
                      const SizedBox(height: 4),
                      Text(
                        "Power: ${item.totalPower} // Seller: ${item.sellerCallsign}",
                        style: const TextStyle(color: AppConstants.textMuted, fontSize: 10),
                      ),
                    ],
                  ),
                ),
                Column(
                  crossAxisAlignment: CrossAxisAlignment.end,
                  children: [
                    Text(
                      "${item.priceSmi} \$SMI",
                      style: const TextStyle(color: AppConstants.amberGold, fontSize: 14, fontWeight: FontWeight.w900),
                    ),
                    const SizedBox(height: 4),
                    CyberButton(
                      label: "BUY NOW",
                      color: AppConstants.cyanNeon,
                      onPressed: () async {
                        final ok = await economy.buyMarketItem(item.itemId);
                        if (context.mounted) {
                          ScaffoldMessenger.of(context).showSnackBar(
                            SnackBar(content: Text(ok ? "Item acquired from marketplace!" : "Insufficient \$SMI balance!")),
                          );
                        }
                      },
                    ),
                  ],
                ),
              ],
            ),
          ),
        );
      },
    );
  }

  Widget _buildSmeltingPanel(BuildContext context, EconomyProvider economy) {
    return Center(
      child: ConstrainedBox(
        constraints: const BoxConstraints(maxWidth: 480),
        child: Padding(
          padding: const EdgeInsets.all(24),
          child: CyberCard(
            borderColor: AppConstants.amberGold,
            padding: const EdgeInsets.all(20),
            child: Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                const Icon(Icons.fireplace, color: AppConstants.amberGold, size: 48),
                const SizedBox(height: 12),
                const Text(
                  "DARKSTEEL SMELTING FORGE",
                  style: TextStyle(color: Colors.white, fontSize: 16, fontWeight: FontWeight.w900, letterSpacing: 1.5),
                ),
                const SizedBox(height: 6),
                const Text(
                  "Smelt raw mined Darksteel ore into pure tradeable \$SMI bullion.\nWemade Standard Exchange Rate: 100 Darksteel = 10 \$SMI.",
                  textAlign: TextAlign.center,
                  style: TextStyle(color: AppConstants.textMuted, fontSize: 11),
                ),
                const SizedBox(height: 20),
                CyberButton(
                  label: economy.isSmelting ? "SMELTING..." : "SMELT 100 DARKSTEEL (YIELDS 10 \$SMI)",
                  color: AppConstants.amberGold,
                  onPressed: (economy.isSmelting || economy.darksteelOre < 100)
                      ? null
                      : () => economy.smeltDarksteel(100),
                ),
                const SizedBox(height: 10),
                CyberButton(
                  label: economy.isSmelting ? "SMELTING..." : "SMELT 500 DARKSTEEL (YIELDS 50 \$SMI)",
                  color: AppConstants.amberGold,
                  onPressed: (economy.isSmelting || economy.darksteelOre < 500)
                      ? null
                      : () => economy.smeltDarksteel(500),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }

  Widget _buildEnhancementForge(BuildContext context, EconomyProvider economy) {
    return ListView.builder(
      padding: const EdgeInsets.all(16),
      itemCount: economy.marketItems.length,
      itemBuilder: (context, index) {
        final item = economy.marketItems[index];

        return Padding(
          padding: const EdgeInsets.only(bottom: 10),
          child: CyberCard(
            borderColor: AppConstants.magentaNeon,
            child: Row(
              mainAxisAlignment: MainAxisAlignment.spaceBetween,
              children: [
                Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text("${item.name} (+${item.enhancementGrade})", style: const TextStyle(color: Colors.white, fontWeight: FontWeight.bold, fontSize: 13)),
                    Text("Total Power: ${item.totalPower} (Next: +18)", style: const TextStyle(color: AppConstants.textMuted, fontSize: 10)),
                  ],
                ),
                CyberButton(
                  label: "ENHANCE FORGE (COST 50 ORE)",
                  color: AppConstants.magentaNeon,
                  onPressed: () {
                    final res = economy.enhanceEquipment(item);
                    ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(res['message'] as String)));
                  },
                ),
              ],
            ),
          ),
        );
      },
    );
  }
}
