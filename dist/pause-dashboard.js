(() => {
  let paused = false, openedAt = 0, loaded = false;
  // Prefer local relative dashboard bundle if present to avoid 403 on Cloudflare Pages
  const dashboardURL = window.location.origin.includes('localhost') || window.location.origin.includes('127.0.0.1') || window.location.origin.includes('web.app') || window.location.origin.includes('firebaseapp.com')
    ? (window.location.origin + '/lite/?embed=heavenlybound')
    : 'https://heavenlybound-lite.pages.dev/?embed=heavenlybound';
  const origin = new URL(dashboardURL).origin;
  let dialog, frame, trigger;
  async function open() {
    if (paused) return;
    if (window.GameDashboard.beforeOpen) await window.GameDashboard.beforeOpen();
    paused = true; openedAt = performance.now();
    document.exitPointerLock?.();
    window.dispatchEvent(new CustomEvent('game-pause-change',{detail:{paused:true}}));
    if (!loaded) { frame.src = dashboardURL; loaded = true; }
    dialog.showModal();
    trigger.setAttribute('aria-expanded','true');
  }
  function resume() {
    if (!paused) return;
    paused = false; dialog.close(); trigger.setAttribute('aria-expanded','false');
    window.dispatchEvent(new CustomEvent('game-pause-change',{detail:{paused:false,duration:performance.now()-openedAt}}));
    document.getElementById('nautilus-viewport').focus();
  }
  window.GameDashboard = {get paused(){return paused;},open,resume,beforeOpen:null};
  document.addEventListener('DOMContentLoaded',()=>{
    dialog = document.getElementById('dashboard-pause');
    frame = document.getElementById('pause-dashboard-frame');
    trigger = document.getElementById('pause-dashboard-open');
    trigger.addEventListener('click',open);
    document.getElementById('pause-dashboard-resume').addEventListener('click',resume);
    dialog.addEventListener('cancel',event=>{event.preventDefault();resume();});
    frame.addEventListener('load',()=>window.PlatformAuth?.shareSession(frame.contentWindow,origin));
  });
  window.addEventListener('keydown',event=>{
    if(event.key==='Escape'){
      if (!paused && typeof tacticalMapOpen!=='undefined' && tacticalMapOpen) return;
      event.preventDefault();event.stopImmediatePropagation();
      if(!event.repeat) paused ? resume() : open();
    } else if(paused) event.stopImmediatePropagation();
  },true);
  window.addEventListener('message',event=>{
    if(event.origin!==origin || event.source!==frame?.contentWindow) return;
    if(event.data?.type==='kuroshio-dashboard-resume') resume();
    if(event.data?.type==='kuroshio-auth-ready') window.PlatformAuth?.shareSession(frame.contentWindow,origin);
  });
  window.addEventListener('platform-auth-change',()=>{
    if(loaded) window.PlatformAuth?.shareSession(frame.contentWindow,origin);
  });
})();
