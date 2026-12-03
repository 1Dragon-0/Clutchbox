const invoke = window.__TAURI__?.core?.invoke;
const convertFileSrc = window.__TAURI__?.core?.convertFileSrc;

const state = {
  snapshot: null,
  page: "home",
  filter: "all",
  search: "",
  thumbs: new Map(),
  busy: false,
  settingsDirty: false,

  audioTests: {},

  language: "es",
};

const KIND_KEYS = { clip: "kind.clip", recording: "kind.recording", edit: "kind.edit" };
const BUFFER_MODE_KEYS = {
  always: "settings.always",
  auto: "settings.auto",
  manual: "settings.manual",
};
const BUFFER_MODE_HELP_KEYS = {
  always: "settings.bufferModeHelpAlways",
  auto: "settings.bufferModeHelpAuto",
  manual: "settings.bufferModeHelpManual",
};

function kindLabel(kind) {
  return t(KIND_KEYS[kind] || KIND_KEYS.clip);
}

function bufferModeLabel(mode) {
  return t(BUFFER_MODE_KEYS[mode] || BUFFER_MODE_KEYS.always);
}

function bufferModeHelp(mode) {
  return t(BUFFER_MODE_HELP_KEYS[mode] || BUFFER_MODE_HELP_KEYS.always);
}

function pageMeta(page) {
  return {
    home: [t("page.home.title"), t("page.home.sub")],
    library: [t("page.library.title"), t("page.library.sub")],
    community: [t("page.community.title"), t("page.community.sub")],
    settings: [t("page.settings.title"), t("page.settings.sub")],
  }[page] || [t("page.home.title"), t("page.home.sub")];
}

function fmtDuration(seconds) {
  const total = Math.max(0, Math.round(Number(seconds) || 0));
  const h = Math.floor(total / 3600);
  const m = Math.floor((total % 3600) / 60);
  const s = total % 60;
  return h > 0
    ? `${h}:${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`
    : `${m}:${String(s).padStart(2, "0")}`;
}

function fmtSize(bytes) {
  const value = Number(bytes) || 0;
  const units = ["B", "KB", "MB", "GB", "TB"];
  let size = value;
  let unit = 0;
  while (size >= 1024 && unit < units.length - 1) {
    size /= 1024;
    unit += 1;
  }
  return unit <= 1 ? `${Math.round(size)} ${units[unit]}` : `${size.toFixed(1)} ${units[unit]}`;
}

function fmtDate(epoch) {
  const date = new Date((Number(epoch) || 0) * 1000);
  if (Number.isNaN(date.getTime())) return "—";
  return date.toLocaleString(dateLocale(), {
    day: "2-digit",
    month: "2-digit",
    hour: "2-digit",
    minute: "2-digit",
  });
}

function toast(message, kind = "info") {
  const host = document.getElementById("toasts");
  const node = document.createElement("div");
  node.className = `toast${kind === "error" ? " error" : ""}`;
  node.textContent = message;
  host.appendChild(node);
  setTimeout(() => node.remove(), kind === "error" ? 7000 : 4200);
}

function banner(message) {
  const node = document.getElementById("banner");
  if (!message) {
    node.classList.add("hidden");
    node.textContent = "";
    return;
  }
  node.textContent = message;
  node.classList.remove("hidden");
}

function busy(button, value, label) {
  if (!button) return;
  button.disabled = value;
  if (value) {
    if (label) {
      button.dataset.original = button.textContent;
      button.textContent = label;
    }
    return;
  }

  if (button.dataset.original) {
    button.textContent = button.dataset.original;
    delete button.dataset.original;
  }
}

async function refresh({ rescan = false } = {}) {
  if (!invoke) {
    banner(t("toast.tauriRequired"));
    return;
  }
  try {
    if (rescan) await invoke("scan_library");
    state.snapshot = await invoke("snapshot");
    syncLanguage(state.snapshot?.config?.ui?.language);
    banner("");
    render();
  } catch (error) {
    banner(String(error));
  }
}

function syncLanguage(code) {
  if (!code || code === state.language) return;
  if (!isSupportedLanguage(code)) return;
  state.language = code;
  setLanguage(code);
  applyStaticTranslations();
  setPage(state.page);
}

function render() {
  const snap = state.snapshot;
  if (!snap) return;
  const status = snap.status || {};
  const clips = snap.clips || [];

  renderStatus(status, snap.config);
  if (!document.querySelector("dialog.modal[open]")) {
    renderHome(status, snap.config, clips);
    renderLibrary(clips);

    if (!(state.page === "settings" && state.settingsDirty)) {
      renderSettings(snap);
    }
  }
}

function renderStatus(status, config) {
  const dot = document.getElementById("engine-dot");
  const label = document.getElementById("engine-text");
  if (status.buffer) {
    dot.className = "dot on";
    label.textContent = t("status.bufferOn");
  } else {
    dot.className = "dot";
    label.textContent = t("status.bufferOff");
  }

  const pill = document.getElementById("buffer-pill");
  pill.classList.toggle("on", Boolean(status.buffer));
  pill.querySelector(".dot").className = `dot${status.buffer ? " on" : ""}`;
  const bufferText = document.getElementById("buffer-text");
  bufferText.textContent = status.buffer ? t("status.bufferOn") : t("status.bufferOff");

  const engineText = document.getElementById("engine-text");
  if (status.engine === null) {
    engineText.textContent = t("status.engineMissing");
    dot.className = "dot";
  }

  document.querySelectorAll(".dot").forEach((node) => {
    if (node.closest(".pill")) node.classList.toggle("on", Boolean(status.buffer));
  });

  const badge = document.getElementById("hero-badge");
  if (badge) {
    if (status.recording) {
      const started = Number(status.started) || 0;
      const elapsed = started > 0 ? Date.now() / 1000 - started : 0;
      badge.textContent = fmtDuration(elapsed);
    } else {
      badge.textContent = `${config.capture.buffer_seconds}s`;
    }
  }
}

function renderHome(status, config, clips) {
  const title = document.getElementById("hero-title");
  const copy = document.getElementById("hero-copy");
  const eyebrow = document.getElementById("hero-eyebrow");
  const record = document.getElementById("record-toggle");
  const badge = document.getElementById("hero-badge");
  const bufferSeconds = config.capture.buffer_seconds;
  const mode = config.behavior.buffer_mode || "always";
  const modeLabel = bufferModeLabel(mode);
  const source = status.buffer || status.recording ? status.game || t("common.desktop") : "";
  const heroSource = document.getElementById("hero-source");
  if (source) {
    heroSource.innerHTML = `<span class="dot on"></span> ${status.recording ? t("home.recording") : t("home.capturing")} <strong>${escapeHtml(source)}</strong> <span class="mode-chip">${modeLabel}</span>`;
  } else {
    heroSource.innerHTML = `<span class="dot"></span> ${t("home.bufferOff")} <span class="mode-chip">${modeLabel}</span>`;
  }

  if (status.recording) {
    eyebrow.textContent = t("home.recordingEyebrow");
    title.textContent = status.game
      ? t("home.recordingTitleGame", { game: status.game })
      : t("home.recordingTitle");
    copy.textContent = t("home.recordingCopy");
    record.textContent = t("home.stopRecording");
    badge.textContent = "REC";
    badge.style.fontSize = "22px";
  } else if (status.buffer) {
    eyebrow.textContent = t("home.readyEyebrow");
    title.textContent = t("home.readyTitle");
    copy.textContent =
      config.capture.buffer_storage === "disk"
        ? t("home.readyCopyDisk", { seconds: bufferSeconds })
        : t("home.readyCopyMemory", { seconds: bufferSeconds });
    record.textContent = t("home.record");
    badge.textContent = `${bufferSeconds}s`;
    badge.style.fontSize = "30px";
  } else {
    eyebrow.textContent = t("home.offEyebrow");
    title.textContent = t("home.offTitle");
    copy.textContent = t("home.offCopy");
    record.textContent = t("home.record");
    badge.textContent = "OFF";
    badge.style.fontSize = "24px";
  }

  const totalSize = clips.reduce((sum, clip) => sum + (Number(clip.size) || 0), 0);
  const totalTime = clips.reduce((sum, clip) => sum + (Number(clip.duration) || 0), 0);
  document.getElementById("home-stats").innerHTML = `
    <div class="stat"><div class="label">${t("home.statsClips")}</div><div class="value">${clips.length}</div></div>
    <div class="stat"><div class="label">${t("home.statsSpace")}</div><div class="value">${fmtSize(totalSize)}</div></div>
    <div class="stat"><div class="label">${t("home.statsDuration")}</div><div class="value">${fmtDuration(totalTime)}</div></div>
  `;

  const recent = document.getElementById("home-recent");
  recent.replaceChildren();
  clips.slice(0, 4).forEach((clip) => recent.appendChild(clipCard(clip)));
}

