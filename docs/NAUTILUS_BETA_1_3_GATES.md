# Nautilus Beta v1.3 validation gates

These are executable checks for the current implementation, not a claim that Beta v1.3 is released. In this codebase, **PoH means Proof of Health**. A heartbeat or a signed worker-reported execution time is not Proof of History or a measured network round trip.

## Spatial gate

- WGS84/ECEF positions remain `f64` until subtraction from the camera origin; GPU offsets may be `f32`.
- `SphericalQuadtreeTile::try_new` rejects non-finite or inverted bounds and out-of-range indices. `verify_anchor` compares a stored ECEF center with the center recomputed from tile bounds to within 1 mm. This is a numerical consistency tolerance; it does not express terrain or imagery accuracy.
- The DEM streamer splits coverage at the antimeridian and clears the active draw set on invalid camera coordinates. The 3D Tiles streamer rejects invalid ECEF/region bounds and non-finite geometric error before adding a content URI to the draw set.
- Round-trip tests include poles, the antimeridian, Atlantis and 100 km altitude. They measure ECEF error in meters.

Run from `heavenlyBound`:

```powershell
cargo test -p nautilus_world --lib
```

## Proof-of-Health gate

- Sebastian times the actual deterministic challenge computation and signature with a monotonic clock. The signed response includes a worker-reported millisecond duration; the local gate checks the full work against the challenge deadline without millisecond truncation.
- The verifier checks challenge identity, target DID, digest, signature and the signed reported duration. A challenger must separately measure request-to-response elapsed time and check freshness/replay policy before treating 250 ms as an end-to-end service objective.
- Memory below 10 MB, a binary below 500 KB, 20 ms execution, battery life and thermal performance are **unmeasured on Pi hardware**. They are not merge claims. Radio audio frequency is separate from canary scheduling.

Run from `Kuroshio Gyre/Atlantis` and `Sebastian`, respectively:

```powershell
cargo test -p atlantis_protocol test_poh_canary_challenge_and_spoof_detection --lib
cargo test test_sebastian_canary_solve_and_verify --bin sebastian_edge
```

## Tide Ledger gate

- Existing double-entry tests cover escrow lock, release and split paths. The audit now rejects duplicate transaction IDs, self transfers, zero/non-finite transaction amounts, missing accounts, invalid balances and invalid escrow amounts.
- The current ledger uses `f64` balances, permits direct account seeding and loads balances without replaying transaction history. Its debit/credit totals are calculated from the same transaction amount. Therefore this audit does **not** prove conservation from an immutable opening balance or full reconciliation after restart.
- Do not bind tile ownership, financial value or CYAN issuance to tile metadata until a canonical signed tile identity, integer-denominated amounts, durable journal replay and idempotent settlement are defined and tested.

Run from `Kuroshio Gyre/Atlantis`:

```powershell
cargo test -p tide_ledger --lib
```

## Deployment evidence

Record local tests, Pi device measurements and public service observations separately. No Pi load test, Reticulum packet-radio timing test, cross-node failover test or production ledger migration was performed for these changes. The Nautilus, protocol, ledger and Sebastian changes remain source-only until the relevant binaries are rebuilt and deployed through their normal release process.
