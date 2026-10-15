import 'dart:math';
import 'package:flutter/material.dart';
import '../core/constants/app_constants.dart';
import '../game/tactical_cards.dart';

/// Seraphim Tactical Tablet & Tabletop Deck HUD
/// Connects the Stage 1 Tabletop Core ($d20$ Innie Ascent & tactical card deck)
/// with the responsive Tablet / Foldable HUD.
class TacticalTabletDeck extends StatefulWidget {
  final int playerEnergy; // Command Points (CP) / Energy
  final Function(TacticalCard card, int d20Roll, bool isCrit)? onPlayCard;
  final VoidCallback onClose;

  const TacticalTabletDeck({
    super.key,
    this.playerEnergy = 10,
    this.onPlayCard,
    required this.onClose,
  });

  @override
  State<TacticalTabletDeck> createState() => _TacticalTabletDeckState();
}

class _TacticalTabletDeckState extends State<TacticalTabletDeck> with SingleTickerProviderStateMixin {
  late TabController _tabController;
  final List<String> _elementalHouses = [
    'All Houses',
    'House of Terra',
    'House of Tide',
    'House of Flame',
    'House of Gale',
  ];

  String _selectedHouse = 'All Houses';
  TacticalCard? _selectedCard;
  int _lastD20Roll = 0;
  bool _isRolling = false;
  String _lastRollOutcome = '--';
  Color _lastRollColor = Colors.white54;

  @override
  void initState() {
    super.initState();
    _tabController = TabController(length: _elementalHouses.length, vsync: this);
  }

  @override
  void dispose() {
    _tabController.dispose();
    super.dispose();
  }

  List<TacticalCard> get _displayedCards {
    if (_selectedHouse == 'All Houses') {
      return TitanTacticalRegistry.allTitanCards;
    }
    return TitanTacticalRegistry.getCardsForHouse(_selectedHouse);
  }

  void _executeD20AscentRoll(TacticalCard card) async {
    if (_isRolling) return;
    setState(() {
      _isRolling = true;
      _selectedCard = card;
    });

    // Simulate dice oscillation
    final rand = Random();
    int roll = 1;
    for (int i = 0; i < 6; i++) {
      await Future.delayed(const Duration(milliseconds: 60));
      if (!mounted) return;
      setState(() {
        _lastD20Roll = 1 + rand.nextInt(20);
      });
    }

    roll = 1 + rand.nextInt(20);
    final isCrit = roll == 20;
    final isSuccess = roll >= 12;

    setState(() {
      _lastD20Roll = roll;
      _isRolling = false;
      if (isCrit) {
        _lastRollOutcome = 'NATURAL 20: CELESTIAL OVERDRIVE!';
        _lastRollColor = AppConstants.emeraldNeon;
      } else if (isSuccess) {
        _lastRollOutcome = 'SUCCESS: INNIE ASCENT (DC 12)';
        _lastRollColor = AppConstants.cyanNeon;
      } else {
        _lastRollOutcome = 'DEFLECTED: INSUFFICIENT RESONANCE';
        _lastRollColor = AppConstants.magentaNeon;
      }
    });

    widget.onPlayCard?.call(card, roll, isCrit);
  }