function renderLibrary(clips) {
  const query = state.search.trim().toLowerCase();
  const filtered = clips.filter((clip) => {
    if (state.filter === "fav") {
      if (!clip.favorite) return false;
    } else if (state.filter !== "all" && clip.kind !== state.filter) {
      return false;
    }
    if (!query) return true;
    return (
      String(clip.name || "").toLowerCase().includes(query) ||
      String(clip.game || "").toLowerCase().includes(query) ||
      String(clip.path || "").toLowerCase().includes(query) ||
      kindLabel(clip.kind).toLowerCase().includes(query)
    );
  });

  const grid = document.getElementById("library-grid");
  grid.replaceChildren();
  filtered.forEach((clip) => grid.appendChild(clipCard(clip)));
  document.getElementById("library-empty").classList.toggle("hidden", filtered.length > 0);
}

function clipCard(clip) {
  const card = document.createElement("article");
  card.className = `clip${clip.favorite ? " fav" : ""}`;

  const thumb = document.createElement("div");
  thumb.className = "clip-thumb";
  const img = document.createElement("img");
  img.alt = clip.title || t("clip.thumbAlt");
  thumb.appendChild(img);
  loadThumb(clip, img);

  const duration = document.createElement("span");
  duration.className = "clip-duration";
  duration.textContent = fmtDuration(clip.duration);
  thumb.appendChild(duration);

  const kind = document.createElement("span");
  kind.className = "clip-kind";
  kind.textContent = kindLabel(clip.kind);
  thumb.appendChild(kind);

  const fav = document.createElement("button");
  fav.type = "button";
  fav.className = `clip-fav${clip.favorite ? " on" : ""}`;
  fav.textContent = "★";
  fav.title = clip.favorite ? t("clip.favRemove") : t("clip.favAdd");
  fav.setAttribute("aria-pressed", String(Boolean(clip.favorite)));
  fav.addEventListener("click", (event) => {
    event.stopPropagation();
    toggleFavorite(clip);
  });
  thumb.appendChild(fav);

  const body = document.createElement("div");
  body.className = "clip-body";

  const title = document.createElement("div");
  title.className = "clip-title";
  title.textContent = clip.name || clip.game || clipTitle(clip);
  title.title = clip.path;

  const meta = document.createElement("div");
  meta.className = "clip-meta";
  const resolution = clip.width && clip.height ? `${clip.width}×${clip.height}` : "—";
  meta.textContent = `${fmtDate(clip.created)} · ${fmtSize(clip.size)} · ${resolution}`;

  const actions = document.createElement("div");
  actions.className = "clip-actions";
  actions.append(
    actionButton(t("clip.play"), () => openPath(clip.path)),
    actionButton(t("clip.trim"), () => openTrim(clip)),
    actionButton(t("clip.share"), () => openShare(clip)),
    actionButton(t("clip.rename"), () => openRename(clip)),
    actionButton(t("clip.delete"), () => openDelete(clip), "danger-text"),
  );

  body.append(title, meta, actions);
  card.append(thumb, body);
  return card;
}

function actionButton(label, handler, extraClass = "") {
  const button = document.createElement("button");
  button.className = `btn small ghost${extraClass ? ` ${extraClass}` : ""}`;
  button.textContent = label;
  button.addEventListener("click", handler);
  return button;
}

function clipTitle(clip) {
  if (clip.name && clip.name.trim()) return clip.name;
  if (clip.game) return clip.game;
  const stamp = fmtDate(clip.created);
  return `${kindLabel(clip.kind)} · ${stamp}`;
}

function loadThumb(clip, img) {
  if (!clip.thumb) {
    img.remove();
    return;
  }
  const cached = state.thumbs.get(clip.thumb);
  if (cached) {
    img.src = cached;
    return;
  }
  invoke("thumbnail", { path: clip.thumb })
    .then((data) => {
      if (!data) {
        img.remove();
        return;
      }
      state.thumbs.set(clip.thumb, data);
      img.src = data;
    })
    .catch(() => img.remove());
}

async function openPath(path) {
  try {
    await invoke("open_path", { path });
  } catch (error) {
    toast(String(error), "error");
  }
}

async function saveClip() {
  if (state.busy) return;
  state.busy = true;
  busy(document.getElementById("save-clip"), true, t("toast.saving"));
  try {
    const clip = await invoke("save_clip", { seconds: null });
    toast(t("toast.clipSaved", { duration: fmtDuration(clip.duration), size: fmtSize(clip.size) }));
    await refresh();
  } catch (error) {
    toast(String(error), "error");
  } finally {
    state.busy = false;
    busy(document.getElementById("save-clip"), false);
  }
}

async function toggleBuffer() {
  try {
    await invoke("buffer_action", { action: "toggle" });
    await refresh();
  } catch (error) {
    toast(String(error), "error");
  }
}

async function toggleRecord(button) {
  busy(button, true, t("toast.waiting"));
  try {
    const data = await invoke("record_action", { action: "toggle" });
    if (data && data.recording) {
      toast(data.game ? t("toast.recordingWithGame", { game: data.game }) : t("toast.recording"));
    } else if (data && data.clip) {
      toast(t("toast.sessionSaved", { duration: fmtDuration(data.clip.duration) }));
    }
    await refresh();
  } catch (error) {
    toast(String(error), "error");
  } finally {
    busy(button, false);
  }
}

function openModal(html) {
  closeModal();
  const dialog = document.createElement("dialog");
  dialog.className = "modal";
  dialog.innerHTML = html;
  dialog.addEventListener("cancel", (event) => {
    event.preventDefault();
    closeModal();
  });
  dialog.addEventListener("click", (event) => {
    if (event.target === dialog) closeModal();
  });
  document.body.appendChild(dialog);
  dialog.showModal();
  return dialog;
}

function closeModal() {
  document.querySelectorAll("dialog.modal").forEach((dialog) => {
    if (dialog.dataset.preview) {
      URL.revokeObjectURL(dialog.dataset.preview);
      delete dialog.dataset.preview;
    }
    dialog.close();
    dialog.remove();
  });
  if (document.activeElement instanceof HTMLElement) {
    document.activeElement.blur();
  }
}

