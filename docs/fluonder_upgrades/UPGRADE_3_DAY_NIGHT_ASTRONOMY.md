# Upgrade 3: Dynamic Day/Night Terminator & Astronomy Engine

**Assigned Agent:** `fluonder-astronomy-agent`  
**Reference Document:** `third_party/tithX/docs/order_-1.md §3.1`  
**Target Subsystems:** `stage2_flutter_pwa/lib/game/astronomy_engine.dart`, `stage2_flutter_pwa/lib/widgets/mmo_game_canvas.dart`

---

## 1. Architectural Objective
Bring the Fluonder to life with a physically accurate day/night cycle driven by real UTC time. The sunlit hemisphere reflects ocean specular glare and vibrant daylight continents, while the night hemisphere reveals glowing city lights, illuminated base shield domes, and a twilight atmospheric gradient.

---

## 2. Technical Requirements

### 2.1 Subsolar Point Computation
Calculate the Sun's coordinates $(\lambda_{\odot}, \phi_{\odot})$ from the current UTC timestamp:
1. **Day of Year ($N$)** & **Hour Angle ($H$)**:
   $$\text{Declination } \delta_{\odot} = -23.44^\circ \times \cos\left(\frac{360^\circ}{365} \cdot (N + 10)\right)$$
   $$\text{Solar Longitude } \lambda_{\odot} = -(UTC_{\text{hour}} + UTC_{\text{minute}} / 60.0 - 12.0) \times 15.0^\circ$$

### 2.2 Spherical Terminator Calculation
For any spherical vertex $P(\lambda, \phi)$ on Earth:
$$\cos\theta_{\odot} = \sin\phi \sin\delta_{\odot} + \cos\phi \cos\delta_{\odot} \cos(\lambda - \lambda_{\odot})$$
- $\cos\theta_{\odot} > 0.15$: **Full Daylight** (radiant continental biomes, sapphire ocean).
- $-0.15 \le \cos\theta_{\odot} \le 0.15$: **Twilight Belt** (amber/crimson atmospheric dusk).
- $\cos\theta_{\odot} < -0.15$: **Night Hemisphere** (dark midnight shade, illuminated city lights).

### 2.3 Night-Side Illumination Features
1. **Global City Lights**:
   - Golden/cyan pixel clusters illuminated across major metropolitan centers on the night side (Tokyo, New York, London, Paris, Shanghai, Los Angeles).
2. **Citadel Shield Luminescence**:
   - In nighttime sectors, base defense domes emit intense pulsating cyan neon glow with volumetric blur filters.
3. **First-Person Skybox Alignment**:
   - In FPS mode, the horizon line tints to twilight crimson or midnight starry black matching the player's local solar angle.

---

## 3. Build & Verification Steps
1. Create `AstronomyEngine` in `stage2_flutter_pwa/lib/game/astronomy_engine.dart`.
2. Integrate solar terminator mask into `_SeraphimWorldPainter._paintEarthGlobeWithOceans`.
3. Add `_paintNightCityLights(canvas, center, R, sunVector)`.
4. Verify dynamic shadows match actual worldwide day/night distribution for the current time.
