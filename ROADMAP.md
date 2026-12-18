# AXIS Browser - Roadmap Técnico

## Principios Guía

1. **Entregas incrementales**: Cada fase produce un binario funcional
2. **Calidad sobre velocidad**: Sin debt técnico en Phase 1
3. **Modularidad real**: Crates intercambiables, testeables aisladamente
4. **Documentación viva**: ARCHITECTURE.md y ROADMAP.md actualizados con cada fase

---

## Phase 0: Foundation (Semana 1-2) ✅ *Setup inicial*

### Objetivos
- [x] Workspace Cargo configurado
- [x] Dependencias base resueltas
- [x] CI/CD básico (GitHub Actions)
- [x] Estructura de directorios creada
- [x] Logging + Config scaffolding

### Entregables
- `cargo build --workspace` compila sin errores
- `cargo test --workspace` pasa (tests vacíos)
- `cargo doc --workspace --no-deps` genera docs

---

## Phase 1: Minimum Viable Browser (Semana 3-6) 🎯 *ACTUAL*

### Objetivo
**Ventana nativa + Servo WebView cargando y renderizando una URL**

### Hitos

#### 1.1 Ventana Nativa (winit + egui)
- [ ] Crate `axis-platform`: Window trait + implementación winit
- [ ] Crate `axis-ui`: App loop egui + winit event loop
- [ ] Ventana redimensionable, título, icono
- [ ] Manejo básico de teclado/ratón (close, minimize)

#### 1.2 Integración Servo WebView
- [ ] Crate `axis-servo`: Wrapper `ServoWebView`
- [ ] Inicialización Servo (embedder, preferencias)
- [ ] `WebView::new()` → handle nativo (HWND/NSView/GTK)
- [ ] Integración en loop de eventos winit (resize, paint)

#### 1.3 Carga de URL
- [ ] Crate `axis-core`: `NavigationController` + `Tab`
- [ ] Address bar en `axis-ui` (egui)
- [ ] `WebView::navigate(url: &str)`
- [ ] Callbacks: `on_load_start`, `on_load_end`, `on_title_change`

#### 1.4 Renderizado Básico
- [ ] Paint callback → egui texture → render en UI
- [ ] Scroll básico (wheel, drag)
- [ ] Zoom (Ctrl+/-, Ctrl+0)
- [ ] Favicon placeholder

### Criterios de Aceptación Phase 1
```bash
# Ejecutar
cargo run --bin axis-browser

# Debe:
# 1. Abrir ventana 1280x720
# 2. Mostrar address bar funcional
# 3. Cargar https://example.com al escribir Enter
# 4. Renderizar HTML/CSS básico
# 5. Mostrar título de página en tab/barra
# 6. Permitir back/forward si hay historial
# 7. Cerrar limpiamente (sin leaks)
```

### Dependencias Phase 1 (Cargo.toml workspace)

```toml
[workspace.dependencies]
# Core
tokio = { version = "1.40", features = ["full", "tracing"] }
thiserror = "1.0"
anyhow = "1.0"
tracing = { version = "0.1", features = ["std"] }
tracing-subscriber = { version = "0.3", features = ["env-filter", "fmt"] }
figment = { version = "0.10", features = ["toml", "serde"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"

# Platform / Windowing
winit = { version = "0.30", features = ["serde"] }
raw-window-handle = "0.6"
raw-window-handle-has = "0.6"

# UI
egui = { version = "0.29", features = ["winit", "image", "persistence"] }
egui-winit = "0.29"
egui-extras = "0.29"  # para image loading

# Servo
servo-webview = { git = "https://github.com/servo/servo", rev = "..." }
# NOTA: servo-webview no está en crates.io, usar git dependency

# Utils
url = "2.5"
uuid = { version = "1.8", features = ["v4", "serde"] }
```

---

## Phase 2: Browser Chrome Completo (Semana 7-10)

### Objetivo
**Experiencia de navegador usable: pestañas, historial, descargas, preferencias**

### Features
- [ ] **Tab System**: Múltiples pestañas, drag-reorder, close, new tab page
- [ ] **Navigation Toolbar**: Back, Forward, Reload, Home, Address bar con autocomplete
- [ ] **History**: SQLite local, búsqueda, limpieza
- [ ] **Downloads**: Gestor descargas, progreso, abrir carpeta
- [ ] **Settings UI**: Tema, homepage, motor búsqueda, privacidad
- [ ] **Keyboard Shortcuts**: Ctrl+T, Ctrl+W, Ctrl+L, Ctrl+Tab, F11, etc.

### Tech Debt a Resolver
- [ ] Persistencia sesión (restore tabs on startup)
- [ ] Profile system (múltiples perfiles aislados)
- [ ] Auto-update check (GitHub releases)

---

## Phase 3: Web Platform Completeness (Semana 11-16)

### Objetivo
**Compatibilidad web real: JS, WASM, WebGL, WebRTC, PWA**

### Features
- [ ] **JavaScript**: Verificar ECMAScript 2024+, console.log → devtools
- [ ] **WebAssembly**: Streaming compilation, threads, SIMD
- [ ] **WebGL/WebGPU**: Canvas 3D, contexto GPU
- [ ] **WebRTC**: getUserMedia, RTCPeerConnection (media devices)
- [ ] **Service Workers**: Offline, push notifications, background sync
- [ ] **PWA**: Install prompt, manifest, shortcuts, file handling

### Testing
- [ ] Web Platform Tests (WPT) suite integration
- [ ] Benchmark: Speedometer 3, JetStream 2, MotionMark

