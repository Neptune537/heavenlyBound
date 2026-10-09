/**
 * JASPR & FILAMENT WEB COMPONENT BRIDGE
 * Stage 2 Seraphim Unbound PWA DOM Acceleration
 */

window.JasprBridge = {
  // Registers custom HTML DOM elements when Jaspr renders web components
  registerComponents: function () {
    if (!customElements.get('fluorite-3d-canvas')) {
      customElements.define('fluorite-3d-canvas', class extends HTMLElement {
        connectedCallback() {
          this.style.display = 'block';
          this.style.width = '100%';
          this.style.height = '100%';
          this.innerHTML = `
            <canvas id="filament-webgl-surface" style="width:100%; height:100%; outline:none;"></canvas>
          `;
          console.log('[JasprBridge] Fluorite 3D Canvas element mounted.');
        }
      });
    }

    if (!customElements.get('observer-split-divider')) {
      customElements.define('observer-split-divider', class extends HTMLElement {
        connectedCallback() {
          this.style.display = 'flex';
          this.style.alignItems = 'center';
          this.style.justifyContent = 'center';
          this.style.background = 'linear-gradient(180deg, #00f0ff 0%, #ff0055 100%)';
          this.style.boxShadow = '0 0 10px rgba(0, 240, 255, 0.5)';
        }
      });
    }
  },

  // Filament WebGL Initialization Stub
  initFilamentWebGL: function (canvasId) {
    const canvas = document.getElementById(canvasId);
    if (!canvas) {
      console.warn('[JasprBridge] Target canvas not found:', canvasId);
      return false;
    }
    const gl = canvas.getContext('webgl2') || canvas.getContext('webgl');
    if (!gl) {
      console.error('[JasprBridge] WebGL not supported on this client.');
      return false;
    }
    console.log('[JasprBridge] Filament WebGL Surface initialized successfully.');
    return true;
  }
};

window.addEventListener('DOMContentLoaded', () => {
  window.JasprBridge.registerComponents();
});
