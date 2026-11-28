"use strict";

const stationForm = document.getElementById("station-radio");
const stationUrl = document.getElementById("station-url");
const stationAudio = document.getElementById("station-audio");
const stationStatus = document.getElementById("station-status");

stationAudio.loop = false;
const isLoopback = ["localhost", "127.0.0.1", "[::1]"].includes(location.hostname);
if (isLoopback) {
  stationUrl.value = `${location.origin}/api/radio/live.mp3`;
} else {
  stationUrl.value = "https://radio.tr7n7t7.com/live.mp3";
}
let userPausedStation = true;

stationForm.addEventListener("submit", (event) => {
  event.preventDefault();
  const url = new URL(stationUrl.value);
  const loopback = ["localhost", "127.0.0.1", "[::1]"].includes(url.hostname);
  if (url.username || url.password || (url.protocol !== "https:" &&
      !(url.protocol === "http:" && (loopback || location.protocol === "http:")))) {
    stationStatus.textContent = "Use an HTTPS stream or a local HTTP stream.";
    return;
  }
  userPausedStation = false;
  url.searchParams.set("t", String(Date.now()));
  stationAudio.src = url.href;
  stationStatus.textContent = "Connecting to live radio…";
  stationAudio.play().catch((error) => {
    if (error.name !== "AbortError") stationStatus.textContent = "Live stream unavailable.";
  });
});
stationAudio.addEventListener("pause", () => {
  if (!stationAudio.ended) userPausedStation = true;
});
stationAudio.addEventListener("playing", () => {
  userPausedStation = false;
  stationStatus.textContent = "Playing live radio";
});
stationAudio.addEventListener("waiting", () => {
  stationStatus.textContent = "Buffering live radio…";
});
stationAudio.addEventListener("ended", () => {
  if (userPausedStation) return;
  const base = isLoopback ? `${location.origin}/api/radio/live.mp3` : "https://radio.tr7n7t7.com/live.mp3";
  stationAudio.src = `${base}?t=${Date.now()}`;
  stationAudio.play().catch(() => {});
});
async function pollRadioStatus() {
  try {
    const statusApiUrl = isLoopback ? "/api/radio/status" : "https://radio.tr7n7t7.com/api/status";
    const res = await fetch(statusApiUrl, { cache: "no-store" });
    if (res.ok) {
      const data = await res.json();
      if (data && data.now_playing) {
        const title = data.now_playing.title || "Unknown Track";
        const host = data.now_playing.speaker || (data.active_daughter && data.active_daughter.name) || "Seven Daughters";
        const label = `📻 [${host}] ${title}`;
        const dockBtn = document.getElementById("dock-radio-toggle");
        if (dockBtn) dockBtn.title = label;
        if (!stationAudio.paused && stationAudio.currentTime > 0) {
          stationStatus.textContent = label;
        }
      }
    }
  } catch (_) {}
}

setInterval(pollRadioStatus, 10000);
pollRadioStatus();

stationAudio.addEventListener("error", () => {
  if (!stationAudio.src.includes("radio.tr7n7t7.com")) {
    stationUrl.value = "https://radio.tr7n7t7.com/live.mp3";
    stationAudio.src = `${stationUrl.value}?t=${Date.now()}`;
    stationStatus.textContent = "Switching to radio.tr7n7t7.com live edge…";
    stationAudio.play().catch(() => {
      stationStatus.textContent = "Live stream unavailable.";
    });
    return;
  }
  stationStatus.textContent = "Live stream unavailable.";
});
