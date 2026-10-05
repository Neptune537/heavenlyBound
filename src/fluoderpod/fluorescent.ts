// Fluoderpod - Fluorescent Phosphor & Optics Display Subsystem
// Direct TypeScript port of https://github.com/tritonSama/fluoderpod/blob/main/fluoderpod/lib/fluorescent.dart

export enum PhosphorPalette {
  cyanP43 = 'cyanP43',
  greenP31 = 'greenP31',
  amberP20 = 'amberP20',
  dualP7 = 'dualP7',
  whiteP4 = 'whiteP4',
}

export enum DecayCurve {
  exponential = 'exponential',
  hyperbolicP7 = 'hyperbolicP7',
}

export interface PhosphorColorConfig {
  primaryHex: string;
  glowHex: string;
  bgHex: string;
  borderHex: string;
  dimHex: string;
}

export class PhosphorTheme {
  public static getColorForPalette(palette: PhosphorPalette): PhosphorColorConfig {
    switch (palette) {
      case PhosphorPalette.cyanP43:
        return {
          primaryHex: '#00E5FF',
          glowHex: 'rgba(0, 229, 255, 0.45)',
          bgHex: '#050D18',
          borderHex: '#00E5FF',
          dimHex: '#0284C7',
        };
      case PhosphorPalette.greenP31:
        return {
          primaryHex: '#00FF9D',
          glowHex: 'rgba(0, 255, 157, 0.45)',
          bgHex: '#05140C',
          borderHex: '#00FF9D',
          dimHex: '#059669',
        };
      case PhosphorPalette.amberP20:
        return {
          primaryHex: '#F59E0B',
          glowHex: 'rgba(245, 158, 11, 0.45)',
          bgHex: '#180E04',
          borderHex: '#F59E0B',
          dimHex: '#D97706',
        };
      case PhosphorPalette.dualP7:
        return {
          primaryHex: '#64748B',
          glowHex: 'rgba(100, 116, 139, 0.45)',
          bgHex: '#0F172A',
          borderHex: '#94A3B8',
          dimHex: '#475569',
        };
      case PhosphorPalette.whiteP4:
        return {
          primaryHex: '#F8FAFC',
          glowHex: 'rgba(248, 250, 252, 0.45)',
          bgHex: '#0B0F17',
          borderHex: '#E2E8F0',
          dimHex: '#94A3B8',
        };
    }
  }
}

export class FluorescentScopePainter {
  public decayDurationMs: number;
  public decayCurve: DecayCurve;
  public scopeRatio: string;
  public crtScanlines: boolean;

  constructor(options: {
    decayDurationMs: number;
    decayCurve: DecayCurve;
    scopeRatio: string;
    crtScanlines: boolean;
  }) {
    this.decayDurationMs = options.decayDurationMs;
    this.decayCurve = options.decayCurve;
    this.scopeRatio = options.scopeRatio;
    this.crtScanlines = options.crtScanlines;
  }

  public paint(ctx: CanvasRenderingContext2D, width: number, height: number, sweepAngle: number, palette: PhosphorPalette) {
    const colors = PhosphorTheme.getColorForPalette(palette);
    const centerX = width / 2;
    const centerY = height / 2;
    const radius = Math.min(centerX, centerY) - 4;

    // Outer Reticle Ring
    ctx.strokeStyle = colors.primaryHex;
    ctx.lineWidth = 1.5;
    ctx.beginPath();
    ctx.arc(centerX, centerY, radius, 0, Math.PI * 2);
    ctx.stroke();

    // Crosshairs
    ctx.strokeStyle = colors.dimHex;
    ctx.lineWidth = 0.8;
    ctx.beginPath();
    ctx.moveTo(centerX - radius, centerY);
    ctx.lineTo(centerX + radius, centerY);
    ctx.moveTo(centerX, centerY - radius);
    ctx.lineTo(centerX, centerY + radius);
    ctx.stroke();

    // Phosphor Decay Sweep Beam
    const sweepGradient = ctx.createConicGradient(sweepAngle, centerX, centerY);
    sweepGradient.addColorStop(0, colors.primaryHex);
    sweepGradient.addColorStop(this.decayCurve === DecayCurve.exponential ? 0.08 : 0.15, colors.dimHex);
    sweepGradient.addColorStop(0.3, 'transparent');
    sweepGradient.addColorStop(1, 'transparent');

    ctx.fillStyle = sweepGradient;
    ctx.beginPath();
    ctx.arc(centerX, centerY, radius, 0, Math.PI * 2);
    ctx.fill();

    // CRT Scanlines
    if (this.crtScanlines) {
      ctx.fillStyle = 'rgba(0, 0, 0, 0.25)';
      for (let y = 0; y < height; y += 3) {
        ctx.fillRect(0, y, width, 1);
      }
    }
  }
}

export interface FluorescentState {
  palette: PhosphorPalette;
  decayCurve: DecayCurve;
  decayDurationMs: number;
  crtScanlines: boolean;
}

export class FluorescentNotifier {
  private state: FluorescentState;
  private listeners: Set<(state: FluorescentState) => void> = new Set();

  constructor(initialState?: Partial<FluorescentState>) {
    this.state = {
      palette: PhosphorPalette.cyanP43,
      decayCurve: DecayCurve.hyperbolicP7,
      decayDurationMs: 850,
      crtScanlines: true,
      ...initialState,
    };
  }

  public getState(): FluorescentState {
    return this.state;
  }

  public subscribe(listener: (state: FluorescentState) => void): () => void {
    this.listeners.add(listener);
    listener(this.state);
    return () => this.listeners.delete(listener);
  }

  public setPalette(palette: PhosphorPalette) {
    this.state = { ...this.state, palette };
    for (const l of this.listeners) l(this.state);
  }

  public toggleCrtScanlines() {
    this.state = { ...this.state, crtScanlines: !this.state.crtScanlines };
    for (const l of this.listeners) l(this.state);
  }
}
