# Upgrade 5: TitheX Geoeconomic Territory Yields

**Assigned Agent:** `fluonder-economy-agent`  
**Reference Document:** `third_party/tithX/AGENTS.md §V1 Development Order`  
**Target Subsystems:** `stage2_flutter_pwa/lib/providers/economy_provider.dart`, `stage2_flutter_pwa/lib/widgets/mmo_game_canvas.dart`

---

## 1. Architectural Objective
Tie the planetary Fluonder directly to the TitheX economic engine and the double-entry `TitheLedger`. Bases and harvesting pylons deployed across the globe passively generate $TITHE tokens and planetary defense reserves. Players participate in quadratic DAO voting to allocate planetary defense shields against roaming Titan Boss incursions.

---

## 2. Technical Requirements

### 2.1 Double-Entry Node Reconciliation
Every deployed forward base generates idle resource yield based on territory control:
$$\text{Yield} = \text{BaseRate} \times \text{SectorResourceDensity} \times (1.0 - \text{DamagePenalty})$$
- 90% goes to player's liquid operational account.
- 10% auto-tithes to the Planetary Defense Treasury (TitheX PDA vault).
- Recorded via double-entry transaction:
  ```
  Debit:  TerritoryYieldExpense
  Credit: PlayerOperationalBalance (90%)
  Credit: PlanetaryDefenseTreasury (10%)
  ```

### 2.2 Quadratic Shield Voting ($V = \sqrt{\text{Stake}}$)
- Continental defense councils (Triton's 7 Daughters) vote on which continental sectors receive orbital shield protection:
  - Voting power scales quadratically: $V = \sqrt{\text{TITHE Staked}}$ to prevent whale domination.
  - Protected sectors display glowing golden planetary defense rings on the Fluonder.
  - Unshielded sectors suffer higher Titan Boss spawn rates.

---

## 3. Build & Verification Steps
1. Wire `EconomyProvider` with territory node yield dispatchers.
2. Render passive income tick indicators above player bases on the Fluonder.
3. Add sector voting modal accessible by clicking any continental sector on the globe.
