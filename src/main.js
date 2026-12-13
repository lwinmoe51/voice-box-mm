const root = document.documentElement;
const scriptInput = document.querySelector("#script-text");
const folderInput = document.querySelector("#folder-path");
const filenameInput = document.querySelector("#filename-input");
const formatSelect = document.querySelector("#format-select");
const generateButton = document.querySelector("#generate-button");
const generateHint = document.querySelector("#generate-hint");
const filenameHint = document.querySelector("#filename-hint");
const outputPreview = document.querySelector("#output-preview");
const toast = document.querySelector("#toast");
const progressPanel = document.querySelector("#progress-panel");
const completionCard = document.querySelector("#completion-card");
let isGenerating = false;
let previewPaths = [];
let previewIndex = 0;
let toastTimer;

function showToast(message) {
  toast.textContent = message;
  toast.dataset.visible = "true";
  window.clearTimeout(toastTimer);
  toastTimer = window.setTimeout(() => { toast.dataset.visible = "false"; }, 3200);
}

function setTheme(theme) {
  const next = theme === "light" ? "light" : "dark";
  root.dataset.theme = next;
  document.querySelector('meta[name="theme-color"]').content = next === "dark" ? "#0A0B0D" : "#F5F2EB";
  const toggle = document.querySelector("#theme-toggle");
  toggle.setAttribute("aria-label", `Switch to ${next === "dark" ? "light" : "dark"} theme`);
  try { localStorage.setItem("voice-box-mm-theme", next); } catch { /* Storage can be unavailable in preview contexts. */ }
}

try { setTheme(localStorage.getItem("voice-box-mm-theme") || "dark"); } catch { setTheme("dark"); }
document.querySelector("#theme-toggle").addEventListener("click", () => {
  setTheme(root.dataset.theme === "dark" ? "light" : "dark");
});

function countWords(text) {
  let count = 0;
  let insideWord = false;
  for (const character of text) {
    if (/\s/u.test(character)) {
      insideWord = false;
    } else if (!insideWord) {
      count += 1;
      insideWord = true;
    }
  }
  return count;
}

