(function (root) {
  'use strict';

  const GRIMOIRE_STORAGE_KEY = 'seraphim_saved_grimoire';
  const PRIVATE_LAN_HOST_RE = /^(localhost|127\.0\.0\.1|\[::1\]|10\.\d+\.\d+\.\d+|192\.168\.\d+\.\d+|172\.(1[6-9]|2\d|3[0-1])\.\d+\.\d+|.*\.local)$/i;

  const ORACLE_PERSONAS = Object.freeze({
    julian: {
      title: 'Julian "Jules" Vance',
      freq: 'Bandleader',
      window: 'All Hours',
      style: "Celestial-Punk VR FPS & tactical card specialist leading the navigation crew through energy glitches and political negotiations with Triton's Seven Daughters.",
      offline: "Keep your chords tuned and your d20 ready, Pilgrim. The Severed Grid bends when we sync our Aether Shards with Triton's broadcast."
    },
    maia: {
      title: 'Maia',
      freq: '432 Hz',
      window: '04:00-08:00 UTC',
      style: 'Dawn Oceanic Ambient / Horizon Seer of the Seven Daughters.',
      offline: 'At 432 Hz the morning tide reveals calm vectors across the Nautilus globe. Align your horizon anchor before launching the next breach.'
    },
    alcyone: {
      title: 'Alcyone',
      freq: '528 Hz',
      window: '08:00-12:00 UTC',
      style: 'High-Speed Cyberpunk D&B / Tactical Vanguard of the Seven Daughters.',
      offline: '528 Hz locked in! Double-time breakbeats crack the Archon ICE faster than raw force—strike on the off-beat!'
    },
    asterope: {
      title: 'Asterope',
      freq: '639 Hz',
      window: '12:00-16:00 UTC',
      style: 'Tactical Deep House & Frontline Intelligence Officer.',
      offline: '639 Hz tactical telemetry shows clear corridors across Sector Slice 01. Maintain PoH >= 0.65 before escalating.'
    },
    celaeno: {
      title: 'Celaeno',
      freq: '741 Hz',
      window: '16:00-20:00 UTC',
      style: 'Glitch / Industrial Bass Storm Chaser.',
      offline: '741 Hz storm front incoming! Let the glitch harmonics shatter stale firewalls and harvest the surplus shards.'
    },
    electra: {
      title: 'Electra',
      freq: '852 Hz',
      window: '20:00-00:00 UTC',
      style: 'Vocal Trance / Club Atlantis Envoy.',
      offline: '852 Hz radiant uplink live from Club Atlantis. Every guild bounty settled in Coral Escrow strengthens the Order.'
    },
    taygete: {
      title: 'Taygete',
      freq: '963 Hz',
      window: '00:00-02:00 UTC',
      style: 'Darkwave / Abyssal Archivist.',
      offline: '963 Hz deep-abyss archive opened. Guard your Pearl Enclave identity and verify every ChaCha20 seal.'
    },
    merope: {
      title: 'Merope',
      freq: '396 Hz',
      window: '02:00-04:00 UTC',
      style: 'Lo-Fi / Starlight Harbor Acoustic Oracle.',
      offline: '396 Hz starlight harbor watch is serene. Rest your Pilgrim severance integrity and prepare for dawn.'
    }
  });

  const ELEMENT_SPECS = Object.freeze({
    Fire: {
      tint: '#ff5500',
      impactVal: 45,
      verb: 'BURST',
      defaultName: 'Solar Flare Burst',
      defaultCost: '12s / 20 SHARDS',
      tier: 'RANK IV'
    },
    Water: {
      tint: '#00b4d8',
      impactVal: 60,
      verb: 'REGEN',
      defaultName: 'Aether Tidal Wave',
      defaultCost: '8s / 15 SHARDS',
      tier: 'RANK III'
    },
    Earth: {
      tint: '#10b981',
      impactVal: 80,
      verb: 'ARMOR',
      defaultName: 'Titan Bedrock Aegis',
      defaultCost: '18s / 30 SHARDS',
      tier: 'RANK V'
    },
    Air: {
      tint: '#a855f7',
      impactVal: 55,
      verb: 'EVASION',
      defaultName: 'Quantum Vortex Gale',
      defaultCost: '6s / 18 SHARDS',
      tier: 'RANK IV'
    },
    Aether: {
      tint: '#facc15',
      impactVal: 100,
      verb: 'TRANSCEND',
      defaultName: 'Celestial Miracle Halo',
      defaultCost: '25s / 45 SHARDS',
      tier: 'RANK VI'
    }
  });

  const DEFAULT_GRIMOIRE = [
    {
      name: 'Solar Supernova Burst',
      element: 'Fire',
      tier: 'RANK IV',
      impact: '+45 BURST',
      impactNum: 45,
      cost: '12s / 20 SHARDS',
      tint: '#ff5500',
      logic: 'Plasma shockwave disintegrating firewall ICE with thermal back-propagation.',
      prompt: 'Synthesize a searing solar flare that disintegrates barrier ICE, granting +30% critical breach penetration and converting excess thermal heat into 50 Tithe shards...'
    },
    {
      name: 'Aether Tidal Aegis',
      element: 'Water',
      tier: 'RANK III',
      impact: '+60 REGEN',
      impactNum: 60,
      cost: '8s / 15 SHARDS',
      tint: '#00b4d8',
      logic: 'Harmonic standing wave restoring pilgrim integrity and dampening kinetic shock.',
      prompt: 'Channel celestial tides of Kuroshio to form a restorative dampening sphere around the Seed Node.'
    },
    {
      name: 'Titan Megalith Anchor',
      element: 'Earth',
      tier: 'RANK V',
      impact: '+80 ARMOR',
      impactNum: 80,
      cost: '20s / 35 SHARDS',
      tint: '#10b981',
      logic: 'Solidifies planetary regolith into high-density tungsten armor plates.',
      prompt: 'Anchor the registration desk terminal to planetary bedrock to neutralize all severance decay.'
    },
    {
      name: 'Void Phase Cipher Dash',
      element: 'Air',
      tier: 'RANK IV',
      impact: '+50 EVASION',
      impactNum: 50,
      cost: '6s / 18 SHARDS',
      tint: '#a855f7',
      logic: 'Splits quantum state into superposition, bypassing hostile ICE layers.',
      prompt: 'Disperse pilgrim form into sub-atomic packets to traverse firewalls without detection.'
    },
    {
      name: 'Cosmic Miracle Harmonic',
      element: 'Aether',
      tier: 'RANK VI',
      impact: '+100 TRANSCEND',
      impactNum: 100,
      cost: '30s / 50 SHARDS',
      tint: '#facc15',
      logic: 'Rings 528 Hz Solfeggio frequency to transmute corrupted sectors into pure crystalline data.',
      prompt: 'Synthesize a celestial miracle pulse tuning Seed Node harmonics to universal order.'
    }
  ];

  function escapeHtml(value) {
    return String(value ?? '')
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;')
      .replace(/'/g, '&#39;');
  }

  function resolveAtlantisHost(loc) {
    const l = loc || (typeof window !== 'undefined' ? window.location : null);
    return (l && l.hostname && l.hostname !== '') ? l.hostname : '127.0.0.1';
  }

  function canUseLocalNodeHttp(loc, hasInjectedFetch) {
    if (hasInjectedFetch) return true;
    const l = loc || (typeof window !== 'undefined' ? window.location : null);
    if (!l || !l.protocol) return true;
    if (l.protocol === 'http:' || l.protocol === 'file:') return true;
    return PRIVATE_LAN_HOST_RE.test(l.hostname || '');
  }

  class CelestialOracleClient {
    constructor(opts = {}) {
      this._hasInjectedFetch = typeof opts.fetch === 'function';
      this._fetch = this._hasInjectedFetch
        ? opts.fetch
        : typeof root.fetch === 'function'
          ? root.fetch.bind(root)
          : null;
      this._location = opts.location || (typeof window !== 'undefined' ? window.location : null);
      this._storage = opts.storage !== undefined
        ? opts.storage
        : (() => {
            try { return root.localStorage || null; } catch (_) { return null; }
          })();
      this._AudioContext = opts.AudioContext || root.AudioContext || root.webkitAudioContext || null;
      this._audioCtx = null;
      this._ambientGain = null;
      this._ambientNodes = [];
      this._listeners = new Set();
      if (typeof opts.onUpdate === 'function') this._listeners.add(opts.onUpdate);

      this.grimoire = this._loadGrimoire();
      this.activeElement = 'Fire';
      this.currentSpell = { ...this.grimoire[0] };
      this.state = {
        activeTab: 'oracle',
        selectedPersona: 'maia',
        mode: 'npc_dialogue',
        model: 'gemini-4-hydrogen',
        prompt: '',
        output: 'Select a Seven Daughters persona or Julian Vance and invoke the Celestial Oracle.',
        vaultStatus: 'Checking Atlantis Encrypted Vault (:8081)...',
        vaultKeys: [],
        cyberChoirActive: false,
        busy: false,
        notice: ''
      };
    }

    onUpdate(fn) {
      if (typeof fn === 'function') this._listeners.add(fn);
    }

    _emit() {
      for (const fn of this._listeners) {
        try { fn(this.state); } catch (_) {}
      }
    }

    _loadGrimoire() {
      try {
        const raw = this._storage?.getItem?.(GRIMOIRE_STORAGE_KEY);
        if (raw) {
          const parsed = JSON.parse(raw);
          if (Array.isArray(parsed) && parsed.length > 0) {
            return parsed.map(item => ({
              ...item,
              impactNum: typeof item.impactNum === 'number'
                ? item.impactNum
                : (parseInt(String(item.impact || '').replace(/[^\d]/g, ''), 10) || 45)
            }));
          }
        }
      } catch (_) {}
      return DEFAULT_GRIMOIRE.map(s => ({ ...s }));
    }

    _saveGrimoire() {
      try {
        this._storage?.setItem?.(GRIMOIRE_STORAGE_KEY, JSON.stringify(this.grimoire));
      } catch (_) {}
    }

    getAtlantisHost() {
      return resolveAtlantisHost(this._location);
    }

    getActiveSpell() {
      return { ...this.currentSpell };
    }

    getActiveSpellBreachBonus() {
      const impactNum = Number(this.currentSpell?.impactNum) || 0;
      return Math.floor(impactNum / 25);
    }

    async checkVault() {
      const host = this.getAtlantisHost();
      if (!this._fetch || !canUseLocalNodeHttp(this._location, this._hasInjectedFetch)) {
        this.state.vaultStatus = `Hosted HTTPS mode · Home Node Vault (${host}:8081) available on LAN/HTTP. Offline Oracle ready.`;
        this._emit();
        return { online: false, keys: [] };
      }
      try {
        const res = await this._fetch(`http://${host}:8081/api/vault/keys`);
        if (!res.ok) throw new Error(`HTTP ${res.status}`);
        const keys = await res.json();
        this.state.vaultKeys = Array.isArray(keys) ? keys : [];
        if (this.state.vaultKeys.length > 0) {
          this.state.vaultStatus = 'Encrypted Vault Online: ' +
            this.state.vaultKeys.map(k => `${k.key_name} (${k.masked_value})`).join(' | ');
        } else {
          this.state.vaultStatus = 'Encrypted Node Vault Online (0 keys stored. Paste GEMINI_API_KEY or OPENAI_API_KEY below).';
        }
        this._emit();
        return { online: true, keys: this.state.vaultKeys };
      } catch (_) {
        this.state.vaultStatus = `Home Node (${host}:8081) offline. Canonical offline simulation enabled.`;
        this._emit();
        return { online: false, keys: [] };
      }
    }

    async saveKeyToVault(rawKey) {
      const keyVal = String(rawKey || '').trim();
      if (!keyVal) {
        return { ok: false, error: 'Please paste a non-empty API key first.' };
      }
      const host = this.getAtlantisHost();
      if (!this._fetch || !canUseLocalNodeHttp(this._location, this._hasInjectedFetch)) {
        return { ok: false, error: 'Vault writes require local HTTP or private LAN Home Node access.' };
      }
      const provider = keyVal.startsWith('AIza') ? 'gemini' : 'openai';
      const key_name = provider === 'gemini' ? 'GEMINI_API_KEY' : 'OPENAI_API_KEY';
      try {
        const res = await this._fetch(`http://${host}:8081/api/vault/keys`, {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({
            provider,
            key_name,
            api_key: keyVal,
            description: `HeavenlyBound ${provider.toUpperCase()} Key`
          })
        });
        if (!res.ok) {
          const msg = await res.text();
          return { ok: false, error: msg || `HTTP ${res.status}` };
        }
        await this.checkVault();
        return { ok: true, key_name, provider };
      } catch (err) {
        return { ok: false, error: String(err?.message || err) };
      }
    }

    buildOfflineFallback({ sisterId = 'maia', mode = 'npc_dialogue', prompt = '' }) {
      const persona = ORACLE_PERSONAS[sisterId] || ORACLE_PERSONAS.maia;
      const cleanPrompt = String(prompt || '').trim() || 'Seed Node 01 tactical vector';
      if (mode === 'episode_4act') {
        return `[OFFLINE 4-ACT EPISODE • ${persona.title} (${persona.freq})]\n` +
          `Act1Intro: ${persona.title} tunes the ${persona.freq} beacon above Seed Node 01.\n` +
          `Act2Complication: A Severed Grid surge threatens ${cleanPrompt}.\n` +
          `Act3Climax: Julian and the Order align their Elemental Houses to breach the firewall.\n` +
          `Act4Resolution: ${persona.offline}`;
      }
      if (mode === 'lore_codex') {
        return `[OFFLINE LORE CODEX • ${persona.title}]\n` +
          `• Solfeggio Channel: ${persona.freq} (${persona.window})\n` +
          `• Role: ${persona.style}\n` +
          `• Oracle Note: ${persona.offline}`;
      }
      return `[OFFLINE DIALOGUE • ${persona.title} (${persona.freq})]\n"${persona.offline}"`;
    }

    async commune({ sisterId = 'maia', mode = 'npc_dialogue', model = 'gemini-4-hydrogen', prompt = '', onChunk = null } = {}) {
      const cleanPrompt = String(prompt || '').trim();
      if (!cleanPrompt) {
        return { ok: false, text: 'Please formulate a prompt or prayer for the Oracle.', source: 'validation' };
      }
      const persona = ORACLE_PERSONAS[sisterId] || ORACLE_PERSONAS.maia;
      const modeDirective = mode === 'episode_4act'
        ? 'Format the response strictly into the 4 Canonical Acts: Act1Intro, Act2Complication, Act3Climax, Act4Resolution.'
        : mode === 'lore_codex'
          ? 'Format the response as an official HeavenlyBound Celestialpunk Lore Codex Dossier with Canon Status, Solfeggio Harmonic, and Tactical Significance.'
          : 'Respond in-character as immersive Celestialpunk RPG dialogue with tactical guidance.';
      const systemContent = `You are ${persona.title} (${persona.freq}, ${persona.window}) in HeavenlyBound: Seraphim Unbound. Persona: ${persona.style} ${modeDirective}`;

      this.state.selectedPersona = sisterId;
      this.state.mode = mode;
      this.state.model = model;
      this.state.prompt = cleanPrompt;
      this.state.busy = true;
      this.state.output = `// Communing with ${persona.title} via ${model}...\n`;
      this._emit();

      const host = this.getAtlantisHost();
      if (this._fetch && canUseLocalNodeHttp(this._location, this._hasInjectedFetch)) {
        try {
          const reqBody = {
            messages: [
              { role: 'system', content: systemContent },
              { role: 'user', content: cleanPrompt }
            ],
            stream: true
          };
          if (model !== 'revolver') reqBody.model = model;

          const revolverRes = await this._fetch(`http://${host}:8084/v1/chat/completions`, {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify(reqBody)
          });

          if (revolverRes && revolverRes.ok && revolverRes.body && typeof revolverRes.body.getReader === 'function') {
            const reader = revolverRes.body.getReader();
            const decoder = new TextDecoder();
            let buf = '';
            let manifested = '';
            let resolvedModel = model;

            while (true) {
              const { done, value } = await reader.read();
              if (done) break;
              buf += decoder.decode(value, { stream: true });
              const lines = buf.split('\n');
              buf = lines.pop() || '';
              for (const line of lines) {
                const trimmed = line.trim();
                if (!trimmed.startsWith('data:')) continue;
                const payloadStr = trimmed.slice(5).trim();
                if (!payloadStr || payloadStr === '[DONE]') continue;
                try {
                  const parsed = JSON.parse(payloadStr);
                  const delta = parsed.choices?.[0]?.delta?.content || '';
                  if (parsed.model) resolvedModel = parsed.model;
                  if (delta) {
                    manifested += delta;
                    const rendered = `[${persona.title} • ${resolvedModel}]\n${manifested}`;
                    this.state.output = rendered;
                    if (onChunk) onChunk(rendered, resolvedModel);
                    this._emit();
                  }
                } catch (_) {}
              }
            }
            if (manifested.trim().length > 0) {
              this.state.busy = false;
              this._emit();
              return { ok: true, text: this.state.output, source: 'revolver-sse', model: resolvedModel };
            }
          }
        } catch (_) {}
      }

      const offlineText = this.buildOfflineFallback({ sisterId, mode, prompt: cleanPrompt });
      this.state.busy = false;
      this.state.output = offlineText;
      if (onChunk) onChunk(offlineText, 'offline');
      this._emit();
      return { ok: true, text: offlineText, source: 'offline' };
    }

    compileSpellFromPrompt(promptText, elementOverride = null, isExplicitSave = false, overrideSpec = null) {
      const element = (overrideSpec && overrideSpec.element) || elementOverride || this.activeElement || 'Fire';
      const spec = ELEMENT_SPECS[element] || ELEMENT_SPECS.Fire;
      const cleanPrompt = String(promptText || '').trim() || this.currentSpell.prompt || DEFAULT_GRIMOIRE[0].prompt;

      const nameMatch = cleanPrompt.match(/"([^"]+)"/) || cleanPrompt.match(/'([^']+)'/);
      const spellName = (overrideSpec && overrideSpec.name)
        ? overrideSpec.name
        : (nameMatch ? nameMatch[1].toUpperCase() : spec.defaultName);

      const lowerP = cleanPrompt.toLowerCase();
      let promptBonus = 0;
      if (lowerP.includes('overclock') || lowerP.includes('supernova') || lowerP.includes('cataclysm')) promptBonus += 25;
      if (lowerP.includes('shield') || lowerP.includes('barrier') || lowerP.includes('protect')) promptBonus += 15;
      if (lowerP.includes('critical') || lowerP.includes('penetrat') || lowerP.includes('disintegrat')) promptBonus += 20;

      const finalImpactNum = Number((overrideSpec && overrideSpec.impactNum)) || (spec.impactVal + promptBonus);
      const finalImpact = (overrideSpec && overrideSpec.impact)
        ? overrideSpec.impact
        : `+${finalImpactNum} ${spec.verb}`;
      const finalTier = (overrideSpec && overrideSpec.tier)
        ? overrideSpec.tier
        : (finalImpactNum >= 90 ? 'RANK VI' : (finalImpactNum >= 70 ? 'RANK V' : spec.tier));
      const finalCost = (overrideSpec && overrideSpec.cost) ? overrideSpec.cost : spec.defaultCost;
      const finalLogic = (overrideSpec && overrideSpec.logic)
        ? overrideSpec.logic
        : `[LOGIC // RUNTIME]: Compiled from prompt -> "${cleanPrompt.substring(0, 90)}...". Provides ${finalImpact} (+${Math.floor(finalImpactNum / 25)} d20 breach bonus).`;

      this.activeElement = element;
      this.currentSpell = {
        name: spellName,
        element,
        tier: finalTier,
        impact: finalImpact,
        impactNum: finalImpactNum,
        cost: finalCost,
        tint: spec.tint,
        logic: finalLogic,
        prompt: cleanPrompt
      };

      if (isExplicitSave) {
        const idx = this.grimoire.findIndex(g => g.name === this.currentSpell.name);
        if (idx >= 0) this.grimoire[idx] = { ...this.currentSpell };
        else this.grimoire.unshift({ ...this.currentSpell });
        this._saveGrimoire();
      }
      this._emit();
      return { ...this.currentSpell, breachBonus: this.getActiveSpellBreachBonus() };
    }

    async aiDesignSpell(elementOverride = null) {
      const element = elementOverride || this.activeElement || 'Fire';
      const host = this.getAtlantisHost();

      if (this._fetch && canUseLocalNodeHttp(this._location, this._hasInjectedFetch)) {
        try {
          const res = await this._fetch(`http://${host}:8084/v1/chat/completions`, {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({
              model: 'gemini-4-hydrogen',
              messages: [
                {
                  role: 'system',
                  content: `You are the Seraphim Unbound Celestial Archmage at Seed Node 01. Create a creative RPG elemental spell for element: ${element}. Return ONLY JSON with keys: "name", "tier", "impact", "cost", "prompt", "logic".`
                },
                { role: 'user', content: `Design an epic programmable ${element} spell.` }
              ]
            })
          });
          if (res && res.ok) {
            const data = await res.json();
            const text = data.choices?.[0]?.message?.content || '';
            const jsonMatch = text.match(/\{[\s\S]*\}/);
            if (jsonMatch) {
              const parsed = JSON.parse(jsonMatch[0]);
              const compiled = this.compileSpellFromPrompt(
                `"${parsed.name}": ${parsed.prompt || ''}`,
                element,
                true,
                {
                  name: parsed.name,
                  element,
                  tier: parsed.tier,
                  impact: parsed.impact,
                  cost: parsed.cost,
                  logic: parsed.logic,
                  prompt: parsed.prompt
                }
              );
              return { ok: true, spell: compiled, source: 'revolver-ai' };
            }
          }
        } catch (_) {}
      }

      const prefixes = {
        Fire: ['Solar', 'Plasma', 'Infernal', 'Ignited', 'Radiant'],
        Water: ['Aetherial', 'Tidal', 'Abyssal', 'Harmonic', 'Glacial'],
        Earth: ['Titan', 'Tungsten', 'Bedrock', 'Tectonic', 'Granite'],
        Air: ['Quantum', 'Vortex', 'Zephyr', 'Phantom', 'Cyclone'],
        Aether: ['Celestial', 'Cosmic', 'Omniscient', 'Miracle', 'Seraphic']
      };
      const nouns = {
        Fire: ['Supernova Lance', 'Cataclysm Flare', 'Sunburst Corona', 'Plasma Cleaver'],
        Water: ['Tidal Bulwark', 'Aether Maelstrom', 'Resonance Cascade', 'Hydra Gush'],
        Earth: ['Colossus Bastion', 'Seismic Anchor', 'Citadel Wall', 'Megalith Aegis'],
        Air: ['Phase Rift', 'Slipstream Cipher', 'Gale Cyclone', 'Vacuum Dash'],
        Aether: ['Harmonic Genesis', 'Solfeggio Beam', 'Aether Singularity', 'Oracle Beacon']
      };
      const pList = prefixes[element] || prefixes.Fire;
      const nList = nouns[element] || nouns.Fire;
      const chosenName = `${pList[Math.floor(Math.random() * pList.length)]} ${nList[Math.floor(Math.random() * nList.length)]}`;
      const promptText = `Synthesize an advanced ${element} field named "${chosenName}" that channels Seed Node atmospheric conduits into an overclocked barrier breach wave.`;
      const compiled = this.compileSpellFromPrompt(promptText, element, true);
      return { ok: true, spell: compiled, source: 'procedural' };
    }

    _ensureAudioCtx() {
      if (!this._audioCtx && this._AudioContext) {
        this._audioCtx = new this._AudioContext();
      }
      if (this._audioCtx && this._audioCtx.state === 'suspended' && typeof this._audioCtx.resume === 'function') {
        this._audioCtx.resume().catch(() => {});
      }
      return this._audioCtx;
    }

    playElementalCastSynth(element = 'Fire') {
      try {
        const ctx = this._ensureAudioCtx();
        if (!ctx) return false;
        const now = ctx.currentTime;
        const osc = ctx.createOscillator();
        const gain = ctx.createGain();
        if (element === 'Fire') {
          osc.type = 'sawtooth';
          osc.frequency.setValueAtTime(440, now);
          osc.frequency.exponentialRampToValueAtTime(110, now + 0.6);
        } else if (element === 'Water') {
          osc.type = 'sine';
          osc.frequency.setValueAtTime(320, now);
          osc.frequency.linearRampToValueAtTime(640, now + 0.3);
          osc.frequency.exponentialRampToValueAtTime(160, now + 0.7);
        } else if (element === 'Earth') {
          osc.type = 'triangle';
          osc.frequency.setValueAtTime(100, now);
          osc.frequency.exponentialRampToValueAtTime(45, now + 0.8);
        } else if (element === 'Air') {
          osc.type = 'sine';
          osc.frequency.setValueAtTime(800, now);
          osc.frequency.linearRampToValueAtTime(1300, now + 0.4);
        } else {
          osc.type = 'sine';
          osc.frequency.setValueAtTime(528, now);
          osc.frequency.exponentialRampToValueAtTime(1056, now + 0.9);
        }
        gain.gain.setValueAtTime(0.2, now);
        gain.gain.exponentialRampToValueAtTime(0.001, now + 0.75);
        osc.connect(gain);
        gain.connect(ctx.destination);
        osc.start(now);
        osc.stop(now + 0.75);
        return true;
      } catch (_) {
        return false;
      }
    }

    startCyberChoirFallback() {
      if (this.state.cyberChoirActive) return true;
      const ctx = this._ensureAudioCtx();
      if (!ctx) return false;
      try {
        const now = ctx.currentTime;
        const gain = ctx.createGain();
        gain.gain.setValueAtTime(0.001, now);
        gain.gain.linearRampToValueAtTime(0.14, now + 2.0);
        const filter = ctx.createBiquadFilter();
        filter.type = 'lowpass';
        filter.frequency.setValueAtTime(420, now);
        filter.Q.setValueAtTime(3.2, now);

        const nodes = [];
        [73.42, 110.0, 174.61, 261.63].forEach((freq, idx) => {
          const osc = ctx.createOscillator();
          osc.type = idx % 2 === 0 ? 'sine' : 'triangle';
          osc.frequency.setValueAtTime(freq, now);
          const lfo = ctx.createOscillator();
          const lfoGain = ctx.createGain();
          lfo.frequency.setValueAtTime(0.12 + idx * 0.05, now);
          lfoGain.gain.setValueAtTime(4.0, now);
          lfo.connect(lfoGain);
          lfoGain.connect(osc.detune);
          osc.connect(filter);
          lfo.start(now);
          osc.start(now);
          nodes.push(osc, lfo);
        });
        filter.connect(gain);
        gain.connect(ctx.destination);
        this._ambientGain = gain;
        this._ambientNodes = nodes;
        this.state.cyberChoirActive = true;
        this._emit();
        return true;
      } catch (_) {
        return false;
      }
    }

    stopCyberChoirFallback() {
      if (this._ambientGain && this._audioCtx) {
        try {
          const now = this._audioCtx.currentTime;
          this._ambientGain.gain.linearRampToValueAtTime(0.001, now + 0.4);
          const oldNodes = this._ambientNodes;
          setTimeout(() => {
            oldNodes.forEach(n => { try { n.stop(); } catch (_) {} });
          }, 450);
        } catch (_) {}
      }
      this._ambientNodes = [];
      this.state.cyberChoirActive = false;
      this._emit();
    }

    toggleCyberChoirFallback() {
      if (this.state.cyberChoirActive) {
        this.stopCyberChoirFallback();
        return false;
      }
      return this.startCyberChoirFallback();
    }

    onConsoleOpen() {
      this.checkVault().catch(() => {});
      this._emit();
    }
  }

  function installDomController(client) {
    function renderConsole() {
      const rootEl = document.getElementById('celestial-oracle-root');
      if (!rootEl) return;

      // Focus preservation: avoid replacing active prompt inputs mid-typing unless explicitly requested
      const activeId = document.activeElement?.id || '';
      if (['oracle-prompt-input', 'oracle-vault-key-input', 'spell-prompt-input'].includes(activeId)) {
        const outEl = document.getElementById('oracle-output-pre');
        if (outEl) outEl.textContent = client.state.output;
        return;
      }

      const tab = client.state.activeTab;
      const personaOpts = Object.entries(ORACLE_PERSONAS).map(([id, p]) =>
        `<option value="${escapeHtml(id)}"${client.state.selectedPersona === id ? ' selected' : ''}>${escapeHtml(p.title)} (${escapeHtml(p.freq)} · ${escapeHtml(p.window)})</option>`
      ).join('');

      const elementButtons = Object.entries(ELEMENT_SPECS).map(([el, sp]) =>
        `<button type="button" data-oracle-element="${escapeHtml(el)}" style="padding:5px 10px;border-radius:6px;cursor:pointer;font-weight:700;border:1px solid ${sp.tint};background:${client.activeElement === el ? sp.tint : 'rgba(15,23,42,0.8)'};color:${client.activeElement === el ? '#040812' : sp.tint}">${escapeHtml(el)}</button>`
      ).join('');

      const spell = client.currentSpell;
      const breachBonus = client.getActiveSpellBreachBonus();
      const grimoireCards = client.grimoire.map((sp, idx) =>
        `<button type="button" data-grimoire-idx="${idx}" style="text-align:left;padding:8px 10px;border-radius:8px;border:1px solid rgba(148,163,184,0.28);background:#0c172a;color:#e2e8f0;cursor:pointer">` +
        `<div style="font-weight:800;font-size:12px;color:${escapeHtml(sp.tint)}">${escapeHtml(sp.name)}</div>` +
        `<div style="font-size:10px;color:#94a3b8">${escapeHtml(sp.element.toUpperCase())} · ${escapeHtml(sp.tier)} · ${escapeHtml(sp.impact)}</div>` +
        `</button>`
      ).join('');

      rootEl.innerHTML =
        `<div style="display:flex;gap:8px;margin-bottom:12px;flex-wrap:wrap">` +
          `<button type="button" data-oracle-tab="oracle" style="padding:6px 12px;border-radius:8px;cursor:pointer;font-weight:800;border:1px solid #facc15;background:${tab === 'oracle' ? '#facc15' : '#0f1c30'};color:${tab === 'oracle' ? '#07101d' : '#fde047'}">✨ Celestial Oracle &amp; Vault</button>` +
          `<button type="button" data-oracle-tab="spells" style="padding:6px 12px;border-radius:8px;cursor:pointer;font-weight:800;border:1px solid #38bdf8;background:${tab === 'spells' ? '#38bdf8' : '#0f1c30'};color:${tab === 'spells' ? '#07101d' : '#7dd3fc'}">🔮 Elemental Spell Matrix (+${breachBonus} d20)</button>` +
          `<button type="button" id="oracle-choir-toggle" style="margin-left:auto;padding:6px 12px;border-radius:8px;cursor:pointer;font-weight:700;border:1px solid #00ff9d;background:${client.state.cyberChoirActive ? '#064e3b' : '#0f1c30'};color:#6ee7b7">${client.state.cyberChoirActive ? '🔊 Stop Cyber-Choir OST' : '🎵 Play Cyber-Choir OST'}</button>` +
        `</div>` +
        (tab === 'oracle'
          ? `<div style="display:grid;gap:10px">` +
              `<div style="padding:8px 12px;border-radius:8px;background:#0b172a;border:1px solid #1e3a5f;font-size:12px;color:#93c5fd">${escapeHtml(client.state.vaultStatus)}</div>` +
              `<div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(200px,1fr));gap:8px">` +
                `<label style="font-size:11px;color:#94a3b8">Persona<select id="oracle-persona-select" style="width:100%;margin-top:4px;padding:6px;background:#0f172a;color:#e2e8f0;border:1px solid #334155;border-radius:6px">${personaOpts}</select></label>` +
                `<label style="font-size:11px;color:#94a3b8">Mode<select id="oracle-mode-select" style="width:100%;margin-top:4px;padding:6px;background:#0f172a;color:#e2e8f0;border:1px solid #334155;border-radius:6px">` +
                  `<option value="npc_dialogue"${client.state.mode === 'npc_dialogue' ? ' selected' : ''}>NPC Dialogue</option>` +
                  `<option value="lore_codex"${client.state.mode === 'lore_codex' ? ' selected' : ''}>Angelic Lore Codex</option>` +
                  `<option value="episode_4act"${client.state.mode === 'episode_4act' ? ' selected' : ''}>4-Act Daily Episode</option>` +
                `</select></label>` +
                `<label style="font-size:11px;color:#94a3b8">Revolver Model<select id="oracle-model-select" style="width:100%;margin-top:4px;padding:6px;background:#0f172a;color:#e2e8f0;border:1px solid #334155;border-radius:6px">` +
                  `<option value="gemini-4-hydrogen"${client.state.model === 'gemini-4-hydrogen' ? ' selected' : ''}>gemini-4-hydrogen</option>` +
                  `<option value="gemini-4-argon"${client.state.model === 'gemini-4-argon' ? ' selected' : ''}>gemini-4-argon</option>` +
                  `<option value="gemini-4-carbon"${client.state.model === 'gemini-4-carbon' ? ' selected' : ''}>gemini-4-carbon</option>` +
                  `<option value="gpt-4o"${client.state.model === 'gpt-4o' ? ' selected' : ''}>gpt-4o</option>` +
                  `<option value="revolver"${client.state.model === 'revolver' ? ' selected' : ''}>Auto Revolver</option>` +
                `</select></label>` +
              `</div>` +
              `<textarea id="oracle-prompt-input" rows="2" placeholder="Ask Maia, Alcyone, Julian, or any Daughter about Seed Node 01 or your next mission..." style="width:100%;padding:8px;background:#0f172a;color:#f8fafc;border:1px solid #334155;border-radius:8px;font-family:inherit">${escapeHtml(client.state.prompt)}</textarea>` +
              `<div style="display:flex;gap:8px;align-items:center;flex-wrap:wrap">` +
                `<button type="button" id="oracle-commune-btn" style="padding:7px 16px;border-radius:8px;border:1px solid #facc15;background:#ca8a04;color:#050b16;font-weight:800;cursor:pointer">Invoke Oracle</button>` +
                `<input id="oracle-vault-key-input" type="password" placeholder="Optional AIza... / sk-... API key for Node Vault" style="flex:1;min-width:200px;padding:7px;background:#0f172a;color:#e2e8f0;border:1px solid #334155;border-radius:6px">` +
                `<button type="button" id="oracle-save-key-btn" style="padding:7px 12px;border-radius:8px;border:1px solid #38bdf8;background:#0d2238;color:#7dd3fc;cursor:pointer">Save to Vault</button>` +
              `</div>` +
              `<pre id="oracle-output-pre" style="white-space:pre-wrap;margin:0;padding:12px;border-radius:8px;background:#040812;border:1px solid #1e293b;color:#e2e8f0;font-size:12px;line-height:1.5;max-height:240px;overflow:auto">${escapeHtml(client.state.output)}</pre>` +
            `</div>`
          : `<div style="display:grid;gap:10px">` +
              `<div style="display:flex;gap:6px;flex-wrap:wrap">${elementButtons}</div>` +
              `<textarea id="spell-prompt-input" rows="2" placeholder="Describe your programmable elemental skill (use quotes for a custom name)..." style="width:100%;padding:8px;background:#0f172a;color:#f8fafc;border:1px solid #334155;border-radius:8px;font-family:inherit">${escapeHtml(spell.prompt || '')}</textarea>` +
              `<div style="display:flex;gap:8px;flex-wrap:wrap">` +
                `<button type="button" id="spell-compile-btn" style="padding:7px 14px;border-radius:8px;border:1px solid #38bdf8;background:#0284c7;color:#fff;font-weight:800;cursor:pointer">Compile &amp; Save</button>` +
                `<button type="button" id="spell-ai-design-btn" style="padding:7px 14px;border-radius:8px;border:1px solid #c084fc;background:#581c87;color:#f3e8ff;font-weight:800;cursor:pointer">Gemini AI Design</button>` +
                `<button type="button" id="spell-cast-world-btn" style="padding:7px 14px;border-radius:8px;border:1px solid #22c55e;background:#15803d;color:#fff;font-weight:800;cursor:pointer">Cast in 3D World</button>` +
              `</div>` +
              `<div style="padding:10px 12px;border-radius:8px;background:#040812;border:1px solid ${escapeHtml(spell.tint)}">` +
                `<div style="display:flex;justify-content:space-between;align-items:center;gap:8px;flex-wrap:wrap">` +
                  `<strong style="color:${escapeHtml(spell.tint)}">${escapeHtml(spell.name)}</strong>` +
                  `<span style="font-size:11px;color:#fde047">${escapeHtml(spell.tier)} · ${escapeHtml(spell.impact)} · +${breachBonus} d20 Bonus</span>` +
                `</div>` +
                `<div style="font-size:11.5px;color:#cbd5e1;margin-top:6px">${escapeHtml(spell.logic)}</div>` +
              `</div>` +
              `<div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(190px,1fr));gap:8px">${grimoireCards}</div>` +
            `</div>`
        ) +
        (client.state.notice ? `<div style="margin-top:8px;font-size:11px;color:#fde047">${escapeHtml(client.state.notice)}</div>` : '');
    }

    function wireEvents() {
      const rootEl = document.getElementById('celestial-oracle-root');
      if (!rootEl || rootEl.dataset.oracleWired === '1') return;
      rootEl.dataset.oracleWired = '1';

      rootEl.addEventListener('change', (e) => {
        if (e.target.id === 'oracle-persona-select') client.state.selectedPersona = e.target.value;
        if (e.target.id === 'oracle-mode-select') client.state.mode = e.target.value;
        if (e.target.id === 'oracle-model-select') client.state.model = e.target.value;
      });

      rootEl.addEventListener('click', async (e) => {
        const btn = e.target.closest('button');
        if (!btn) return;
        if (btn.dataset.oracleTab) {
          client.state.activeTab = btn.dataset.oracleTab;
          client.state.notice = '';
          renderConsole();
          return;
        }
        if (btn.id === 'oracle-choir-toggle') {
          client.toggleCyberChoirFallback();
          return;
        }
        if (btn.id === 'oracle-commune-btn') {
          const prompt = document.getElementById('oracle-prompt-input')?.value || '';
          const sisterId = document.getElementById('oracle-persona-select')?.value || client.state.selectedPersona;
          const mode = document.getElementById('oracle-mode-select')?.value || client.state.mode;
          const model = document.getElementById('oracle-model-select')?.value || client.state.model;
          await client.commune({ sisterId, mode, model, prompt });
          return;
        }
        if (btn.id === 'oracle-save-key-btn') {
          const keyInput = document.getElementById('oracle-vault-key-input');
          const res = await client.saveKeyToVault(keyInput?.value || '');
          client.state.notice = res.ok ? `Stored ${res.key_name} in Atlantis Vault.` : (res.error || 'Vault write failed');
          if (res.ok && keyInput) keyInput.value = '';
          renderConsole();
          return;
        }
        if (btn.dataset.oracleElement) {
          const promptText = document.getElementById('spell-prompt-input')?.value || client.currentSpell.prompt;
          client.compileSpellFromPrompt(promptText, btn.dataset.oracleElement, false);
          return;
        }
        if (btn.id === 'spell-compile-btn') {
          const promptText = document.getElementById('spell-prompt-input')?.value || '';
          const compiled = client.compileSpellFromPrompt(promptText, client.activeElement, true);
          client.state.notice = `Compiled & bound "${compiled.name}" (+${compiled.breachBonus} d20 bonus).`;
          renderConsole();
          return;
        }
        if (btn.id === 'spell-ai-design-btn') {
          btn.disabled = true;
          const res = await client.aiDesignSpell(client.activeElement);
          client.state.notice = `Manifested "${res.spell.name}" (${res.source}).`;
          renderConsole();
          return;
        }
        if (btn.id === 'spell-cast-world-btn') {
          if (typeof root.castCompiledOracleSpell === 'function') {
            root.castCompiledOracleSpell(client.currentSpell);
          } else {
            client.playElementalCastSynth(client.currentSpell.element);
          }
          client.state.notice = `Channeled "${client.currentSpell.name}" (${client.currentSpell.element}) in 3D world.`;
          renderConsole();
          return;
        }
        if (btn.dataset.grimoireIdx !== undefined) {
          const sp = client.grimoire[Number(btn.dataset.grimoireIdx)];
          if (sp) {
            client.activeElement = sp.element;
            client.currentSpell = { ...sp };
            client.state.notice = `Loaded "${sp.name}" from Grimoire.`;
            renderConsole();
          }
        }
      });
    }

    client.onUpdate(() => renderConsole());
    const boot = () => {
      wireEvents();
      renderConsole();
    };
    if (document.readyState === 'loading') {
      document.addEventListener('DOMContentLoaded', boot, { once: true });
    } else {
      boot();
    }
    return { renderConsole };
  }

  let defaultClient = null;
  if (typeof window !== 'undefined' && typeof document !== 'undefined') {
    defaultClient = new CelestialOracleClient();
    installDomController(defaultClient);
  }

  const exported = {
    CelestialOracleClient,
    ORACLE_PERSONAS,
    ELEMENT_SPECS,
    DEFAULT_GRIMOIRE,
    resolveAtlantisHost,
    open() {
      if (!defaultClient) return;
      const dialog = document.getElementById('celestial-oracle-console');
      if (dialog && !dialog.open && typeof dialog.showModal === 'function') {
        dialog.showModal();
      }
      defaultClient.onConsoleOpen();
    },
    onConsoleOpen() {
      if (defaultClient) defaultClient.onConsoleOpen();
    },
    getActiveSpell() {
      return defaultClient ? defaultClient.getActiveSpell() : { ...DEFAULT_GRIMOIRE[0] };
    },
    getActiveSpellBreachBonus() {
      return defaultClient ? defaultClient.getActiveSpellBreachBonus() : 1;
    },
    startCyberChoirFallback() {
      return defaultClient ? defaultClient.startCyberChoirFallback() : false;
    },
    stopCyberChoirFallback() {
      if (defaultClient) defaultClient.stopCyberChoirFallback();
    },
    playElementalCastSynth(element) {
      return defaultClient ? defaultClient.playElementalCastSynth(element) : false;
    },
    getClient() {
      return defaultClient;
    }
  };

  root.CelestialOracle = exported;
  if (typeof module !== 'undefined') {
    module.exports = exported;
  }
})(globalThis);
