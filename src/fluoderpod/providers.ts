// Fluoderpod - Reactive Providers & State Container
// Direct TypeScript port of https://github.com/tritonSama/fluoderpod/blob/main/fluoderpod/lib/providers.dart

import { FluoridianNotifier, FluoridianState, OpticalWavelength, QkdState, PacketTunnel } from './fluoridian';
import { FluorescentNotifier, FluorescentState, PhosphorPalette, DecayCurve } from './fluorescent';

export interface MeshRoutingState {
  activeNodes: number;
  quantumBandwidthTbps: number;
  meshLatencyMs: number;
  routingAlgorithm: 'Dijkstra-Quantum' | 'Floyd-Warshall-QKD';
  packetLossRate: number;
}

export class MeshRoutingNotifier {
  private state: MeshRoutingState;
  private listeners: Set<(state: MeshRoutingState) => void> = new Set();

  constructor() {
    this.state = {
      activeNodes: 48,
      quantumBandwidthTbps: 10.4,
      meshLatencyMs: 0.18,
      routingAlgorithm: 'Dijkstra-Quantum',
      packetLossRate: 0.0001,
    };
  }

  public getState(): MeshRoutingState {
    return this.state;
  }

  public subscribe(listener: (state: MeshRoutingState) => void): () => void {
    this.listeners.add(listener);
    listener(this.state);
    return () => this.listeners.delete(listener);
  }

  public overclock(): void {
    this.state = {
      ...this.state,
      quantumBandwidthTbps: 14.8,
      meshLatencyMs: 0.11,
    };
    for (const l of this.listeners) l(this.state);
  }
}

export interface GnssDeviceFix {
  latitude: number;
  longitude: number;
  altitudeMeters: number;
  satelliteCount: number;
  fixType: '3D-RTK-Quantum' | 'Differential-GNSS';
  timestamp: number;
}

export class GnssTelemetryStream {
  private listeners: Set<(fix: GnssDeviceFix) => void> = new Set();
  private intervalId: number | null = null;

  constructor() {
    this.intervalId = window.setInterval(() => {
      const now = Date.now();
      const fix: GnssDeviceFix = {
        latitude: 45.241 + Math.sin(now * 0.0002) * 0.005,
        longitude: -122.842 + Math.cos(now * 0.0002) * 0.005,
        altitudeMeters: 1420 + Math.sin(now * 0.0005) * 80,
        satelliteCount: 18,
        fixType: '3D-RTK-Quantum',
        timestamp: now,
      };
      for (const l of this.listeners) l(fix);
    }, 1000);
  }

  public subscribe(listener: (fix: GnssDeviceFix) => void): () => void {
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
  }

  public dispose() {
    if (this.intervalId) clearInterval(this.intervalId);
  }
}

// Global Singletons mimicking Riverpod providers
export const fluoridianNotifier = new FluoridianNotifier({
  qkdState: {
    qber: 0.008,
    eprFidelity: 0.992,
    chshParameter: 2.78,
    wavelength: OpticalWavelength.green532nm,
    adaptiveOptics: true,
  },
  tunnel: new PacketTunnel(),
  activeKeyId: 'BB84-QKD-99824',
  isRekeying: false,
  secureThroughputTbps: 10.4,
});

export const fluorescentNotifier = new FluorescentNotifier({
  palette: PhosphorPalette.cyanP43,
  decayCurve: DecayCurve.hyperbolicP7,
  decayDurationMs: 850,
  crtScanlines: true,
});

export const tacticalMeshNotifier = new MeshRoutingNotifier();
export const gnssTelemetryStream = new GnssTelemetryStream();