  @override
  Widget build(BuildContext context) {
    return Container(
      width: double.infinity,
      height: 480,
      margin: const EdgeInsets.symmetric(horizontal: 10, vertical: 8),
      decoration: BoxDecoration(
        color: AppConstants.surfacePanel.withValues(alpha: 0.96),
        borderRadius: BorderRadius.circular(14),
        border: Border.all(color: AppConstants.cyanNeon.withValues(alpha: 0.85), width: 1.8),
        boxShadow: [
          BoxShadow(
            color: AppConstants.cyanNeon.withValues(alpha: 0.28),
            blurRadius: 22,
            spreadRadius: 2,
          ),
        ],
      ),
      child: Column(
        children: [
          // Header Ribbon
          Container(
            padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 10),
            decoration: BoxDecoration(
              color: Colors.black.withValues(alpha: 0.65),
              borderRadius: const BorderRadius.vertical(top: Radius.circular(14)),
              border: Border(bottom: BorderSide(color: AppConstants.cyanNeon.withValues(alpha: 0.35))),
            ),
            child: Row(
              children: [
                const Icon(Icons.tablet_mac, color: AppConstants.cyanNeon, size: 20),
                const SizedBox(width: 8),
                const Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        "SERAPHIM TACTICAL TABLET // TABLETOP CORE (\$d20)",
                        style: TextStyle(
                          color: Colors.white,
                          fontSize: 12,
                          fontWeight: FontWeight.w900,
                          letterSpacing: 1.2,
                        ),
                      ),
                      Text(
                        "Primordial Titan Tactical Decks • Innie Ascent Liturgy • CP Energy Grid",
                        style: TextStyle(color: AppConstants.textMuted, fontSize: 10),
                      ),
                    ],
                  ),
                ),
                // Energy/CP Status Counter
                Container(
                  padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 3),
                  decoration: BoxDecoration(
                    color: AppConstants.cyanNeon.withValues(alpha: 0.15),
                    borderRadius: BorderRadius.circular(6),
                    border: Border.all(color: AppConstants.cyanNeon.withValues(alpha: 0.5)),
                  ),
                  child: Row(
                    children: [
                      const Icon(Icons.bolt, color: AppConstants.amberGold, size: 14),
                      const SizedBox(width: 4),
                      Text(
                        "ENERGY: ${widget.playerEnergy} CP",
                        style: const TextStyle(
                          color: AppConstants.amberGold,
                          fontWeight: FontWeight.w900,
                          fontSize: 10,
                          letterSpacing: 0.8,
                        ),
                      ),
                    ],
                  ),
                ),
                const SizedBox(width: 8),
                // Close button
                InkWell(
                  onTap: widget.onClose,
                  borderRadius: BorderRadius.circular(16),
                  child: Container(
                    padding: const EdgeInsets.all(4),
                    decoration: BoxDecoration(
                      color: Colors.white10,
                      shape: BoxShape.circle,
                      border: Border.all(color: Colors.white24),
                    ),
                    child: const Icon(Icons.close, color: Colors.white70, size: 16),
                  ),
                ),
              ],
            ),
          ),

          // Elemental House Selector Bar
          Container(
            height: 38,
            color: Colors.black.withValues(alpha: 0.35),
            child: ListView.builder(
              scrollDirection: Axis.horizontal,
              padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
              itemCount: _elementalHouses.length,
              itemBuilder: (context, index) {
                final house = _elementalHouses[index];
                final isSelected = _selectedHouse == house;
                return Padding(
                  padding: const EdgeInsets.only(right: 6),
                  child: ChoiceChip(
                    label: Text(
                      house.toUpperCase(),
                      style: TextStyle(
                        fontSize: 9,
                        fontWeight: FontWeight.bold,
                        color: isSelected ? Colors.black : Colors.white70,
                      ),
                    ),
                    selected: isSelected,
                    selectedColor: AppConstants.cyanNeon,
                    backgroundColor: Colors.white.withValues(alpha: 0.05),
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(4)),
                    side: BorderSide(
                      color: isSelected ? AppConstants.cyanNeon : Colors.white12,
                    ),
                    onSelected: (val) {
                      if (val) {
                        setState(() => _selectedHouse = house);
                      }
                    },
                  ),
                );
              },
            ),
          ),

          // Main Tablet Body (Cards Grid + d20 Ascent HUD)
          Expanded(
            child: Row(
              children: [
                // Left Column: Tactical Card Hand
                Expanded(
                  flex: 3,
                  child: Container(
                    padding: const EdgeInsets.all(8),
                    child: GridView.builder(
                      itemCount: _displayedCards.length,
                      gridDelegate: const SliverGridDelegateWithFixedCrossAxisCount(
                        crossAxisCount: 2,
                        childAspectRatio: 1.45,
                        crossAxisSpacing: 8,
                        mainAxisSpacing: 8,
                      ),
                      itemBuilder: (context, index) {
                        final card = _displayedCards[index];
                        final isSelected = _selectedCard?.id == card.id;
                        return _buildTacticalCardWidget(card, isSelected);
                      },
                    ),
                  ),
                ),

                // Right Column: d20 Innie Ascent Dice Roller & Liturgical Formula Panel
                Container(
                  width: 280,
                  decoration: BoxDecoration(
                    color: Colors.black.withValues(alpha: 0.45),
                    border: Border(left: BorderSide(color: AppConstants.cyanNeon.withValues(alpha: 0.3))),
                  ),
                  padding: const EdgeInsets.all(12),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.center,
                    children: [
                      const Text(
                        "INNIE ASCENT D20 PROTOCOL",
                        style: TextStyle(
                          color: AppConstants.cyanNeon,
                          fontSize: 10,
                          fontWeight: FontWeight.w900,
                          letterSpacing: 1.1,
                        ),
                      ),
                      const SizedBox(height: 8),

                      // d20 Dice Display Box
                      Container(
                        width: 90,
                        height: 90,
                        decoration: BoxDecoration(
                          shape: BoxShape.circle,
                          color: Colors.black.withValues(alpha: 0.7),
                          border: Border.all(color: _lastRollColor, width: 2.0),
                          boxShadow: [
                            BoxShadow(
                              color: _lastRollColor.withValues(alpha: 0.35),
                              blurRadius: 14,
                            ),
                          ],
                        ),
                        child: Center(
                          child: Text(
                            _lastD20Roll > 0 ? "$_lastD20Roll" : "--",
                            style: TextStyle(
                              color: _lastRollColor,
                              fontSize: 32,
                              fontWeight: FontWeight.w900,
                              fontFamily: 'monospace',
                            ),
                          ),
                        ),
                      ),
                      const SizedBox(height: 6),
                      Text(
                        _lastRollOutcome,
                        textAlign: TextAlign.center,
                        style: TextStyle(
                          color: _lastRollColor,
                          fontSize: 9,
                          fontWeight: FontWeight.bold,
                          letterSpacing: 0.8,
                        ),
                      ),
                      const Divider(color: Colors.white24, height: 16),

                      // Selected Card Formula / Description
                      Expanded(
                        child: _selectedCard != null
                            ? SingleChildScrollView(
                                child: Column(
                                  crossAxisAlignment: CrossAxisAlignment.start,
                                  children: [
                                    Row(
                                      children: [
                                        Icon(_selectedCard!.icon, color: _selectedCard!.elementalColor, size: 16),
                                        const SizedBox(width: 6),
                                        Expanded(
                                          child: Text(
                                            _selectedCard!.name,
                                            style: TextStyle(
                                              color: _selectedCard!.elementalColor,
                                              fontSize: 11,
                                              fontWeight: FontWeight.w900,
                                            ),
                                          ),
                                        ),
                                      ],
                                    ),
                                    const SizedBox(height: 4),
                                    Text(
                                      "${_selectedCard!.popCultureTitan} • ${_selectedCard!.elementalHouse}",
                                      style: const TextStyle(color: Colors.white70, fontSize: 9),
                                    ),
                                    const SizedBox(height: 6),
                                    Text(
                                      _selectedCard!.description,
                                      style: const TextStyle(color: Colors.white60, fontSize: 9),
                                    ),
                                    const SizedBox(height: 6),
                                    Container(
                                      padding: const EdgeInsets.all(6),
                                      decoration: BoxDecoration(
                                        color: Colors.white.withValues(alpha: 0.05),
                                        borderRadius: BorderRadius.circular(4),
                                        border: Border.all(color: _selectedCard!.elementalColor.withValues(alpha: 0.3)),
                                      ),
                                      child: Column(
                                        crossAxisAlignment: CrossAxisAlignment.start,
                                        children: [
                                          const Text(
                                            "LITURGICAL FORMULA:",
                                            style: TextStyle(color: AppConstants.amberGold, fontSize: 8, fontWeight: FontWeight.bold),
                                          ),
                                          const SizedBox(height: 2),
                                          Text(
                                            _selectedCard!.liturgicalFormula,
                                            style: const TextStyle(color: Colors.white70, fontSize: 8, fontStyle: FontStyle.italic),
                                          ),
                                        ],
                                      ),
                                    ),
                                  ],
                                ),
                              )
                            : const Center(
                                child: Text(
                                  "Select a tactical card to initialize liturgical formula and roll \$d20",
                                  textAlign: TextAlign.center,
                                  style: TextStyle(color: Colors.white30, fontSize: 10),
                                ),
                              ),
                      ),
                      const SizedBox(height: 8),

                      // Trigger Action Button
                      SizedBox(
                        width: double.infinity,
                        child: ElevatedButton.icon(
                          style: ElevatedButton.styleFrom(
                            backgroundColor: _selectedCard != null
                                ? _selectedCard!.elementalColor.withValues(alpha: 0.25)
                                : Colors.white10,
                            side: BorderSide(
                              color: _selectedCard != null ? _selectedCard!.elementalColor : Colors.white24,
                            ),
                          ),
                          icon: Icon(
                            Icons.casino,
                            color: _selectedCard != null ? _selectedCard!.elementalColor : Colors.white38,
                            size: 16,
                          ),
                          label: Text(
                            _isRolling ? "ROLLING D20..." : "INVOKE ASCENT (\$d20)",
                            style: TextStyle(
                              color: _selectedCard != null ? Colors.white : Colors.white38,
                              fontSize: 10,
                              fontWeight: FontWeight.w900,
                              letterSpacing: 1.0,
                            ),
                          ),
                          onPressed: _selectedCard != null && !_isRolling
                              ? () => _executeD20AscentRoll(_selectedCard!)
                              : null,
                        ),
                      ),
                    ],
                  ),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildTacticalCardWidget(TacticalCard card, bool isSelected) {
    return InkWell(
      onTap: () => setState(() => _selectedCard = card),
      borderRadius: BorderRadius.circular(8),
      child: Container(
        padding: const EdgeInsets.all(8),
        decoration: BoxDecoration(
          color: isSelected
              ? card.elementalColor.withValues(alpha: 0.22)
              : Colors.black.withValues(alpha: 0.6),
          borderRadius: BorderRadius.circular(8),
          border: Border.all(
            color: isSelected ? card.elementalColor : card.elementalColor.withValues(alpha: 0.4),
            width: isSelected ? 2.0 : 1.0,
          ),
          boxShadow: isSelected
              ? [
                  BoxShadow(
                    color: card.elementalColor.withValues(alpha: 0.4),
                    blurRadius: 10,
                  )
                ]
              : null,
        ),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          mainAxisAlignment: MainAxisAlignment.spaceBetween,
          children: [
            Row(
              mainAxisAlignment: MainAxisAlignment.spaceBetween,
              children: [
                Expanded(
                  child: Row(
                    children: [
                      Icon(card.icon, color: card.elementalColor, size: 14),
                      const SizedBox(width: 4),
                      Expanded(
                        child: Text(
                          card.name,
                          overflow: TextOverflow.ellipsis,
                          style: TextStyle(
                            color: card.elementalColor,
                            fontSize: 10,
                            fontWeight: FontWeight.w900,
                          ),
                        ),
                      ),
                    ],
                  ),
                ),
                Container(
                  padding: const EdgeInsets.symmetric(horizontal: 4, vertical: 1),
                  decoration: BoxDecoration(
                    color: AppConstants.amberGold.withValues(alpha: 0.2),
                    borderRadius: BorderRadius.circular(4),
                    border: Border.all(color: AppConstants.amberGold.withValues(alpha: 0.6)),
                  ),
                  child: Text(
                    "${card.energyCost} CP",
                    style: const TextStyle(
                      color: AppConstants.amberGold,
                      fontSize: 8,
                      fontWeight: FontWeight.bold,
                    ),
                  ),
                ),
              ],
            ),
            Text(
              card.quote,
              maxLines: 2,
              overflow: TextOverflow.ellipsis,
              style: const TextStyle(
                color: Colors.white70,
                fontSize: 8,
                fontStyle: FontStyle.italic,
              ),
            ),
            Row(
              mainAxisAlignment: MainAxisAlignment.spaceBetween,
              children: [
                Text(
                  card.cardType.name.toUpperCase(),
                  style: TextStyle(
                    color: card.elementalColor.withValues(alpha: 0.8),
                    fontSize: 8,
                    fontWeight: FontWeight.bold,
                  ),
                ),
                if (card.damage > 0)
                  Text(
                    "💥 ${card.damage}",
                    style: const TextStyle(color: Colors.redAccent, fontSize: 8, fontWeight: FontWeight.bold),
                  )
                else if (card.shield > 0)
                  Text(
                    "🛡️ ${card.shield}",
                    style: const TextStyle(color: AppConstants.cyanNeon, fontSize: 8, fontWeight: FontWeight.bold),
                  ),
              ],
            ),
          ],
        ),
      ),
    );
  }
}