async function toggleFavorite(clip) {
  try {
    const updated = await invoke("set_favorite", {
      path: clip.path,
      favorite: !clip.favorite,
    });
    const target = (state.snapshot?.clips || []).find((item) => item.path === clip.path);
    if (target) Object.assign(target, updated);
    toast(updated.favorite ? t("toast.favAdded") : t("toast.favRemoved"));
    render();
  } catch (error) {
    toast(String(error), "error");
  }
}

function openRename(clip) {
  const current = clip.name || clip.game || "";
  const modal = openModal(`
    <h3>${t("rename.title")}</h3>
    <p>${escapeHtml(clipTitle(clip))}</p>
    <div class="field">
      <label for="rename-name">${t("rename.label")}</label>
      <input id="rename-name" type="text" maxlength="120" value="${escapeHtml(current)}" />
      <p class="field-help">${t("rename.help")}</p>
    </div>
    <div class="modal-actions">
      <button class="btn ghost" id="rename-cancel">${t("rename.cancel")}</button>
      <button class="btn primary" id="rename-go">${t("rename.go")}</button>
    </div>
  `);

  const input = modal.querySelector("#rename-name");
  const go = modal.querySelector("#rename-go");
  modal.querySelector("#rename-cancel").addEventListener("click", closeModal);
  input.focus();
  input.select();

  const save = async () => {
    const name = input.value.trim();
    if (name === (clip.name || "")) {
      closeModal();
      return;
    }
    busy(go, true, t("toast.saving"));
    try {
      const updated = await invoke("rename_clip", { path: clip.path, name });
      const target = (state.snapshot?.clips || []).find((item) => item.path === clip.path);
      if (target) Object.assign(target, updated);
      closeModal();
      toast(t("toast.nameUpdated"));
      render();
    } catch (error) {
      toast(String(error), "error");
      busy(go, false);
    }
  };
  go.addEventListener("click", save);
  input.addEventListener("keydown", (event) => {
    if (event.key === "Enter") {
      event.preventDefault();
      save();
    }
  });
}

function openDelete(clip) {
  const modal = openModal(`
    <h3>${t("delete.title")}</h3>
    <p>${escapeHtml(clipTitle(clip))} · ${fmtDuration(clip.duration)} · ${fmtSize(clip.size)}</p>
    ${clip.favorite ? `<p class="field-help">${t("delete.favorite")}</p>` : ""}
    <div class="field">
      <label>${t("delete.how")}</label>
      <div class="choices" id="delete-mode">
        <button type="button" class="choice active" data-value="trash">${t("delete.trash")}<span>${t("delete.trashHint")}</span></button>
        <button type="button" class="choice" data-value="permanent">${t("delete.permanent")}<span>${t("delete.permanentHint")}</span></button>
      </div>
    </div>
    <div class="modal-actions">
      <button class="btn ghost" id="delete-cancel">${t("delete.cancel")}</button>
      <button class="btn danger" id="delete-go">${t("delete.go")}</button>
    </div>
  `);

  let mode = "trash";
  const group = modal.querySelector("#delete-mode");
  group.addEventListener("click", (event) => {
    const button = event.target.closest("[data-value]");
    if (!button) return;
    mode = button.dataset.value;
    group.querySelectorAll(".choice").forEach((item) => item.classList.toggle("active", item === button));
  });

  modal.querySelector("#delete-cancel").addEventListener("click", closeModal);
  const go = modal.querySelector("#delete-go");
  go.addEventListener("click", async () => {
    busy(go, true, t("toast.deleting"));
    try {
      await invoke("delete_clip", { path: clip.path, trash: mode === "trash" });
      state.thumbs.delete(clip.thumb);
      closeModal();
      toast(mode === "trash" ? t("toast.trashed") : t("toast.deleted"));
      await refresh();
    } catch (error) {
      toast(String(error), "error");
      busy(go, false);
    }
  });
}

