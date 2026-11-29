const LANGS = ["es", "en", "ru"];

const LANG_NAMES = {
  es: "Español",
  en: "English",
  ru: "Русский",
};

const DATE_LOCALES = { es: "es-ES", en: "en-US", ru: "ru-RU" };

const I18N = {
  es: {
    "nav.home": "Inicio",
    "nav.library": "Biblioteca",
    "nav.community": "Medal.tv",
    "nav.settings": "Ajustes",
    "common.desktop": "Escritorio",
    "status.connecting": "Conectando…",
    "status.bufferOn": "Buffer activo",
    "status.bufferOff": "Buffer apagado",
    "status.engineMissing": "Motor no encontrado",

    "topbar.bufferToggle": "Activar o desactivar el buffer",
    "topbar.buffer": "Buffer",
    "topbar.saveClip": "Guardar clip",

    "page.home.title": "Inicio",
    "page.home.sub": "Tu buffer de repetición, listo para guardar.",
    "page.library.title": "Biblioteca",
    "page.library.sub": "Todos tus clips, sesiones y recortes.",
    "page.community.title": "Medal.tv",
    "page.community.sub": "Servicio externo Medal.tv; ClutchBox no sube clips.",
    "page.settings.title": "Ajustes",
    "page.settings.sub": "Captura, rutas e integración con el escritorio.",

    "home.eyebrow": "Buffer de repetición",
    "home.titleLoading": "Cargando estado…",
    "home.copyLoading":
      "ClutchBox guarda los últimos 60 segundos en memoria para que nunca pierdas una jugada.",
    "home.record": "Grabar sesión",
    "home.saveClip": "Guardar clip",
    "home.recent": "Recientes",
    "home.viewLibrary": "Ver biblioteca →",
    "home.capturing": "Capturando",
    "home.recording": "Grabando",
    "home.recordingEyebrow": "Grabación en curso",
    "home.recordingTitle": "Grabando sesión",
    "home.recordingTitleGame": "Grabando · {game}",
    "home.recordingCopy":
      "La sesión se guardará completa en Grabaciones. Pulsa «Detener sesión» cuando termines.",
    "home.stopRecording": "Detener sesión",
    "home.readyEyebrow": "Buffer de repetición",
    "home.readyTitle": "Tu buffer está listo",
    "home.readyCopyDisk":
      "Los últimos {seconds} segundos están en disco. Guarda un clip con el botón o con Super + Alt + F8.",
    "home.readyCopyMemory":
      "Los últimos {seconds} segundos están en memoria. Guarda un clip con el botón o con Super + Alt + F8.",
    "home.offEyebrow": "Buffer desactivado",
    "home.offTitle": "Activa el buffer para empezar",
    "home.offCopy":
      "Sin buffer no se puede capturar una jugada pasada. Actívalo y ClutchBox empezará a grabar en segundo plano.",
    "home.bufferOff": "Buffer apagado",
    "home.statsClips": "Clips",
    "home.statsSpace": "Espacio",
    "home.statsDuration": "Duración total",

    "library.searchPlaceholder": "Buscar por juego o archivo…",
    "library.filterAria": "Filtrar por tipo",
    "library.filterAll": "Todo",
    "library.filterClips": "Clips",
    "library.filterSessions": "Sesiones",
    "library.filterEdits": "Recortes",
    "library.filterFavorites": "Favoritos",
    "library.rescan": "Reescanear",
    "library.rescanning": "Escaneando…",
    "library.empty":
      "No hay clips todavía. Pulsa «Guardar clip» o usa Super + Alt + F8.",

    "kind.clip": "Clip",
    "kind.recording": "Sesión",
    "kind.edit": "Recorte",

    "clip.thumbAlt": "Miniatura",
    "clip.favAdd": "Añadir a favoritos",
    "clip.favRemove": "Quitar de favoritos",
    "clip.play": "Reproducir",
    "clip.trim": "Recortar",
    "clip.share": "Compartir",
    "clip.rename": "Renombrar",
    "clip.delete": "Borrar",

    "toast.clipSaved": "Clip guardado: {duration} · {size}",
    "toast.recordingWithGame": "Grabando: {game}",
    "toast.recording": "Grabando",
    "toast.sessionSaved": "Sesión guardada: {duration}",
    "toast.waiting": "Esperando…",
    "toast.saving": "Guardando…",
    "toast.deleting": "Borrando…",
    "toast.uploading": "Subiendo…",
    "toast.trimming": "Recortando…",
    "toast.favAdded": "Añadido a favoritos.",
    "toast.favRemoved": "Quitado de favoritos.",
    "toast.nameUpdated": "Nombre actualizado.",
    "toast.trashed": "Clip movido a la papelera.",
    "toast.deleted": "Clip borrado definitivamente.",
    "toast.linkCopied": "Enlace copiado al portapapeles.",
    "toast.copyFailed": "No se pudo copiar el enlace.",
    "toast.needClip": "Guarda un clip antes de compartirlo.",
    "toast.tauriRequired":
      "Esta interfaz necesita ejecutarse dentro de la app Tauri (cargo run -p clutchbox-ui).",
    "toast.bufferMode": "Modo del buffer: {mode}",
    "toast.settingsSaved":
      "Ajustes guardados. El motor se reinicia si el cambio lo requiere.",
    "toast.settingsSavedPicker":
      "Ajustes guardados. Elige la pantalla en el diálogo del sistema.",
    "toast.permissionReset":
      "Permiso olvidado: elige de nuevo la pantalla en el diálogo del sistema.",
    "toast.previewFailed":
      "No se pudo cargar la vista previa; puedes recortar igualmente por segundos.",
    "toast.cannotPlay": "El navegador no puede reproducir este vídeo.",
    "toast.trimRange": "El fin debe ser mayor que el inicio.",
    "toast.trimReady": "Recorte listo: {duration}",

    "rename.title": "Renombrar clip",
    "rename.label": "Nombre visible",
    "rename.help":
      "Solo cambia el título en ClutchBox. El archivo conserva su nombre original.",
    "rename.cancel": "Cancelar",
    "rename.go": "Guardar nombre",

    "delete.title": "Borrar clip",
    "delete.favorite":
      "Está marcado como favorito: los límites automáticos no lo borrarían.",
    "delete.how": "Cómo borrarlo",
    "delete.trash": "Papelera",
    "delete.trashHint": "Se puede recuperar",
    "delete.permanent": "Definitivo",
    "delete.permanentHint": "No se puede deshacer",
    "delete.cancel": "Cancelar",
    "delete.go": "Borrar",

    "trim.title": "Recortar clip",
    "trim.playTitle": "Reproducir la selección",
    "trim.timelineAria": "Línea de tiempo",
    "trim.startAria": "Inicio de la selección",
    "trim.endAria": "Fin de la selección",
    "trim.selection": "Selección {start} – {end} ({length})",
    "trim.startLabel": "Inicio (s)",
    "trim.endLabel": "Fin (s)",
    "trim.precise": "Corte exacto (recodifica; algo más lento)",
    "trim.cancel": "Cancelar",
    "trim.go": "Recortar selección",
    "trim.previewError": "No se pudo generar la vista previa: {error}",
    "trim.previewLoad": "No se pudo cargar la vista previa",
    "trim.previewDetail": "No se pudo cargar la vista previa ({detail})",
    "trim.code": "código {code}",
    "trim.noDetails": "sin detalles",
    "trim.tauri":
      "Esta interfaz necesita ejecutarse dentro de la app Tauri.",

    "share.title": "Compartir clip",
    "share.service": "Servicio",
    "share.catboxHint": "permanente",
    "share.litterboxHint": "temporal 1–72 h",
    "share.zeroHint": "temporal · puede caer",
    "share.expiry": "Caducidad",
    "share.copy": "Copiar",
    "share.open": "Abrir",
    "share.expires": "caduca en {hours} h",
    "share.importNote":
      "Para publicarlo en ClutchBox, importa el MP4 en la app oficial de Windows.",
    "share.close": "Cerrar",
    "share.go": "Crear enlace",

    "community.title": "Medal.tv (servicio externo)",
    "community.body":
      "ClutchBox no está integrado con Medal.tv. El botón abre la web de Medal.tv en una ventana aparte para ver tu perfil, las tendencias y los clips de la comunidad. La ventana usa un perfil persistente: solo tendrás que iniciar sesión una vez.",
    "community.open": "Abrir Medal.tv",
    "community.share": "Compartir un clip",
    "community.fineprint":
      "Subir clips desde Linux no está disponible por API. Crea el enlace público aquí y súbelo desde Medal.tv en el navegador o en su app.",

    "settings.languageTitle": "Idioma",
    "settings.languageHelp":
      "Elige el idioma de la app. Se guarda en config.toml (ui.language) y se aplica al instante, también en la bandeja y los avisos.",
    "settings.bufferMode": "Modo del buffer",
    "settings.bufferModeHelpAlways":
      "Graba siempre el escritorio, haya o no un juego en primer plano.",
    "settings.bufferModeHelpAuto":
      "El buffer arranca al detectar un juego y se detiene al salir, tras unos segundos de margen.",
    "settings.bufferModeHelpManual":
      "Tú controlas el buffer con la bandeja, el botón superior o Super + Alt + F10.",
    "settings.detection": "Detección de ventanas: {backend}",
    "settings.detectionWarning":
      ". Este escritorio no expone la ventana activa: el modo automático no se activará. Usa «Todo el escritorio» o instala kdotool (KDE) / una extensión de GNOME.",
    "settings.always": "Todo el escritorio",
    "settings.auto": "Automático",
    "settings.manual": "Manual",
    "settings.capture": "Captura",
    "settings.monitor": "Monitor",
    "settings.monitorHelp":
      "El portal solo comparte las pantallas que elijas en su diálogo. Si no aparece la que quieres, pulsa «Volver a elegir pantalla».",
    "settings.monitorAuto": "Automático",
    "settings.monitorAutoHint": "El monitor en uso",
    "settings.monitorShared": "compartido",
    "settings.monitorPrimary": "principal",
    "settings.monitorMissing": "no detectado ahora",
    "settings.resolution": "Resolución",
    "settings.native": "Nativa",
    "settings.fps": "Fotogramas",
    "settings.recommended": "Recomendado",
    "settings.audio": "Audio",
    "settings.audioHelp":
      "Los presets activan dispositivos; abajo puedes ajustar cada uno por separado.",
    "settings.audioDesktop": "Escritorio",
    "settings.audioDesktopHint": "Audio del sistema",
    "settings.audioBoth": "Escritorio + micrófono",
    "settings.audioBothHint": "Recomendado",
    "settings.audioMic": "Micrófono",
    "settings.audioMicHint": "Solo tu voz",
    "settings.audioNone": "Sin audio",
    "settings.audioNoneHint": "Solo vídeo",
    "settings.audioCustom": "Personalizado",
    "settings.audioCustomHint": "Dispositivos y niveles a mano",
    "settings.devices": "Dispositivos y sensibilidad",
    "settings.noDevices": "No se detectaron dispositivos de audio.",
    "settings.devicesHelp":
      "«Sonido del sistema» es lo que suena por tus auriculares o altavoces, y «Micrófono» es tu voz. El volumen general del sistema no cambia el clip, pero el volumen propio de cada juego o app sí: si un juego suena bajo en el clip, súbelo dentro del juego o sube su ganancia aquí. «Probar» mide 2 s para comprobar que hay señal.",
    "settings.systemAudio": "Sonido del sistema",
    "settings.microphone": "Micrófono",
    "settings.stateRunning": "activo",
    "settings.stateIdle": "en espera",
    "settings.stateSuspended": "inactivo",
    "settings.stateMissing": "no disponible",
    "settings.gainAria": "Ganancia de {label}",
    "settings.test": "Probar",
    "settings.testing": "Midiendo…",
    "settings.noSignal": "Sin señal",
    "settings.peak": "Pico {db} dBFS",
    "settings.bitrate": "Bitrate (kbps)",
    "settings.buffer": "Buffer (segundos)",
    "settings.storage": "Almacenamiento del buffer",
    "settings.ram": "Memoria",
    "settings.ramHint": "Rápido, se pierde al cerrar",
    "settings.disk": "Disco",
    "settings.diskHint": "Sobrevive a reinicios",
    "settings.cursor": "Cursor",
    "settings.yes": "Sí",
    "settings.yesHint": "Se ve el puntero",
    "settings.no": "No",
    "settings.noHint": "Grabación limpia",
    "settings.hotkeys": "Atajos (texto de referencia)",
    "settings.hotkeyClipAria": "Atajo de clip",
    "settings.hotkeyRecordAria": "Atajo de grabación",
    "settings.hotkeyBufferAria": "Atajo de buffer",
    "settings.hotkeysHelp":
      "En Hyprland los atajos reales se definen en hypr-user.lua; aquí solo se documentan.",
    "settings.save": "Guardar cambios",
    "settings.resetCapture": "Volver a elegir pantalla",
    "settings.library": "Biblioteca y rutas",
    "settings.maxGb": "Límite de espacio (GB)",
    "settings.maxGbHelp":
      "0 = sin límite. Al guardar un clip se borran los más antiguos (nunca los favoritos).",
    "settings.keepDays": "Conservar (días)",
    "settings.keepDaysHelp": "0 = para siempre.",
    "settings.folder": "Carpeta",
    "settings.config": "Configuración",
    "settings.engineLog": "Log del motor",
    "settings.sharing": "Compartir",
    "settings.engine": "Motor",
    "settings.openFolder": "Abrir carpeta",
    "settings.editConfig": "Editar config.toml",
    "settings.integration": "Integración",
    "settings.hotkeysRow": "Atajos",
    "settings.tray": "Bandeja",
    "settings.closeToTray": "Cerrar a la bandeja",
    "settings.notifications": "Notificaciones",
    "settings.activeMonitor": "Monitor activo",
    "settings.quit": "Salir de ClutchBox",
  },

  en: {
    "nav.home": "Home",
    "nav.library": "Library",
    "nav.community": "Medal.tv",
    "nav.settings": "Settings",
    "common.desktop": "Desktop",
    "status.connecting": "Connecting…",
    "status.bufferOn": "Buffer active",
    "status.bufferOff": "Buffer off",
    "status.engineMissing": "Engine not found",

    "topbar.bufferToggle": "Turn the buffer on or off",
    "topbar.buffer": "Buffer",
    "topbar.saveClip": "Save clip",

    "page.home.title": "Home",
    "page.home.sub": "Your replay buffer, ready to save.",
    "page.library.title": "Library",
    "page.library.sub": "All your clips, sessions and edits.",
    "page.community.title": "Medal.tv",
    "page.community.sub": "External Medal.tv service; ClutchBox does not upload clips.",
    "page.settings.title": "Settings",
    "page.settings.sub": "Capture, paths and desktop integration.",

    "home.eyebrow": "Replay buffer",
    "home.titleLoading": "Loading status…",
    "home.copyLoading":
      "ClutchBox keeps the last 60 seconds in memory so you never lose a play.",
    "home.record": "Record session",
    "home.saveClip": "Save clip",
    "home.recent": "Recent",
    "home.viewLibrary": "View library →",
    "home.capturing": "Capturing",
    "home.recording": "Recording",
    "home.recordingEyebrow": "Recording in progress",
    "home.recordingTitle": "Recording session",
    "home.recordingTitleGame": "Recording · {game}",
    "home.recordingCopy":
      "The full session will be saved to Recordings. Press “Stop session” when you are done.",
    "home.stopRecording": "Stop session",
    "home.readyEyebrow": "Replay buffer",
    "home.readyTitle": "Your buffer is ready",
    "home.readyCopyDisk":
      "The last {seconds} seconds are on disk. Save a clip with the button or Super + Alt + F8.",
    "home.readyCopyMemory":
      "The last {seconds} seconds are in memory. Save a clip with the button or Super + Alt + F8.",
    "home.offEyebrow": "Buffer disabled",
    "home.offTitle": "Turn on the buffer to get started",
    "home.offCopy":
      "Without the buffer you cannot capture a past play. Turn it on and ClutchBox will start recording in the background.",
    "home.bufferOff": "Buffer off",
    "home.statsClips": "Clips",
    "home.statsSpace": "Space",
    "home.statsDuration": "Total duration",

    "library.searchPlaceholder": "Search by game or file…",
    "library.filterAria": "Filter by type",
    "library.filterAll": "All",
    "library.filterClips": "Clips",
    "library.filterSessions": "Sessions",
    "library.filterEdits": "Edits",
    "library.filterFavorites": "Favorites",
    "library.rescan": "Rescan",
    "library.rescanning": "Scanning…",
    "library.empty": "No clips yet. Press “Save clip” or use Super + Alt + F8.",

    "kind.clip": "Clip",
    "kind.recording": "Session",
    "kind.edit": "Edit",

    "clip.thumbAlt": "Thumbnail",
    "clip.favAdd": "Add to favorites",
    "clip.favRemove": "Remove from favorites",
    "clip.play": "Play",
    "clip.trim": "Trim",
    "clip.share": "Share",
    "clip.rename": "Rename",
    "clip.delete": "Delete",

    "toast.clipSaved": "Clip saved: {duration} · {size}",
    "toast.recordingWithGame": "Recording: {game}",
    "toast.recording": "Recording",
    "toast.sessionSaved": "Session saved: {duration}",
    "toast.waiting": "Waiting…",
    "toast.saving": "Saving…",
    "toast.deleting": "Deleting…",
    "toast.uploading": "Uploading…",
    "toast.trimming": "Trimming…",
    "toast.favAdded": "Added to favorites.",
    "toast.favRemoved": "Removed from favorites.",
    "toast.nameUpdated": "Name updated.",
    "toast.trashed": "Clip moved to the trash.",
    "toast.deleted": "Clip permanently deleted.",
    "toast.linkCopied": "Link copied to the clipboard.",
    "toast.copyFailed": "Could not copy the link.",
    "toast.needClip": "Save a clip before sharing it.",
    "toast.tauriRequired":
      "This interface must run inside the Tauri app (cargo run -p clutchbox-ui).",
    "toast.bufferMode": "Buffer mode: {mode}",
    "toast.settingsSaved":
      "Settings saved. The engine restarts if the change requires it.",
    "toast.settingsSavedPicker":
      "Settings saved. Choose the screen in the system dialog.",
    "toast.permissionReset":
      "Permission forgotten: choose the screen again in the system dialog.",
    "toast.previewFailed":
      "Could not load the preview; you can still trim by seconds.",
    "toast.cannotPlay": "The browser cannot play this video.",
    "toast.trimRange": "The end must be greater than the start.",
    "toast.trimReady": "Edit ready: {duration}",

    "rename.title": "Rename clip",
    "rename.label": "Display name",
    "rename.help":
      "Only the title in ClutchBox changes. The file keeps its original name.",
    "rename.cancel": "Cancel",
    "rename.go": "Save name",

    "delete.title": "Delete clip",
    "delete.favorite":
      "It is marked as a favorite: automatic limits would not delete it.",
    "delete.how": "How to delete it",
    "delete.trash": "Trash",
    "delete.trashHint": "Can be recovered",
    "delete.permanent": "Permanent",
    "delete.permanentHint": "Cannot be undone",
    "delete.cancel": "Cancel",
    "delete.go": "Delete",

    "trim.title": "Trim clip",
    "trim.playTitle": "Play the selection",
    "trim.timelineAria": "Timeline",
    "trim.startAria": "Selection start",
    "trim.endAria": "Selection end",
    "trim.selection": "Selection {start} – {end} ({length})",
    "trim.startLabel": "Start (s)",
    "trim.endLabel": "End (s)",
    "trim.precise": "Exact cut (re-encodes; a bit slower)",
    "trim.cancel": "Cancel",
    "trim.go": "Trim selection",
    "trim.previewError": "Could not generate the preview: {error}",
    "trim.previewLoad": "Could not load the preview",
    "trim.previewDetail": "Could not load the preview ({detail})",
    "trim.code": "code {code}",
    "trim.noDetails": "no details",
    "trim.tauri": "This interface must run inside the Tauri app.",

    "share.title": "Share clip",
    "share.service": "Service",
    "share.catboxHint": "permanent",
    "share.litterboxHint": "temporary 1–72 h",
    "share.zeroHint": "temporary · may be down",
    "share.expiry": "Expiry",
    "share.copy": "Copy",
    "share.open": "Open",
    "share.expires": "expires in {hours} h",
    "share.importNote":
      "To publish it on ClutchBox, import the MP4 into the official Windows app.",
    "share.close": "Close",
    "share.go": "Create link",

    "community.title": "Medal.tv (external service)",
    "community.body":
      "ClutchBox is not integrated with Medal.tv. This button opens the Medal.tv website in a separate window to see your profile, trending clips and the community. The window uses a persistent profile: you only need to sign in once.",
    "community.open": "Open Medal.tv",
    "community.share": "Share a clip",
    "community.fineprint":
      "Uploading clips from Linux is not available through the API. Create the public link here and upload it from Medal.tv in your browser or its app.",

    "settings.languageTitle": "Language",
    "settings.languageHelp":
      "Choose the app language. It is saved in config.toml (ui.language) and applies instantly, including the tray and notifications.",
    "settings.bufferMode": "Buffer mode",
    "settings.bufferModeHelpAlways":
      "Always records the desktop, whether or not a game is in the foreground.",
    "settings.bufferModeHelpAuto":
      "The buffer starts when a game is detected and stops after it exits, with a few seconds of grace.",
    "settings.bufferModeHelpManual":
      "You control the buffer with the tray, the top button or Super + Alt + F10.",
    "settings.detection": "Window detection: {backend}",
    "settings.detectionWarning":
      ". This desktop does not expose the active window: automatic mode will not trigger. Use “Whole desktop” or install kdotool (KDE) / a GNOME extension.",
    "settings.always": "Whole desktop",
    "settings.auto": "Automatic",
    "settings.manual": "Manual",
    "settings.capture": "Capture",
    "settings.monitor": "Monitor",
    "settings.monitorHelp":
      "The portal only shares the screens you choose in its dialog. If yours does not appear, press “Choose screen again”.",
    "settings.monitorAuto": "Automatic",
    "settings.monitorAutoHint": "The monitor in use",
    "settings.monitorShared": "shared",
    "settings.monitorPrimary": "primary",
    "settings.monitorMissing": "not detected right now",
    "settings.resolution": "Resolution",
    "settings.native": "Native",
    "settings.fps": "Frames",
    "settings.recommended": "Recommended",
    "settings.audio": "Audio",
    "settings.audioHelp":
      "Presets enable devices; below you can adjust each one separately.",
    "settings.audioDesktop": "Desktop",
    "settings.audioDesktopHint": "System audio",
    "settings.audioBoth": "Desktop + microphone",
    "settings.audioBothHint": "Recommended",
    "settings.audioMic": "Microphone",
    "settings.audioMicHint": "Your voice only",
    "settings.audioNone": "No audio",
    "settings.audioNoneHint": "Video only",
    "settings.audioCustom": "Custom",
    "settings.audioCustomHint": "Devices and levels by hand",
    "settings.devices": "Devices and levels",
    "settings.noDevices": "No audio devices were detected.",
    "settings.devicesHelp":
      "“System audio” is what plays through your headphones or speakers, and “Microphone” is your voice. The overall system volume does not change the clip, but each game's or app's own volume does: if a game sounds low in the clip, turn it up in the game or raise its gain here. “Test” measures 2 s to check for signal.",
    "settings.systemAudio": "System audio",
    "settings.microphone": "Microphone",
    "settings.stateRunning": "active",
    "settings.stateIdle": "idle",
    "settings.stateSuspended": "inactive",
    "settings.stateMissing": "unavailable",
    "settings.gainAria": "Gain of {label}",
    "settings.test": "Test",
    "settings.testing": "Measuring…",
    "settings.noSignal": "No signal",
    "settings.peak": "Peak {db} dBFS",
    "settings.bitrate": "Bitrate (kbps)",
    "settings.buffer": "Buffer (seconds)",
    "settings.storage": "Buffer storage",
    "settings.ram": "Memory",
    "settings.ramHint": "Fast, lost when closing",
    "settings.disk": "Disk",
    "settings.diskHint": "Survives restarts",
    "settings.cursor": "Cursor",
    "settings.yes": "Yes",
    "settings.yesHint": "The pointer is visible",
    "settings.no": "No",
    "settings.noHint": "Clean recording",
    "settings.hotkeys": "Hotkeys (reference text)",
    "settings.hotkeyClipAria": "Clip hotkey",
    "settings.hotkeyRecordAria": "Recording hotkey",
    "settings.hotkeyBufferAria": "Buffer hotkey",
    "settings.hotkeysHelp":
      "On Hyprland the real hotkeys are defined in hypr-user.lua; here they are only documented.",
    "settings.save": "Save changes",
    "settings.resetCapture": "Choose screen again",
    "settings.library": "Library and paths",
    "settings.maxGb": "Space limit (GB)",
    "settings.maxGbHelp":
      "0 = no limit. When saving a clip, the oldest ones are deleted (never favorites).",
    "settings.keepDays": "Keep (days)",
    "settings.keepDaysHelp": "0 = forever.",
    "settings.folder": "Folder",
    "settings.config": "Configuration",
    "settings.engineLog": "Engine log",
    "settings.sharing": "Sharing",
    "settings.engine": "Engine",
    "settings.openFolder": "Open folder",
    "settings.editConfig": "Edit config.toml",
    "settings.integration": "Integration",
    "settings.hotkeysRow": "Hotkeys",
    "settings.tray": "Tray",
    "settings.closeToTray": "Close to tray",
    "settings.notifications": "Notifications",
    "settings.activeMonitor": "Active monitor",
    "settings.quit": "Quit ClutchBox",
  },

  ru: {
    "nav.home": "Главная",
    "nav.library": "Библиотека",
    "nav.community": "Medal.tv",
    "nav.settings": "Настройки",
    "common.desktop": "Рабочий стол",
    "status.connecting": "Подключение…",
    "status.bufferOn": "Буфер активен",
    "status.bufferOff": "Буфер выключен",
    "status.engineMissing": "Движок не найден",

    "topbar.bufferToggle": "Включить или выключить буфер",
    "topbar.buffer": "Буфер",
    "topbar.saveClip": "Сохранить клип",

    "page.home.title": "Главная",
    "page.home.sub": "Буфер повтора готов к сохранению.",
    "page.library.title": "Библиотека",
    "page.library.sub": "Все ваши клипы, сессии и обрезки.",
    "page.community.title": "Medal.tv",
    "page.community.sub": "Внешний сервис Medal.tv; ClutchBox не загружает клипы.",
    "page.settings.title": "Настройки",
    "page.settings.sub": "Захват, пути и интеграция с рабочим столом.",

    "home.eyebrow": "Буфер повтора",
    "home.titleLoading": "Загрузка состояния…",
    "home.copyLoading":
      "ClutchBox хранит последние 60 секунд в памяти, чтобы вы не упустили лучший момент.",
    "home.record": "Записать сессию",
    "home.saveClip": "Сохранить клип",
    "home.recent": "Недавние",
    "home.viewLibrary": "Открыть библиотеку →",
    "home.capturing": "Запись",
    "home.recording": "Идёт запись",
    "home.recordingEyebrow": "Идёт запись",
    "home.recordingTitle": "Запись сессии",
    "home.recordingTitleGame": "Запись · {game}",
    "home.recordingCopy":
      "Сессия будет сохранена целиком в «Записях». Нажмите «Остановить сессию», когда закончите.",
    "home.stopRecording": "Остановить сессию",
    "home.readyEyebrow": "Буфер повтора",
    "home.readyTitle": "Буфер готов",
    "home.readyCopyDisk":
      "Последние {seconds} секунд хранятся на диске. Сохраните клип кнопкой или сочетанием Super + Alt + F8.",
    "home.readyCopyMemory":
      "Последние {seconds} секунд хранятся в памяти. Сохраните клип кнопкой или сочетанием Super + Alt + F8.",
    "home.offEyebrow": "Буфер выключен",
    "home.offTitle": "Включите буфер, чтобы начать",
    "home.offCopy":
      "Без буфера нельзя сохранить прошедший момент. Включите его, и ClutchBox начнёт запись в фоне.",
    "home.bufferOff": "Буфер выключен",
    "home.statsClips": "Клипы",
    "home.statsSpace": "Место",
    "home.statsDuration": "Общая длительность",

    "library.searchPlaceholder": "Поиск по игре или файлу…",
    "library.filterAria": "Фильтр по типу",
    "library.filterAll": "Все",
    "library.filterClips": "Клипы",
    "library.filterSessions": "Сессии",
    "library.filterEdits": "Обрезки",
    "library.filterFavorites": "Избранное",
    "library.rescan": "Пересканировать",
    "library.rescanning": "Сканирование…",
    "library.empty":
      "Клипов пока нет. Нажмите «Сохранить клип» или используйте Super + Alt + F8.",

    "kind.clip": "Клип",
    "kind.recording": "Сессия",
    "kind.edit": "Обрезка",

    "clip.thumbAlt": "Миниатюра",
    "clip.favAdd": "Добавить в избранное",
    "clip.favRemove": "Убрать из избранного",
    "clip.play": "Открыть",
    "clip.trim": "Обрезать",
    "clip.share": "Поделиться",
    "clip.rename": "Переименовать",
    "clip.delete": "Удалить",

    "toast.clipSaved": "Клип сохранён: {duration} · {size}",
    "toast.recordingWithGame": "Запись: {game}",
    "toast.recording": "Запись",
    "toast.sessionSaved": "Сессия сохранена: {duration}",
    "toast.waiting": "Ожидание…",
    "toast.saving": "Сохранение…",
    "toast.deleting": "Удаление…",
    "toast.uploading": "Загрузка…",
    "toast.trimming": "Обрезка…",
    "toast.favAdded": "Добавлено в избранное.",
    "toast.favRemoved": "Убрано из избранного.",
    "toast.nameUpdated": "Название обновлено.",
    "toast.trashed": "Клип перемещён в корзину.",
    "toast.deleted": "Клип удалён навсегда.",
    "toast.linkCopied": "Ссылка скопирована в буфер обмена.",
    "toast.copyFailed": "Не удалось скопировать ссылку.",
    "toast.needClip": "Сохраните клип, прежде чем делиться им.",
    "toast.tauriRequired":
      "Этот интерфейс должен работать внутри приложения Tauri (cargo run -p clutchbox-ui).",
    "toast.bufferMode": "Режим буфера: {mode}",
    "toast.settingsSaved":
      "Настройки сохранены. Движок перезапустится, если это необходимо.",
    "toast.settingsSavedPicker":
      "Настройки сохранены. Выберите экран в системном окне.",
    "toast.permissionReset":
      "Разрешение сброшено: выберите экран заново в системном окне.",
    "toast.previewFailed":
      "Не удалось загрузить предпросмотр; можно обрезать по секундам.",
    "toast.cannotPlay": "Браузер не может воспроизвести это видео.",
    "toast.trimRange": "Конец должен быть больше начала.",
    "toast.trimReady": "Обрезка готова: {duration}",

    "rename.title": "Переименовать клип",
    "rename.label": "Отображаемое название",
    "rename.help":
      "Меняется только название в ClutchBox. Файл сохраняет исходное имя.",
    "rename.cancel": "Отмена",
    "rename.go": "Сохранить название",

    "delete.title": "Удалить клип",
    "delete.favorite":
      "Он в избранном: автоматические лимиты его не удалят.",
    "delete.how": "Как удалить",
    "delete.trash": "Корзина",
    "delete.trashHint": "Можно восстановить",
    "delete.permanent": "Навсегда",
    "delete.permanentHint": "Нельзя отменить",
    "delete.cancel": "Отмена",
    "delete.go": "Удалить",

    "trim.title": "Обрезать клип",
    "trim.playTitle": "Воспроизвести выделение",
    "trim.timelineAria": "Шкала времени",
    "trim.startAria": "Начало выделения",
    "trim.endAria": "Конец выделения",
    "trim.selection": "Выделение {start} – {end} ({length})",
    "trim.startLabel": "Начало (с)",
    "trim.endLabel": "Конец (с)",
    "trim.precise": "Точная обрезка (перекодирование; немного медленнее)",
    "trim.cancel": "Отмена",
    "trim.go": "Обрезать выделение",
    "trim.previewError": "Не удалось создать предпросмотр: {error}",
    "trim.previewLoad": "Не удалось загрузить предпросмотр",
    "trim.previewDetail": "Не удалось загрузить предпросмотр ({detail})",
    "trim.code": "код {code}",
    "trim.noDetails": "без подробностей",
    "trim.tauri": "Этот интерфейс должен работать внутри приложения Tauri.",

    "share.title": "Поделиться клипом",
    "share.service": "Сервис",
    "share.catboxHint": "постоянно",
    "share.litterboxHint": "временно 1–72 ч",
    "share.zeroHint": "временно · может не работать",
    "share.expiry": "Срок хранения",
    "share.copy": "Копировать",
    "share.open": "Открыть",
    "share.expires": "истекает через {hours} ч",
    "share.importNote":
      "Чтобы опубликовать в ClutchBox, импортируйте MP4 в официальное приложение для Windows.",
    "share.close": "Закрыть",
    "share.go": "Создать ссылку",

    "community.title": "Medal.tv (внешний сервис)",
    "community.body":
      "ClutchBox не интегрирован с Medal.tv. Кнопка открывает сайт Medal.tv в отдельном окне, чтобы видеть профиль, тренды и клипы сообщества. Окно использует постоянный профиль: войти нужно только один раз.",
    "community.open": "Открыть Medal.tv",
    "community.share": "Поделиться клипом",
    "community.fineprint":
      "Загрузка клипов из Linux недоступна через API. Создайте публичную ссылку здесь и загрузите её через Medal.tv в браузере или в его приложении.",

    "settings.languageTitle": "Язык",
    "settings.languageHelp":
      "Выберите язык приложения. Он сохраняется в config.toml (ui.language) и применяется сразу, включая трей и уведомления.",
    "settings.bufferMode": "Режим буфера",
    "settings.bufferModeHelpAlways":
      "Всегда записывает рабочий стол, есть ли игра на переднем плане или нет.",
    "settings.bufferModeHelpAuto":
      "Буфер запускается при обнаружении игры и останавливается после выхода из неё с небольшим запасом.",
    "settings.bufferModeHelpManual":
      "Вы управляете буфером через трей, верхнюю кнопку или Super + Alt + F10.",
    "settings.detection": "Определение окон: {backend}",
    "settings.detectionWarning":
      ". Этот рабочий стол не сообщает активное окно: автоматический режим не сработает. Используйте «Весь рабочий стол» или установите kdotool (KDE) / расширение GNOME.",
    "settings.always": "Весь рабочий стол",
    "settings.auto": "Автоматически",
    "settings.manual": "Вручную",
    "settings.capture": "Захват",
    "settings.monitor": "Монитор",
    "settings.monitorHelp":
      "Портал делится только теми экранами, которые вы выбрали в его окне. Если нужного нет, нажмите «Выбрать экран заново».",
    "settings.monitorAuto": "Автоматически",
    "settings.monitorAutoHint": "Используемый монитор",
    "settings.monitorShared": "общий",
    "settings.monitorPrimary": "основной",
    "settings.monitorMissing": "сейчас не обнаружен",
    "settings.resolution": "Разрешение",
    "settings.native": "Нативная",
    "settings.fps": "Кадры",
    "settings.recommended": "Рекомендуется",
    "settings.audio": "Звук",
    "settings.audioHelp":
      "Пресеты включают устройства; ниже можно настроить каждое отдельно.",
    "settings.audioDesktop": "Рабочий стол",
    "settings.audioDesktopHint": "Системный звук",
    "settings.audioBoth": "Рабочий стол + микрофон",
    "settings.audioBothHint": "Рекомендуется",
    "settings.audioMic": "Микрофон",
    "settings.audioMicHint": "Только ваш голос",
    "settings.audioNone": "Без звука",
    "settings.audioNoneHint": "Только видео",
    "settings.audioCustom": "Настроить вручную",
    "settings.audioCustomHint": "Устройства и уровни вручную",
    "settings.devices": "Устройства и уровни",
    "settings.noDevices": "Аудиоустройства не обнаружены.",
    "settings.devicesHelp":
      "«Звук системы» — это то, что играет в наушниках или колонках, а «Микрофон» — ваш голос. Общая громкость системы не влияет на клип, а громкость каждого приложения — влияет: если игра звучит тихо в клипе, увеличьте её в игре или поднимите усиление здесь. «Проверить» измеряет 2 с, чтобы убедиться, что сигнал есть.",
    "settings.systemAudio": "Звук системы",
    "settings.microphone": "Микрофон",
    "settings.stateRunning": "активен",
    "settings.stateIdle": "ожидает",
    "settings.stateSuspended": "неактивен",
    "settings.stateMissing": "недоступен",
    "settings.gainAria": "Усиление {label}",
    "settings.test": "Проверить",
    "settings.testing": "Измерение…",
    "settings.noSignal": "Нет сигнала",
    "settings.peak": "Пик {db} dBFS",
    "settings.bitrate": "Битрейт (кбит/с)",
    "settings.buffer": "Буфер (секунды)",
    "settings.storage": "Хранилище буфера",
    "settings.ram": "Память",
    "settings.ramHint": "Быстро, теряется при закрытии",
    "settings.disk": "Диск",
    "settings.diskHint": "Сохраняется после перезапуска",
    "settings.cursor": "Курсор",
    "settings.yes": "Да",
    "settings.yesHint": "Курсор виден",
    "settings.no": "Нет",
    "settings.noHint": "Чистая запись",
    "settings.hotkeys": "Горячие клавиши (справочно)",
    "settings.hotkeyClipAria": "Клавиша клипа",
    "settings.hotkeyRecordAria": "Клавиша записи",
    "settings.hotkeyBufferAria": "Клавиша буфера",
    "settings.hotkeysHelp":
      "В Hyprland настоящие горячие клавиши задаются в hypr-user.lua; здесь они только для справки.",
    "settings.save": "Сохранить изменения",
    "settings.resetCapture": "Выбрать экран заново",
    "settings.library": "Библиотека и пути",
    "settings.maxGb": "Лимит места (ГБ)",
    "settings.maxGbHelp":
      "0 = без ограничений. При сохранении клипа старые удаляются (кроме избранных).",
    "settings.keepDays": "Хранить (дней)",
    "settings.keepDaysHelp": "0 = навсегда.",
    "settings.folder": "Папка",
    "settings.config": "Конфигурация",
    "settings.engineLog": "Журнал движка",
    "settings.sharing": "Публикация",
    "settings.engine": "Движок",
    "settings.openFolder": "Открыть папку",
    "settings.editConfig": "Изменить config.toml",
    "settings.integration": "Интеграция",
    "settings.hotkeysRow": "Горячие клавиши",
    "settings.tray": "Трей",
    "settings.closeToTray": "Сворачивать в трей",
    "settings.notifications": "Уведомления",
    "settings.activeMonitor": "Активный монитор",
    "settings.quit": "Выйти из ClutchBox",
  },
};