---

## Phase 4: Developer Experience (Semana 17-20)

### Objetivo
**Herramientas para desarrolladores integradas**

### Features
- [ ] **DevTools Protocol**: Chrome DevTools Protocol (CDP) implementation
- [ ] **Inspector**: DOM tree, styles, computed, layout
- [ ] **Console**: JS errors, network logs, custom logs
- [ ] **Network**: Request/response, timing, WebSocket frames
- [ ] **Sources**: Debugger, breakpoints, call stack, sourcemaps
- [ ] **Performance**: Flame charts, memory profiling
- [ ] **Remote Debugging**: Puerto TCP para conectar VS Code / Chrome DevTools

---

## Phase 5: Privacy & Security Hardening (Semana 21-26)

### Objetivo
**Navegador enfocado en privacidad por defecto**

### Features
- [ ] **Tracker Blocking**: EasyList/EasyPrivacy, cosmetic filtering
- [ ] **Fingerprinting Protection**: Canvas, WebGL, AudioContext, Battery API
- [ ] **Cookie Management**: First-party isolate, third-party block, auto-clear
- [ ] **HTTPS-Only Mode**: Upgrade insecure, strict mode
- [ ] **DNS over HTTPS**: DoH resolver configurable
- [ ] **Hardened CSP**: Default restrictive, report-only mode
- [ ] **Site Permissions**: Granular (camera, mic, location, notifications, clipboard)

---

## Phase 6: Ecosystem & Extensibility (Semana 27-34)

### Objetivo
**Plataforma extensible sin comprometer seguridad**

### Features
- [ ] **Extension API**: Manifest V3 compatible (service workers, declarative net request)
- [ ] **Extension Store**: Signed extensions, auto-update, permissions review
- [ ] **Themes**: CSS variables, custom chrome, userChrome.css equivalent
- [ ] **User Scripts**: Tampermonkey-compatible API
- [ ] **Side Panel API**: Extensions en panel lateral
- [ ] **Command Palette**: Ctrl+K, actions extensibles

---

## Phase 7: Sync & Cloud (Semana 35-42)

### Objetivo
**Sincronización opcional, encriptada end-to-end**

### Features
- [ ] **Sync Engine**: Rust implementation, CRDT-based
- [ ] **Encryption**: Client-side, password-derived key (Argon2id)
- [ ] **Synced Data**: Bookmarks, history, passwords, tabs, settings, extensions
- [ ] **Self-Hosted**: Docker image para sync server propio
- [ ] **Account System**: Optional, WebAuthn/Passkeys, no email required

---

## Phase 8: AI Integration (Post-MVP, opcional)

### Solo si hay demanda real y recursos

- [ ] **Local LLM**: llama.cpp / ollama integration, on-device
- [ ] **Page Summarization**: Sidebar con resumen
- [ ] **Code Assistant**: En devtools, contexto de página
- [ ] **Privacy-First**: Zero telemetry, opt-in only, local-only option

---

## Métricas de Éxito por Fase

| Fase | Métrica Clave | Target |
|------|---------------|--------|
| 1 | Time to Interactive (blank → loaded) | < 2s |
| 1 | Memoria base (1 tab example.com) | < 200MB |
| 2 | Startup frío | < 1.5s |
| 3 | Speedometer 3 score | > 100 |
| 3 | WPT pass rate (core) | > 90% |
| 4 | DevTools latency (open) | < 200ms |
| 5 | Tracking protection (EFF Cover Your Tracks) | Strong |
| 6 | Extension API compat (MV3) | > 95% |
| 7 | Sync latency (local LAN) | < 500ms |

---

## Riesgos y Mitigación

| Riesgo | Probabilidad | Impacto | Mitigación |
|--------|--------------|---------|------------|
| Servo WebView API breaking changes | Alta | Alto | Pin commit, tests de integración CI, wrapper aislado |
| egui performance en 4K/High DPI | Media | Medio | Profiling temprano, considerar GPU backend (egui_wgpu) |
| Multi-platform (Linux/macOS/Windows) | Alta | Alto | CI en 3 OS, `axis-platform` abstraction estricta |
| Distribución binario (code signing, notarization) | Media | Alto | Empezar temprano, GitHub Actions + Apple Developer / Windows Cert |
| Servo no soporta feature X web standard | Media | Medio | Tracking upstream, fallback graceful, documentar gaps |

---

## Recursos Necesarios Phase 1

- **1-2 Rust developers** (Servo, winit, egui experience ideal)
- **CI**: GitHub Actions (ubuntu-latest, macos-latest, windows-latest)
- **Servo**: Compilar desde source o usar nightly builds
- **Testing**: Dispositivos físicos / VMs para 3 plataformas

---

## Decisiones Pendientes (Para Revisar en Phase 1 Review)

1. **egui vs GPU UI**: ¿Migrar a `egui_wgpu` / `vello` / `gpui` en Phase 2?
2. **SQLite vs sled vs redb**: Para history/bookmarks en Phase 2
3. **IPC Protocol**: ¿Usar `postage` / `tarpc` / custom para extensiones futuras?
4. **Package Format**: AppImage / Flatpak / .dmg / .msi / Homebrew / Scoop / AUR
5. **Telemetry**: ¿Opt-in anonymous usage stats? (Recomendación: NO en v1)

---

## Próxima Acción Inmediata

> **Crear la estructura del workspace Cargo e implementar Phase 1.1 (Ventana Nativa)**

Ver `ARCHITECTURE.md` para estructura de crates detallada.