function openTrim(clip) {
  const known = Math.max(0, Number(clip.duration) || 0);
  const modal = openModal(`
    <h3>${t("trim.title")}</h3>
    <p>${escapeHtml(clipTitle(clip))} · ${fmtDuration(known)}</p>
    <div class="trim-stage" id="trim-stage">
      <video id="trim-video" playsinline preload="metadata"></video>
      <button type="button" class="trim-play" id="trim-play" title="${t("trim.playTitle")}">▶</button>
    </div>
    <div class="trim-timeline" id="trim-timeline" role="group" aria-label="${t("trim.timelineAria")}">
      <div class="trim-fill" id="trim-fill"></div>
      <div class="trim-handle" id="trim-handle-start" data-handle="start" tabindex="0" aria-label="${t("trim.startAria")}"></div>
      <div class="trim-handle" id="trim-handle-end" data-handle="end" tabindex="0" aria-label="${t("trim.endAria")}"></div>
      <div class="trim-playhead" id="trim-playhead"></div>
    </div>
    <div class="trim-readout">
      <span id="trim-clock">0:00</span>
      <span id="trim-range">${t("trim.selection", { start: "0:00", end: fmtDuration(known), length: fmtDuration(known) })}</span>
    </div>
    <div class="field-row">
      <div class="field">
        <label for="trim-start">${t("trim.startLabel")}</label>
        <input id="trim-start" type="number" min="0" step="0.1" value="0" />
      </div>
      <div class="field">
        <label for="trim-end">${t("trim.endLabel")}</label>
        <input id="trim-end" type="number" min="0" step="0.1" value="${known.toFixed(1)}" />
      </div>
    </div>
    <label class="check">
      <input id="trim-precise" type="checkbox" checked />
      ${t("trim.precise")}
    </label>
    <div class="modal-actions">
      <button class="btn ghost" id="trim-cancel">${t("trim.cancel")}</button>
      <button class="btn primary" id="trim-go">${t("trim.go")}</button>
    </div>
  `);
  modal.classList.add("wide");

  const stage = modal.querySelector("#trim-stage");
  const video = modal.querySelector("#trim-video");
  const timeline = modal.querySelector("#trim-timeline");
  const fill = modal.querySelector("#trim-fill");
  const playhead = modal.querySelector("#trim-playhead");
  const startHandle = modal.querySelector("#trim-handle-start");
  const endHandle = modal.querySelector("#trim-handle-end");
  const clock = modal.querySelector("#trim-clock");
  const rangeLabel = modal.querySelector("#trim-range");
  const startInput = modal.querySelector("#trim-start");
  const endInput = modal.querySelector("#trim-end");
  const playButton = modal.querySelector("#trim-play");

  let duration = known;
  let start = 0;
  let end = known;
  let dragging = null;

  if (convertFileSrc) {

    invoke("trim_preview", { path: clip.path })
      .then((buffer) => {
        if (!buffer) return;
        const url = URL.createObjectURL(new Blob([buffer], { type: "video/mp4" }));
        modal.dataset.preview = url;
        video.src = url;
      })
      .catch((error) => {
        stage.classList.add("failed");
        stage.dataset.fail = t("trim.previewError", { error });
        toast(t("toast.previewFailed"), "error");
      });
  } else {
    stage.classList.add("failed");
    stage.dataset.fail = t("trim.tauri");
  }
  if (clip.thumb) {
    invoke("thumbnail", { path: clip.thumb })
      .then((data) => {
        if (data) video.poster = data;
      })
      .catch(() => {});
  }

  const clamp = (value, low, high) => Math.min(high, Math.max(low, value));

  function draw() {
    const total = duration > 0 ? duration : 1;
    const a = clamp(Math.min(start, end) / total, 0, 1);
    const b = clamp(Math.max(start, end) / total, 0, 1);
    fill.style.left = `${a * 100}%`;
    fill.style.width = `${Math.max(0, (b - a) * 100)}%`;
    startHandle.style.left = `${a * 100}%`;
    endHandle.style.left = `${b * 100}%`;
    const now = Number(video.currentTime) || 0;
    playhead.style.left = `${clamp(now / total, 0, 1) * 100}%`;
    clock.textContent = fmtDuration(now);
    rangeLabel.textContent = t("trim.selection", {
      start: fmtDuration(start),
      end: fmtDuration(end),
      length: fmtDuration(end - start),
    });

    if (document.activeElement !== startInput) startInput.value = start.toFixed(1);
    if (document.activeElement !== endInput) endInput.value = end.toFixed(1);
  }

  function setStart(value) {
    start = clamp(Number(value) || 0, 0, Math.max(0, end - 0.1));
  }

  function setEnd(value) {
    end = clamp(Number(value) || 0, Math.min(duration, start + 0.1), duration);
  }

  function timeFromEvent(event) {
    const rect = timeline.getBoundingClientRect();
    const ratio = clamp((event.clientX - rect.left) / Math.max(1, rect.width), 0, 1);
    return ratio * duration;
  }

  video.addEventListener("loadedmetadata", () => {
    if (Number.isFinite(video.duration) && video.duration > 0.05) {
      duration = video.duration;
      end = duration;
      draw();
    }
  });
  video.addEventListener("error", () => {
    stage.classList.add("failed");
    const err = video.error;
    const detail = err
      ? t("trim.code", { code: err.code }) + (err.message ? `: ${err.message}` : "")
      : t("trim.noDetails");
    const overlay = stage.querySelector(".trim-fail");
    if (overlay) overlay.textContent = `${t("trim.previewDetail", { detail })} — ${video.src}`;
    stage.dataset.fail = `${t("trim.previewDetail", { detail })}${video.src ? ` — ${video.src}` : ""}`;
    toast(t("toast.previewFailed"), "error");
  });
  video.addEventListener("timeupdate", () => {
    if (!video.paused && video.currentTime >= end) {
      video.pause();
      video.currentTime = start;
    }
    draw();
  });
  video.addEventListener("play", () => {
    playButton.textContent = "❚❚";
  });
  video.addEventListener("pause", () => {
    playButton.textContent = "▶";
  });

  playButton.addEventListener("click", () => {
    if (!video.paused) {
      video.pause();
      return;
    }
    if (video.currentTime < start || video.currentTime >= end) video.currentTime = start;
    video.play().catch(() => toast(t("toast.cannotPlay"), "error"));
  });

  timeline.addEventListener("pointerdown", (event) => {
    const handle = event.target.closest(".trim-handle");
    if (handle) {
      dragging = handle.dataset.handle;
      timeline.setPointerCapture(event.pointerId);
      event.preventDefault();
      return;
    }
    const time = timeFromEvent(event);
    video.currentTime = time;
    draw();
  });
  timeline.addEventListener("pointermove", (event) => {
    if (!dragging) return;
    const time = timeFromEvent(event);
    if (dragging === "start") {
      setStart(time);
      video.currentTime = start;
    } else {
      setEnd(time);
      video.currentTime = end;
    }
    draw();
  });
  const stopDrag = () => {
    dragging = null;
  };
  timeline.addEventListener("pointerup", stopDrag);
  timeline.addEventListener("pointercancel", stopDrag);

  [startHandle, endHandle].forEach((handle) => {
    handle.addEventListener("keydown", (event) => {
      if (event.key !== "ArrowLeft" && event.key !== "ArrowRight") return;
      event.preventDefault();
      const step = (event.shiftKey ? 2 : 0.5) * (event.key === "ArrowLeft" ? -1 : 1);
      if (handle.dataset.handle === "start") {
        setStart(start + step);
        video.currentTime = start;
      } else {
        setEnd(end + step);
        video.currentTime = end;
      }
      draw();
    });
  });

  startInput.addEventListener("input", () => {
    setStart(startInput.value);
    video.currentTime = start;
    draw();
  });
  endInput.addEventListener("input", () => {
    setEnd(endInput.value);
    video.currentTime = end;
    draw();
  });

  draw();
  modal.querySelector("#trim-cancel").addEventListener("click", () => {
    video.pause();
    closeModal();
  });
  const go = modal.querySelector("#trim-go");
  go.addEventListener("click", async () => {
    setStart(startInput.value);
    setEnd(endInput.value);
    if (!Number.isFinite(start) || !Number.isFinite(end) || end <= start) {
      toast(t("toast.trimRange"), "error");
      return;
    }
    video.pause();
    busy(go, true, t("toast.trimming"));
    try {
      const result = await invoke("trim_clip", {
        path: clip.path,
        start,
        end,
        precise: modal.querySelector("#trim-precise").checked,
      });
      closeModal();
      toast(t("toast.trimReady", { duration: fmtDuration(result.duration) }));
      await refresh();
    } catch (error) {
      toast(String(error), "error");
      busy(go, false);
    }
  });
}

function openShare(clip) {
  const config = state.snapshot?.config || {};
  const defaultService = config.share?.service || "catbox";
  const modal = openModal(`
    <h3>${t("share.title")}</h3>
    <p>${escapeHtml(clipTitle(clip))} · ${fmtSize(clip.size)}</p>
    <div class="field">
      <label>${t("share.service")}</label>
      <div class="choices" id="share-service">
        <button type="button" class="choice${defaultService === "catbox" ? " active" : ""}" data-value="catbox">catbox.moe<span>${t("share.catboxHint")}</span></button>
        <button type="button" class="choice${defaultService === "litterbox" ? " active" : ""}" data-value="litterbox">litterbox<span>${t("share.litterboxHint")}</span></button>
        <button type="button" class="choice${defaultService === "0x0" ? " active" : ""}" data-value="0x0">0x0.st<span>${t("share.zeroHint")}</span></button>
      </div>
    </div>
    <div class="field hidden" id="share-expiry-field">
      <label>${t("share.expiry")}</label>
      <div class="seg" id="share-expiry">
        <button type="button" class="seg-btn" data-value="1">1 h</button>
        <button type="button" class="seg-btn" data-value="12">12 h</button>
        <button type="button" class="seg-btn active" data-value="24">24 h</button>
        <button type="button" class="seg-btn" data-value="72">72 h</button>
      </div>
    </div>
    <div id="share-result"></div>
    <div class="modal-actions">
      <button class="btn ghost" id="share-close">${t("share.close")}</button>
      <button class="btn primary" id="share-go">${t("share.go")}</button>
    </div>
  `);

  let service = defaultService;
  let expiry = 24;
  const serviceBox = modal.querySelector("#share-service");
  const expiryField = modal.querySelector("#share-expiry-field");
  const expiryBox = modal.querySelector("#share-expiry");
  const syncExpiry = () =>
    expiryField.classList.toggle("hidden", service === "catbox");
  serviceBox.addEventListener("click", (event) => {
    const button = event.target.closest("[data-value]");
    if (!button) return;
    service = button.dataset.value;
    serviceBox
      .querySelectorAll(".choice")
      .forEach((item) => item.classList.toggle("active", item === button));
    syncExpiry();
  });
  expiryBox.addEventListener("click", (event) => {
    const button = event.target.closest("[data-value]");
    if (!button) return;
    expiry = Number(button.dataset.value);
    expiryBox
      .querySelectorAll(".seg-btn")
      .forEach((item) => item.classList.toggle("active", item === button));
  });
  syncExpiry();

  modal.querySelector("#share-close").addEventListener("click", closeModal);
  const go = modal.querySelector("#share-go");
  go.addEventListener("click", async () => {
    busy(go, true, t("toast.uploading"));
    try {
      const result = await invoke("share_clip", {
        path: clip.path,
        service,
        expiry,
      });
      const url = result.url;
      const expires = result.expires_hours
        ? ` · ${t("share.expires", { hours: result.expires_hours })}`
        : "";
      modal.querySelector("#share-result").innerHTML = `
        <div class="url-box">
          <input id="share-url" type="text" readonly value="${escapeHtml(url)}" />
          <button class="btn small" id="share-copy">${t("share.copy")}</button>
          <button class="btn small ghost" id="share-open">${t("share.open")}</button>
        </div>
        <p class="fineprint">${escapeHtml(result.service)}${expires}. ${t("share.importNote")}</p>
      `;
      modal.querySelector("#share-copy").addEventListener("click", () => copyText(url));
      modal.querySelector("#share-open").addEventListener("click", () => openUrl(url));
      modal.querySelector("#share-url").select();
      copyText(url);
      toast(t("toast.linkCopied"));
      await refresh();
    } catch (error) {
      toast(String(error), "error");
    } finally {
      busy(go, false);
    }
  });
}