let currentLanguage = "es";

function setLanguage(code) {
  currentLanguage = LANGS.includes(code) ? code : "es";
  document.documentElement.lang = currentLanguage;
}

function isSupportedLanguage(code) {
  return LANGS.includes(code);
}

function dateLocale() {
  return DATE_LOCALES[currentLanguage] || DATE_LOCALES.es;
}

function t(key, vars) {
  const table = I18N[currentLanguage] || I18N.es;
  let text = table[key] ?? I18N.es[key] ?? key;
  if (vars) {
    for (const [name, value] of Object.entries(vars)) {
      text = text.split(`{${name}}`).join(String(value));
    }
  }
  return text;
}

function applyStaticTranslations(root = document) {
  root.querySelectorAll("[data-i18n]").forEach((node) => {
    node.textContent = t(node.dataset.i18n);
  });
  root.querySelectorAll("[data-i18n-placeholder]").forEach((node) => {
    node.placeholder = t(node.dataset.i18nPlaceholder);
  });
  root.querySelectorAll("[data-i18n-title]").forEach((node) => {
    node.title = t(node.dataset.i18nTitle);
  });
  root.querySelectorAll("[data-i18n-aria-label]").forEach((node) => {
    node.setAttribute("aria-label", t(node.dataset.i18nAriaLabel));
  });
}