function isValidFilename(name) {
  if (!name || name !== name.trim() || name === "." || name === "..") return false;
  if (/\.(wav|mp3)$/iu.test(name)) return false;
  if (/[<>:"/\\|?*\u0000-\u001f]/u.test(name) || /[. ]$/u.test(name)) return false;
  if (/^(CON|PRN|AUX|NUL|COM[1-9]|LPT[1-9])(?:\..*)?$/iu.test(name)) return false;
  return true;
}

function previewName(name, format) {
  const base = name.trim() || "narration";
  return `${base}.${format}`;
}

function updateControls() {
  const text = scriptInput.value;
  const chars = text.length;
  const words = countWords(text);
  const hasText = Boolean(text.trim());
  const hasFolder = Boolean(folderInput.value.trim());
  const validName = isValidFilename(filenameInput.value);

  document.querySelector("#char-count").textContent = chars.toLocaleString();
  document.querySelector("#word-count").textContent = words.toLocaleString();
  document.querySelector("#clear-text").disabled = !text.length || isGenerating;
  document.querySelector("#extension-preview").textContent = `.${formatSelect.value}`;
  outputPreview.innerHTML = `Output preview <strong>${escapeHtml(previewName(filenameInput.value, formatSelect.value))}</strong>`;

  filenameHint.dataset.invalid = filenameInput.value.length > 0 && !validName ? "true" : "false";
  filenameHint.textContent = filenameInput.value.length > 0 && !validName
    ? "Use a valid Windows file name without path characters or a file extension."
    : "Use a name without the file extension.";

  const ready = hasText && hasFolder && validName;
  generateButton.disabled = !ready || isGenerating;
  if (!hasText) generateHint.textContent = "Add narration text to get started.";
  else if (!hasFolder) generateHint.textContent = "Choose a save folder for your audio.";
  else if (!validName) generateHint.textContent = "Enter a valid file name to continue.";
  else generateHint.textContent = isGenerating ? "Your audio is being generated…" : "Ready to generate your narration.";
}

function escapeHtml(value) {
  return value.replace(/[&<>"']/gu, (character) => ({
    "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;",
  })[character]);
}

scriptInput.addEventListener("input", updateControls);
filenameInput.addEventListener("input", updateControls);
formatSelect.addEventListener("change", updateControls);
document.querySelector("#clear-text").addEventListener("click", () => {
  scriptInput.value = "";
  scriptInput.focus();
  updateControls();
});

const speedSlider = document.querySelector("#speed-slider");
function updateSpeed() {
  const value = Number(speedSlider.value);
  const min = Number(speedSlider.min);
  const max = Number(speedSlider.max);
  const progress = ((value - min) / (max - min)) * 100;
  speedSlider.style.setProperty("--range-progress", `${progress}%`);
  document.querySelector("#speed-value").textContent = `${value.toFixed(2)}×`;
}
speedSlider.addEventListener("input", updateSpeed);
updateSpeed();

document.querySelector("#choose-folder").addEventListener("click", async (event) => {
  const button = event.currentTarget;
  const invoke = window.__TAURI__?.core?.invoke;
  if (!invoke) {
    showToast("The folder picker is available in Voice Box MM.");
    return;
  }
  button.disabled = true;
  try {
    const folder = await invoke("pick_folder");
    if (folder) {
      folderInput.value = folder;
      document.querySelector("#folder-hint").textContent = "Audio files will be saved here.";
    }
  } catch (error) {
    showToast(`Could not open folder picker: ${String(error)}`);
  } finally {
    button.disabled = false;
    updateControls();
  }
});

const generationInputs = [
  scriptInput,
  document.querySelector("#voice-select"),
  speedSlider,
  formatSelect,
  document.querySelector("#choose-folder"),
  filenameInput,
];

function setGenerationBusy(busy) {
  isGenerating = busy;
  generationInputs.forEach((input) => { input.disabled = busy; });
  document.querySelector("#clear-text").disabled = busy || !scriptInput.value.length;
  updateControls();
}

function setProgress(percent, status, filename = "") {
  const safePercent = Math.min(100, Math.max(0, Math.round(Number(percent) || 0)));
  document.querySelector("#progress-fill").style.width = `${safePercent}%`;
  const track = document.querySelector("#progress-track");
  track.setAttribute("aria-valuenow", String(safePercent));
  document.querySelector("#progress-percent").textContent = `${safePercent}%`;
  document.querySelector("#progress-status").textContent = status;
  document.querySelector("#progress-file").textContent = filename ? `Current file: ${filename}` : "";
}

function basename(path) {
  return String(path).split(/[\\/]/u).pop() || String(path);
}

function renderCompletion(result) {
  const paths = result.generated_files || [];
  const fileList = document.querySelector("#generated-files");
  fileList.replaceChildren();
  for (const path of paths) {
    const item = document.createElement("li");
    item.title = path;
    const name = document.createElement("strong");
    name.textContent = basename(path);
    const location = document.createElement("small");
    location.textContent = path;
    item.append(name, location);
    fileList.append(item);
  }
  const seconds = (Number(result.total_elapsed_ms || 0) / 1000).toFixed(1);
  document.querySelector("#completion-time").textContent = `${paths.length} ${paths.length === 1 ? "file" : "files"} saved · ${seconds}s`;

  const player = document.querySelector("#audio-preview-player");
  const convertFileSrc = window.__TAURI__?.core?.convertFileSrc;
  if (paths.length && convertFileSrc) {
    previewPaths = paths;
    previewIndex = 0;
    player.src = convertFileSrc(previewPaths[previewIndex]);
    player.load();
    player.hidden = false;
    document.querySelector("#audio-preview-name").textContent = `${previewIndex + 1}/${paths.length} · ${basename(previewPaths[previewIndex])}`;
  } else {
    previewPaths = [];
    player.removeAttribute("src");
    player.hidden = true;
    if (paths.length) showToast("Files were saved, but the audio preview URL is unavailable.");
  }
  completionCard.hidden = false;
  document.querySelector("#progress-title").textContent = "Audio generation complete";
}

document.querySelector("#audio-preview-player").addEventListener("ended", (event) => {
  const convertFileSrc = window.__TAURI__?.core?.convertFileSrc;
  if (!convertFileSrc || previewIndex + 1 >= previewPaths.length) return;
  previewIndex += 1;
  event.currentTarget.src = convertFileSrc(previewPaths[previewIndex]);
  event.currentTarget.load();
  document.querySelector("#audio-preview-name").textContent = `${previewIndex + 1}/${previewPaths.length} · ${basename(previewPaths[previewIndex])}`;
  event.currentTarget.play().catch(() => {});
});

function showProgressEvent(payload) {
  const file = basename(payload.current_file || "");
  const statusText = String(payload.status_message || "");
  setProgress(payload.percent, statusText || "Generating audio…", file);
}

generateButton.addEventListener("click", async () => {
  if (generateButton.disabled || isGenerating) return;
  const invoke = window.__TAURI__?.core?.invoke;
  const listen = window.__TAURI__?.event?.listen;
  if (!invoke || !listen) {
    showToast("Audio generation is available in Voice Box MM.");
    return;
  }

  setGenerationBusy(true);
  progressPanel.hidden = false;
  completionCard.hidden = true;
  document.querySelector("#progress-title").textContent = "Preparing your audio";
  const player = document.querySelector("#audio-preview-player");
  player.pause();
  player.removeAttribute("src");
  previewPaths = [];
  previewIndex = 0;
  setProgress(0, "Starting synthesis…");

  let unlisten;
  try {
    unlisten = await listen("synthesis-progress", ({ payload }) => showProgressEvent(payload));
    const result = await invoke("generate_batch_audio", {
      text: scriptInput.value,
      voice: document.querySelector("#voice-select").value,
      speed: Number(speedSlider.value),
      outputDir: folderInput.value,
      baseFilename: filenameInput.value,
      format: formatSelect.value,
    });
    setProgress(100, `Generated ${result.generated_files.length} ${result.generated_files.length === 1 ? "file" : "files"}.`);
    renderCompletion(result);
  } catch (error) {
    document.querySelector("#progress-title").textContent = "Generation stopped";
    setProgress(document.querySelector("#progress-track").getAttribute("aria-valuenow"), `Generation failed: ${String(error)}`);
    showToast(`Could not generate audio: ${String(error)}`);
  } finally {
    if (unlisten) await unlisten();
    setGenerationBusy(false);
  }
});

document.querySelector("#completion-license").addEventListener("click", () => {
  document.querySelector("#about-button").click();
});

const aboutDialog = document.querySelector("#about-dialog");
document.querySelector("#about-button").addEventListener("click", async () => {
  aboutDialog.showModal();
  const licenseContent = document.querySelector("#license-content");
  const invoke = window.__TAURI__?.core?.invoke;
  if (!invoke) {
    licenseContent.innerHTML = '<p class="field-hint">License text is available in the desktop app.</p>';
    return;
  }
  licenseContent.innerHTML = '<p class="field-hint">Loading bundled license information…</p>';
  try {
    const info = await invoke("get_license_info");
    licenseContent.replaceChildren(
      licenseSection("LICENSE", info.license),
      licenseSection("NOTICE", info.notice),
    );
  } catch (error) {
    licenseContent.textContent = `Could not load license information: ${String(error)}`;
  }
});

function licenseSection(title, content) {
  const section = document.createElement("section");
  section.className = "license-section";
  const heading = document.createElement("h3");
  heading.textContent = title;
  const pre = document.createElement("pre");
  pre.textContent = content;
  section.append(heading, pre);
  return section;
}

document.querySelector("#close-about").addEventListener("click", () => aboutDialog.close());
aboutDialog.addEventListener("click", (event) => {
  if (event.target === aboutDialog) aboutDialog.close();
});

updateControls();