async function copyText(text) {
  try {
    if (window.__TAURI__?.clipboardManager) {
      await window.__TAURI__.clipboardManager.writeText(text);
    } else if (navigator.clipboard) {
      await navigator.clipboard.writeText(text);
    }
  } catch (error) {
    toast(t("toast.copyFailed"), "error");
  }
}

async function openUrl(url) {
  try {
    await invoke("open_url", { url });
  } catch (error) {
    toast(String(error), "error");
  }
}

const AUDIO_KEYS = {
  desktop: ["settings.audioDesktop", "settings.audioDesktopHint"],
  both: ["settings.audioBoth", "settings.audioBothHint"],
  mic: ["settings.audioMic", "settings.audioMicHint"],
  none: ["settings.audioNone", "settings.audioNoneHint"],
  custom: ["settings.audioCustom", "settings.audioCustomHint"],
};

const MIC_PRESET_GAIN = 20;

function resolutionLabel(value) {
  if (!value || value === "native" || value === "nativa") return t("settings.native");
  const match = String(value).match(/^(\d+)x(\d+)$/);
  if (!match) return value;
  const height = Number(match[2]);
  const tag = { 720: "720p", 1080: "1080p", 1440: "1440p", 2160: "4K" }[height];
  return tag ? `${value} · ${tag}` : value;
}

function choiceGroup(id, options, current) {
  return `<div class="choices" id="${id}" role="group">
    ${options
      .map(
        ([value, label, hint]) => `
      <button type="button" class="choice ${String(value) === String(current) ? "active" : ""}"
        data-value="${escapeHtml(value)}">
        ${escapeHtml(label)}${hint ? `<span>${escapeHtml(hint)}</span>` : ""}
      </button>`,
      )
      .join("")}
  </div>`;
}

function audioInputState(capture, sources) {
  const saved = Array.isArray(capture.audio_inputs) ? capture.audio_inputs : [];
  const byId = new Map(saved.filter((input) => input.id).map((input) => [input.id, input]));
  const mode = capture.audio || "both";
  const rows = sources.map((source) => {
    const entry = byId.get(source.id);
    let enabled;
    if (entry) {
      enabled = Boolean(entry.enabled);
    } else if (mode === "none") {
      enabled = false;
    } else if (mode === "desktop") {
      enabled = source.kind === "monitor";
    } else if (mode === "mic") {
      enabled = source.kind === "mic" && Boolean(source.default);
    } else if (mode === "both") {
      enabled = source.kind === "monitor" || (source.kind === "mic" && Boolean(source.default));
    } else {
      enabled = false;
    }

    const presetGain =
      source.kind === "mic" && enabled && (mode === "mic" || mode === "both")
        ? MIC_PRESET_GAIN
        : 0;
    return {
      id: source.id,

      label: source.label || entry?.label || source.id,
      kind: source.kind || entry?.kind || "mic",
      enabled,
      gain_db: entry ? Number(entry.gain_db) || 0 : presetGain,
      default: Boolean(source.default),
      state: source.state || "",
      missing: false,
    };
  });
  const seen = new Set(rows.map((row) => row.id));
  saved.forEach((entry) => {
    if (!entry.id || seen.has(entry.id)) return;
    rows.push({
      id: entry.id,
      label: entry.label || entry.id,
      kind: entry.kind || "mic",
      enabled: false,
      gain_db: Number(entry.gain_db) || 0,
      default: false,
      state: "",
      missing: true,
    });
  });
  return rows;
}

function audioRow(input) {

  const kindLabel = input.kind === "monitor" ? t("settings.systemAudio") : t("settings.microphone");
  const stateKeys = {
    RUNNING: "settings.stateRunning",
    IDLE: "settings.stateIdle",
    SUSPENDED: "settings.stateSuspended",
  };
  const stateLabel = input.missing
    ? t("settings.stateMissing")
    : stateKeys[String(input.state || "").toUpperCase()]
      ? t(stateKeys[String(input.state || "").toUpperCase()])
      : "";
  return `
    <div class="audio-row${input.enabled ? "" : " off"}${input.missing ? " missing" : ""}"
         data-id="${escapeHtml(input.id)}" data-kind="${escapeHtml(input.kind)}"
         data-default="${input.default ? "true" : "false"}">
      <label class="audio-toggle">
        <input type="checkbox" class="audio-enabled" ${input.enabled ? "checked" : ""} ${input.missing ? "disabled" : ""} />
        <span class="audio-labels">
          <span class="audio-name" title="${escapeHtml(input.label)}">${escapeHtml(input.label)}</span>
          <span class="audio-tag">${kindLabel}${stateLabel ? ` · ${escapeHtml(stateLabel)}` : ""}</span>
        </span>
      </label>
      <div class="audio-gain">
        <input type="range" class="audio-gain-range" min="-60" max="30" step="1"
          value="${input.gain_db}" ${input.missing ? "disabled" : ""}
          aria-label="${t("settings.gainAria", { label: escapeHtml(input.label) })}" />
        <span class="audio-gain-box">
          <input type="number" class="audio-gain-number" min="-60" max="30" step="1"
            value="${input.gain_db}" ${input.missing ? "disabled" : ""} />
          <span>dB</span>
        </span>
      </div>
      <button type="button" class="btn small ghost audio-test" ${input.missing ? "disabled" : ""}>${t("settings.test")}</button>
      ${(() => {
        const test = state.audioTests?.[input.id];
        if (!test) return '<span class="audio-test-result"></span>';
        return `<span class="audio-test-result ${test.kind || ""}">${escapeHtml(test.text)}</span>`;
      })()}
    </div>`;
}

function cssEscape(value) {
  if (window.CSS && typeof window.CSS.escape === "function") return window.CSS.escape(value);
  return String(value).replace(/[^a-zA-Z0-9_-]/g, (char) => `\\${char}`);
}

function readSettingsDraft(host) {
  const groups = {};
  host.querySelectorAll(".choices[id], .seg[id]").forEach((group) => {
    if (group.id === "set-language") return;
    const active = group.querySelector(".active");
    if (!active) return;
    groups[group.id] = active.dataset.value ?? active.dataset.mode ?? null;
  });
  const audio = {};
  host.querySelectorAll(".audio-row").forEach((row) => {
    audio[row.dataset.id] = {
      enabled: Boolean(row.querySelector(".audio-enabled")?.checked),
      gain: row.querySelector(".audio-gain-number")?.value,
    };
  });
  const inputs = {};
  host.querySelectorAll(".settings-grid input[id]").forEach((input) => {
    if (input.type !== "checkbox") inputs[input.id] = input.value;
  });
  return { groups, audio, inputs };
}

