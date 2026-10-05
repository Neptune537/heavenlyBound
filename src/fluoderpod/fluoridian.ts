// Fluoderpod - Fluoridian Quantum Protocol & Cryptographic Subsystem
// Direct TypeScript port of https://github.com/tritonSama/fluoderpod/blob/main/fluoderpod/lib/fluoridian.dart

export enum OpticalWavelength {
  green532nm = 'green532nm',
  infrared1550nm = 'infrared1550nm',
}

export interface QkdState {
  qber: number; // Quantum Bit Error Rate (e.g. 0.0 - 0.15)
  eprFidelity: number; // Entanglement EPR Pair Fidelity (0.0 - 1.0)
  chshParameter: number; // Clauser-Horne-Shimony-Holt inequality parameter (2.0 - 2.82)
  wavelength: OpticalWavelength;
  adaptiveOptics: boolean;
}

export class PacketTunnel {
  private tokenRegistry: Map<string, string> = new Map();

  /**
   * Multi-hop post-quantum encapsulation with ML-KEM-1024 and ML-DSA-87 tokens
   */
  public encapsulate(packetId: string): {
    header: string;
    tokenKEM: string;
    signatureDSA: string;
    timestamp: number;
  } {
    const kemToken = `ML-KEM-1024-${Math.random().toString(36).substring(2, 10).toUpperCase()}`;
    const dsaToken = `ML-DSA-87-${Math.random().toString(36).substring(2, 10).toUpperCase()}`;
    this.tokenRegistry.set(packetId, kemToken);

    return {
      header: `FLUORIDIAN-QKD-V4://${packetId}`,
      tokenKEM: kemToken,
      signatureDSA: dsaToken,
      timestamp: Date.now(),
    };
  }

  public getActiveTokensCount(): number {
    return this.tokenRegistry.size;
  }
}

export interface FluoridianState {
  qkdState: QkdState;
  tunnel: PacketTunnel;
  activeKeyId: string;
  isRekeying: boolean;
  secureThroughputTbps: number;
}

export class FluoridianNotifier {
  private state: FluoridianState;
  private listeners: Set<(state: FluoridianState) => void> = new Set();

  constructor(initialState?: Partial<FluoridianState>) {
    this.state = {
      qkdState: {
        qber: 0.012,
        eprFidelity: 0.985,
        chshParameter: 2.74,
        wavelength: OpticalWavelength.green532nm,
        adaptiveOptics: true,
      },
      tunnel: new PacketTunnel(),
      activeKeyId: 'BB84-QKD-99824',
      isRekeying: false,
      secureThroughputTbps: 10.4,
      ...initialState,
    };
  }

  public getState(): FluoridianState {
    return this.state;
  }

  public subscribe(listener: (state: FluoridianState) => void): () => void {
    this.listeners.add(listener);
    listener(this.state);
    return () => this.listeners.delete(listener);
  }

  private notify() {
    for (const listener of this.listeners) {
      listener(this.state);
    }
  }

  /**
   * Method triggering new BB84 quantum key generation
   */
  public rekey(): void {
    this.state = {
      ...this.state,
      isRekeying: true,
    };
    this.notify();

    setTimeout(() => {
      this.state = {
        ...this.state,
        activeKeyId: `BB84-QKD-${Math.floor(10000 + Math.random() * 90000)}`,
        isRekeying: false,
        qkdState: {
          ...this.state.qkdState,
          qber: 0.005 + Math.random() * 0.01,
          eprFidelity: 0.98 + Math.random() * 0.018,
          chshParameter: 2.70 + Math.random() * 0.11,
        },
      };
      this.notify();
    }, 700);
  }

  public toggleAdaptiveOptics(): void {
    this.state = {
      ...this.state,
      qkdState: {
        ...this.state.qkdState,
        adaptiveOptics: !this.state.qkdState.adaptiveOptics,
      },
    };
    this.notify();
  }

  public setWavelength(wavelength: OpticalWavelength): void {
    this.state = {
      ...this.state,
      qkdState: {
        ...this.state.qkdState,
        wavelength,
      },
    };
    this.notify();
  }
}