function writeSettingsDraft(host, draft) {
  if (!host) return;
  for (const [id, value] of Object.entries(draft.groups)) {
    if (value === null || value === undefined) continue;
    host
      .querySelectorAll(`#${cssEscape(id)} .choice, #${cssEscape(id)} .seg-btn`)
      .forEach((button) => {
        button.classList.toggle(
          "active",
          button.dataset.value === value || button.dataset.mode === value,
        );
      });
  }
  for (const [id, value] of Object.entries(draft.inputs)) {
    const input = host.querySelector(`#${cssEscape(id)}`);
    if (input) input.value = value;
  }
  for (const [id, saved] of Object.entries(draft.audio)) {
    const row = host.querySelector(`.audio-row[data-id="${cssEscape(id)}"]`);
    if (!row) continue;
    const checkbox = row.querySelector(".audio-enabled");
    if (checkbox && !checkbox.disabled) checkbox.checked = saved.enabled;
    if (saved.gain !== undefined) {
      row.querySelector(".audio-gain-number").value = saved.gain;
      row.querySelector(".audio-gain-range").value = saved.gain;
    }
    row.classList.toggle("off", !row.querySelector(".audio-enabled")?.checked);
  }
}

async function switchLanguage(code) {
  if (!isSupportedLanguage(code) || code === state.language) return;
  const host = document.getElementById("settings-body");
  const draft = host && state.settingsDirty ? readSettingsDraft(host) : null;
  state.language = code;
  setLanguage(code);
  applyStaticTranslations();
  setPage(state.page);
  if (state.snapshot) render();
  try {
    await invoke("set_language", { language: code });
  } catch (error) {
    toast(String(error), "error");
  }
  state.settingsDirty = false;
  await refresh();
  if (draft) {
    writeSettingsDraft(document.getElementById("settings-body"), draft);
    state.settingsDirty = true;
  }
}

function renderSettings(snap) {

  const scroller = document.querySelector(".main");
  const scrollTop = scroller ? scroller.scrollTop : 0;
  const config = snap.config;
  const capture = config.capture;
  const behavior = config.behavior;
  const mode = behavior.buffer_mode || "always";
  const backend = snap.status.window_backend || "—";
  const hotkeys = snap.hotkeys || {};
  const hotkeyBackend = hotkeys.backend || "unavailable";
  const hotkeyBackendLabel =
    {
      hyprland: t("settings.hotkeysBackendHyprland"),
      portal: t("settings.hotkeysBackendPortal"),
      unavailable: t("settings.hotkeysBackendUnavailable"),
      starting: t("settings.hotkeysBackendStarting"),
    }[hotkeyBackend] || hotkeyBackend;
  const detectWarning =
    mode === "auto" && backend === "ninguno"
      ? t("settings.detectionWarning")
      : "";

  const monitorInfo = snap.monitors || {};
  const monitors = Array.isArray(monitorInfo.monitors) ? monitorInfo.monitors : [];
  const shared = Array.isArray(monitorInfo.shared) ? monitorInfo.shared : [];
  const monitorOptions = [
    ["auto", t("settings.monitorAuto"), t("settings.monitorAutoHint")],
    ...monitors.map((monitor) => [
      monitor.name,
      monitor.name,
      `${monitor.width}×${monitor.height}` +
        (shared.includes(monitor.name) ? ` · ${t("settings.monitorShared")}` : "") +
        (monitor.primary ? ` · ${t("settings.monitorPrimary")}` : ""),
    ]),
  ];
  if (
    capture.monitor &&
    capture.monitor !== "auto" &&
    !monitors.some((monitor) => monitor.name === capture.monitor)
  ) {
    monitorOptions.push([capture.monitor, capture.monitor, t("settings.monitorMissing")]);
  }

  const resolutions = ["native", "1280x720", "1920x1080", "2560x1440", "3840x2160"];
  if (!resolutions.includes(capture.resolution)) resolutions.push(capture.resolution);
  const resolutionOptions = resolutions.map((value) => [value, resolutionLabel(value), ""]);

  const fpsOptions = [...new Set([30, 60, 120, 144, Number(capture.fps) || 60])]
    .sort((a, b) => a - b)
    .map((fps) => [fps, `${fps} fps`, fps === 60 ? t("settings.recommended") : ""]);

  const audioOptions = Object.entries(AUDIO_KEYS).map(([value, [labelKey, hintKey]]) => [
    value,
    t(labelKey),
    t(hintKey),
  ]);
  const audioSources = Array.isArray(snap.audio) ? snap.audio : [];
  const audioRows = audioInputState(capture, audioSources);
  const currentAudio = AUDIO_KEYS[capture.audio] ? capture.audio : "custom";

  const host = document.getElementById("settings-body");
  host.innerHTML = `
    <div class="settings-grid">
      <section class="card settings-card">
        <h3>${t("settings.languageTitle")}</h3>
        <div class="settings-fields">
          <div class="field span-all">
            <p class="field-help">${t("settings.languageHelp")}</p>
            ${choiceGroup(
              "set-language",
              LANGS.map((code) => [code, LANG_NAMES[code], ""]),
              state.language,
            )}
          </div>
        </div>
      </section>

      <section class="card settings-card mode-card">
        <h3>${t("settings.bufferMode")}</h3>
        <div class="mode-layout">
          <div>
            <p class="mode-help">${bufferModeHelp(mode)}</p>
            <p class="mode-help">${t("settings.detection", { backend: `<strong>${backend}</strong>` })}${detectWarning}</p>
          </div>
          <div class="seg" id="buffer-mode" role="group" aria-label="${t("settings.bufferMode")}">
            <button type="button" class="seg-btn ${mode === "always" ? "active" : ""}" data-mode="always">${t("settings.always")}</button>
            <button type="button" class="seg-btn ${mode === "auto" ? "active" : ""}" data-mode="auto">${t("settings.auto")}</button>
            <button type="button" class="seg-btn ${mode === "manual" ? "active" : ""}" data-mode="manual">${t("settings.manual")}</button>
          </div>
        </div>
      </section>

      <section class="card settings-card capture-card">
        <h3>${t("settings.capture")}</h3>
        <div class="settings-fields">
        <div class="field span-all">
          <label>${t("settings.monitor")}</label>
          ${choiceGroup("set-monitor", monitorOptions, capture.monitor)}
          <p class="field-help">${t("settings.monitorHelp")}</p>
        </div>
        <div class="field">
          <label>${t("settings.resolution")}</label>
          ${choiceGroup("set-resolution", resolutionOptions, capture.resolution)}
        </div>
        <div class="field">
          <label>${t("settings.fps")}</label>
          ${choiceGroup("set-fps", fpsOptions, capture.fps)}
        </div>
        <div class="field span-all">
          <label>${t("settings.audio")}</label>
          ${choiceGroup("set-audio", audioOptions, currentAudio)}
          <p class="field-help">${t("settings.audioHelp")}</p>
        </div>
        <div class="field span-all">
          <label>${t("settings.devices")}</label>
          <div class="audio-list" id="audio-devices">
            ${audioRows.length ? audioRows.map(audioRow).join("") : `<p class="field-help">${t("settings.noDevices")}</p>`}
          </div>
          <p class="field-help">${t("settings.devicesHelp")}</p>
        </div>
        <div class="field">
          <label>${t("settings.bitrate")}</label>
          <input type="number" id="set-bitrate" min="500" max="100000" step="500" value="${capture.bitrate_kbps}" />
        </div>
        <div class="field">
          <label>${t("settings.buffer")}</label>
          <input type="number" id="set-buffer" min="5" max="600" step="5" value="${capture.buffer_seconds}" />
        </div>
        <div class="field">
          <label>${t("settings.storage")}</label>
          ${choiceGroup(
            "set-storage",
            [
              ["ram", t("settings.ram"), t("settings.ramHint")],
              ["disk", t("settings.disk"), t("settings.diskHint")],
            ],
            capture.buffer_storage,
          )}
        </div>
        <div class="field">
          <label>${t("settings.cursor")}</label>
          ${choiceGroup(
            "set-cursor",
            [
              ["true", t("settings.yes"), t("settings.yesHint")],
              ["false", t("settings.no"), t("settings.noHint")],
            ],
            String(capture.cursor),
          )}
        </div>
        <div class="field span-all">
          <label>${t("settings.hotkeys")}</label>
          <div class="hotkey-stack">
            <input type="text" id="set-hotkey-clip" value="${escapeHtml(config.hotkeys.clip)}" aria-label="${t("settings.hotkeyClipAria")}" />
            <input type="text" id="set-hotkey-record" value="${escapeHtml(config.hotkeys.record)}" aria-label="${t("settings.hotkeyRecordAria")}" />
            <input type="text" id="set-hotkey-buffer" value="${escapeHtml(config.hotkeys.buffer)}" aria-label="${t("settings.hotkeyBufferAria")}" />
          </div>
          <p class="field-help">${t("settings.hotkeysHelp")}</p>
        </div>
        </div>
        <div class="settings-actions">
          <button class="btn" id="save-settings">${t("settings.save")}</button>
          <button class="btn ghost" id="reset-capture">${t("settings.resetCapture")}</button>
        </div>
      </section>

      <section class="card settings-card">
        <h3>${t("settings.library")}</h3>
        <div class="settings-fields">
          <div class="field">
            <label for="set-max-gb">${t("settings.maxGb")}</label>
            <input type="number" id="set-max-gb" min="0" max="100000" step="1" value="${config.library?.max_size_gb ?? 0}" />
            <p class="field-help">${t("settings.maxGbHelp")}</p>
          </div>
          <div class="field">
            <label for="set-keep-days">${t("settings.keepDays")}</label>
            <input type="number" id="set-keep-days" min="0" max="3650" step="1" value="${config.library?.keep_days ?? 0}" />
            <p class="field-help">${t("settings.keepDaysHelp")}</p>
          </div>
          <div class="kv-list span-all">
            <div class="kv"><span>${t("settings.folder")}</span><span>${escapeHtml(snap.paths.library)}</span></div>
            <div class="kv"><span>${t("settings.config")}</span><span>${escapeHtml(snap.paths.config)}</span></div>
            <div class="kv"><span>${t("settings.engineLog")}</span><span>${escapeHtml(snap.paths.engine_log)}</span></div>
            <div class="kv"><span>${t("settings.sharing")}</span><span>${config.share.service}</span></div>
            <div class="kv"><span>${t("settings.engine")}</span><span>${snap.status.engine_kind === "gstreamer" ? `GStreamer (${snap.status.engine})` : "gpu-screen-recorder"}</span></div>
          </div>
        </div>
        <div class="hero-actions">
          <button class="btn" id="open-folder">${t("settings.openFolder")}</button>
          <button class="btn ghost" id="open-config">${t("settings.editConfig")}</button>
        </div>
      </section>

      <section class="card settings-card">
        <h3>${t("settings.integration")}</h3>
        <div class="kv-list">
          <div class="kv"><span>${t("settings.hotkeysRow")}</span><span>${escapeHtml(hotkeyBackendLabel)}</span></div>
          <div class="kv"><span>${t("settings.tray")}</span><span>StatusNotifier</span></div>
          <div class="kv"><span>${t("settings.closeToTray")}</span><span>${behavior.close_to_tray ? t("settings.yes") : t("settings.no")}</span></div>
          <div class="kv"><span>${t("settings.notifications")}</span><span>${behavior.notify ? t("settings.yes") : t("settings.no")}</span></div>
          <div class="kv"><span>${t("settings.activeMonitor")}</span><span>${escapeHtml(monitorInfo.active || capture.monitor)}</span></div>
        </div>
        <div class="hero-actions">
          <button class="btn danger" id="quit-app">${t("settings.quit")}</button>
        </div>
      </section>
    </div>
  `;

  host.querySelector("#open-folder").addEventListener("click", () =>
    invoke("open_folder").catch((error) => toast(String(error), "error")),
  );
  host.querySelector("#open-config").addEventListener("click", () =>
    invoke("open_config").catch((error) => toast(String(error), "error")),
  );
  host.querySelector("#quit-app").addEventListener("click", () => invoke("quit_app"));
  host.querySelectorAll("#buffer-mode .seg-btn").forEach((button) => {
    button.addEventListener("click", async () => {
      try {
        await invoke("set_buffer_mode", { mode: button.dataset.mode });
        toast(t("toast.bufferMode", { mode: bufferModeLabel(button.dataset.mode) }));
        await refresh();
      } catch (error) {
        toast(String(error), "error");
      }
    });
  });

  host.querySelectorAll(".choices").forEach((group) => {

    if (group.id === "set-language") return;
    group.querySelectorAll(".choice").forEach((button) => {
      button.addEventListener("click", () => {
        group.querySelectorAll(".choice").forEach((other) => other.classList.remove("active"));
        button.classList.add("active");
        state.settingsDirty = true;
      });
    });
  });

  host.querySelectorAll("#set-language .choice").forEach((button) => {
    button.addEventListener("click", () => switchLanguage(button.dataset.value));
  });

  const audioList = host.querySelector("#audio-devices");
  const syncAudioRow = (row) => {
    const checkbox = row?.querySelector(".audio-enabled");
    if (row && checkbox) row.classList.toggle("off", !checkbox.checked);
  };
  const markAudioCustom = () => {
    host.querySelectorAll("#set-audio .choice").forEach((button) => {
      button.classList.toggle("active", button.dataset.value === "custom");
    });
  };
  const applyAudioPreset = (mode) => {
    if (mode === "custom") return;
    host.querySelectorAll(".audio-row").forEach((row) => {
      const checkbox = row.querySelector(".audio-enabled");
      if (!checkbox || checkbox.disabled) return;
      const kind = row.dataset.kind;
      const isDefault = row.dataset.default === "true";
      let enabled;
      switch (mode) {
        case "none":
          enabled = false;
          break;
        case "desktop":
          enabled = kind === "monitor";
          break;
        case "mic":
          enabled = kind === "mic" && isDefault;
          break;
        case "both":
          enabled = kind === "monitor" || (kind === "mic" && isDefault);
          break;
        default:
          enabled = checkbox.checked;
      }
      checkbox.checked = enabled;
      syncAudioRow(row);

      if (enabled && kind === "mic" && (mode === "mic" || mode === "both")) {
        row.querySelector(".audio-gain-range").value = MIC_PRESET_GAIN;
        row.querySelector(".audio-gain-number").value = MIC_PRESET_GAIN;
      }
    });
  };
  host.querySelectorAll("#set-audio .choice").forEach((button) => {
    button.addEventListener("click", () => {
      applyAudioPreset(button.dataset.value);
      state.settingsDirty = true;
    });
  });
  if (audioList) {
    const onAudioEdit = (event) => {
      const row = event.target.closest(".audio-row");
      if (!row) return;
      if (event.target.classList.contains("audio-gain-range")) {
        row.querySelector(".audio-gain-number").value = event.target.value;
      } else if (event.target.classList.contains("audio-gain-number")) {
        row.querySelector(".audio-gain-range").value = event.target.value;
      }
      if (event.target.classList.contains("audio-enabled")) {
        syncAudioRow(row);
      }
      markAudioCustom();
      state.settingsDirty = true;
    };
    audioList.addEventListener("input", onAudioEdit);
    audioList.addEventListener("change", onAudioEdit);
    audioList.addEventListener("click", async (event) => {
      const button = event.target.closest(".audio-test");
      if (!button) return;
      const row = button.closest(".audio-row");
      const result = row.querySelector(".audio-test-result");
      const id = row.dataset.id;
      const remember = (text, kind) => {
        state.audioTests[id] = { text, kind };
        result.textContent = text;
        result.className = `audio-test-result ${kind || ""}`.trim();
      };
      button.disabled = true;
      remember(t("settings.testing"), "");
      try {
        const data = await invoke("test_audio", { id });
        const peak = Number(data.peak_db);
        if (peak <= -119) {
          remember(t("settings.noSignal"), "bad");
        } else {
          remember(t("settings.peak", { db: peak.toFixed(1) }), peak > -6 ? "hot" : "ok");
        }
      } catch (error) {
        remember(String(error), "bad");
      } finally {
        button.disabled = false;
      }
    });
  }

  host.querySelectorAll(".settings-grid input").forEach((input) => {
    input.addEventListener("input", () => {
      state.settingsDirty = true;
    });
  });

  const selected = (id) =>
    host.querySelector(`#${id} .choice.active`)?.dataset.value ?? "";

  host.querySelector("#save-settings").addEventListener("click", async () => {
    const button = host.querySelector("#save-settings");
    button.disabled = true;
    try {
      const patch = {
        monitor: selected("set-monitor"),
        resolution: selected("set-resolution"),
        fps: Number(host.querySelector("#set-fps .choice.active")?.dataset.value || capture.fps),
        audio: selected("set-audio"),
        audio_inputs: Array.from(host.querySelectorAll(".audio-row")).map((row) => ({
          id: row.dataset.id,
          label: row.querySelector(".audio-name")?.textContent?.trim() || "",
          kind: row.dataset.kind || "",
          enabled: Boolean(row.querySelector(".audio-enabled")?.checked),
          gain_db: Number(row.querySelector(".audio-gain-number")?.value) || 0,
        })),
        bitrate_kbps: Number(host.querySelector("#set-bitrate").value),
        buffer_seconds: Number(host.querySelector("#set-buffer").value),
        buffer_storage: selected("set-storage"),
        cursor: selected("set-cursor") === "true",
        hotkeys: {
          clip: host.querySelector("#set-hotkey-clip").value.trim(),
          record: host.querySelector("#set-hotkey-record").value.trim(),
          buffer: host.querySelector("#set-hotkey-buffer").value.trim(),
        },
        library_max_gb: Number(host.querySelector("#set-max-gb").value) || 0,
        library_keep_days: Number(host.querySelector("#set-keep-days").value) || 0,
      };
      const result = await invoke("save_settings", { patch });
      state.settingsDirty = false;
      if (result && result.hotkeys_error) {
        toast(result.hotkeys_error, "error");
      } else if (result && result.picker) {
        toast(t("toast.settingsSavedPicker"));
      } else {
        toast(t("toast.settingsSaved"));
      }
      await refresh();
    } catch (error) {
      toast(String(error), "error");
    } finally {
      button.disabled = false;
    }
  });

  host.querySelector("#reset-capture").addEventListener("click", async () => {
    try {
      await invoke("reset_capture");
      state.settingsDirty = false;
      toast(t("toast.permissionReset"));
      await refresh();
    } catch (error) {
      toast(String(error), "error");
    }
  });

  if (scroller) scroller.scrollTop = scrollTop;
}

function escapeHtml(value) {
  return String(value ?? "")
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;")
    .replaceAll("'", "&#39;");
}

function setPage(page) {
  state.page = page;
  document.querySelectorAll(".nav-item").forEach((item) => {
    item.classList.toggle("active", item.dataset.page === page);
  });
  document.querySelectorAll(".page").forEach((section) => {
    section.classList.toggle("active", section.id === `page-${page}`);
  });
  const [title, sub] = pageMeta(page);
  document.getElementById("page-title").textContent = title;
  document.getElementById("page-sub").textContent = sub;
}

document.querySelectorAll(".nav-item").forEach((item) => {
  item.addEventListener("click", () => setPage(item.dataset.page));
});

document.querySelectorAll("[data-go]").forEach((item) => {
  item.addEventListener("click", () => setPage(item.dataset.go));
});

document.getElementById("save-clip").addEventListener("click", saveClip);
document.getElementById("hero-clip").addEventListener("click", saveClip);
document.getElementById("buffer-pill").addEventListener("click", toggleBuffer);
document.getElementById("record-toggle").addEventListener("click", (event) =>
  toggleRecord(event.currentTarget),
);
document.getElementById("open-community").addEventListener("click", () =>
  invoke("open_community").catch((error) => toast(String(error), "error")),
);
document.getElementById("community-share").addEventListener("click", () => {
  const clips = state.snapshot?.clips || [];
  if (!clips.length) {
    toast(t("toast.needClip"), "error");
    return;
  }
  openShare(clips[0]);
});
document.getElementById("rescan").addEventListener("click", async (event) => {
  busy(event.currentTarget, true, t("library.rescanning"));
  await refresh({ rescan: true });
  busy(event.currentTarget, false);
});
document.getElementById("search").addEventListener("input", (event) => {
  state.search = event.target.value;
  renderLibrary(state.snapshot?.clips || []);
});
document.getElementById("filter").addEventListener("click", (event) => {
  const button = event.target.closest("[data-filter]");
  if (!button) return;
  state.filter = button.dataset.filter;
  document
    .querySelectorAll("#filter .seg-btn")
    .forEach((item) => item.classList.toggle("active", item === button));
  renderLibrary(state.snapshot?.clips || []);
});
document.addEventListener("keydown", (event) => {
  if (event.key === "Escape") closeModal();  if (event.key === "F8" && !event.repeat) {
    event.preventDefault();
    saveClip();
  }
  if (event.key === "F9" && !event.repeat) {
    event.preventDefault();
    const clips = state.snapshot?.clips || [];
    if (clips.length) openShare(clips[0]);
    else toast(t("toast.needClip"), "error");
  }
  if (event.key === "F10" && !event.repeat) {
    event.preventDefault();
    toggleBuffer();
  }
});

document.addEventListener("keydown", (event) => {
  const scroller = document.querySelector(".main");
  if (!scroller) return;
  const target = event.target instanceof Element ? event.target : null;
  if (target?.closest("input, textarea, select, [contenteditable]")) return;
  const page = Math.round(scroller.clientHeight * 0.9);
  const moves = {
    PageDown: page,
    PageUp: -page,
    Home: -scroller.scrollTop,
    End: scroller.scrollHeight,
  };
  if (!(event.key in moves)) return;
  event.preventDefault();
  scroller.scrollTop += moves[event.key];
});

setPage("home");
refresh();
setInterval(() => refresh(), 4000);

