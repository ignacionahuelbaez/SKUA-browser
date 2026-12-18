# SKUA Browser - Arquitectura Técnica

## Visión General

SKUA Browser es un navegador web open source construido en **Rust** usando **Servo** como motor de renderizado y **egui** para la UI inicial. El objetivo es crear un navegador moderno, seguro y performante con arquitectura modular.

---

## Stack Tecnológico

| Capa | Tecnología | Justificación |
|------|------------|---------------|
| Motor de renderizado | **Servo WebView** | Motor paralelo, seguro (Rust), estándares web modernos |
| UI Framework | **egui** | Immediate mode, nativo Rust, sin dependencias externas pesadas |
| Ventanas/Eventos | **winit** | Backend multiplataforma maduro, usado por Servo |
| Async Runtime | **tokio** | Estándar de facto en Rust, compatibilidad ecosistema |
| Configuración | **figment + serde** | Multi-source (archivo, env, CLI), tipado fuerte |
| Logging | **tracing + tracing-subscriber** | Structured logging, spans, integración tokio |

---

## Arquitectura de Alto Nivel (Cargo Workspace)

```
skua-browser/
├── Cargo.toml                 # Workspace root
├── ARCHITECTURE.md            # Este documento
├── ROADMAP.md                 # Roadmap por fases
├── crates/
│   ├── axis-core/             # Lógica central del navegador
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── browser.rs     # Browser instance, lifecycle
│   │   │   ├── tab.rs         # Tab management
│   │   │   ├── navigation.rs  # Navigation controller
│   │   │   └── config.rs      # Configuration system
│   │   └── Cargo.toml
│   ├── axis-servo/            # Integración con Servo WebView
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── webview.rs     # Wrapper Servo WebView
│   │   │   ├── embedder.rs    # ServoEmbedder implementation
│   │   │   └── ipc.rs         # IPC con proceso Servo
│   │   └── Cargo.toml
│   ├── axis-ui/               # Interfaz de usuario (egui)
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── app.rs         # Main egui app
│   │   │   ├── chrome.rs      # Browser chrome (address bar, tabs)
│   │   │   ├── window.rs      # Window management (winit)
│   │   │   └── theme.rs       # Temas y estilos
│   │   └── Cargo.toml
│   ├── axis-platform/         # Abstracciones de plataforma
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── window.rs      # Window traits
│   │   │   ├── clipboard.rs
│   │   │   ├── file_dialog.rs
│   │   │   └── [platform].rs  # Implementaciones por OS
│   │   └── Cargo.toml
│   └── axis-app/              # Binario principal
    │   ├── src/
    │   │   └── main.rs
    │   └── Cargo.toml
```

---

## Responsabilidades por Crate

### `axis-core` (Crate Central)
- **Browser**: Instancia principal, ciclo de vida, gestión de recursos
- **Tab**: Estado por pestaña (historial, scroll, zoom, favicon)
- **Navigation**: Controlador de navegación (back, forward, reload, load URL)
- **Config**: Sistema de configuración tipado (settings.toml, env vars, CLI)

### `axis-servo` (Integración Servo)
- **WebView**: Wrapper seguro sobre `servo_webview::WebView`
- **Embedder**: Implementa `servo::embedder_traits::Embedder` para eventos
- **IPC**: Comunicación con proceso de contenido Servo (si aplica)

### `axis-ui` (Interfaz egui + winit)
- **App**: Loop principal egui + winit, manejo de eventos
- **Chrome**: Barra de direcciones, pestañas, botones navegación
- **Window**: Creación/gestión ventanas nativas (winit)
- **Theme**: Sistema de temas (light/dark, personalizable)

### `axis-platform` (Abstracción OS)
- Traits para: Window, Clipboard, FileDialog, Notifications
- Implementaciones: Linux (GTK/Wayland/X11), macOS, Windows

### `axis-app` (Entry Point)
- Inicialización: logging, config, platform, servo
- Arranque: crea Browser, Window, UI loop

---

## Flujo de Datos - Carga de URL

```
User Input (Address Bar)
         │
         ▼
axis-ui: App → NavigationAction::LoadUrl(url)
         │
         ▼
axis-core: Browser::navigate(tab_id, url)
         │
         ▼
axis-core: Tab::load_url(url) → NavigationController
         │
         ▼
axis-servo: WebView::navigate(url)
         │
         ▼
Servo WebView: Carga → Parse → Layout → Paint
         │
         ▼
axis-servo: Embedder callbacks (title_change, load_complete, etc.)
         │
         ▼
axis-core: Tab state update (title, url, can_go_back/forward)
         │
         ▼
axis-ui: App state update → Re-render chrome
```

---

## Decisiones Técnicas Clave

### 1. **Cargo Workspace** - Modularidad y Compilación Paralela
- Cada crate compila independientemente
- Dependencias compartidas en `workspace.dependencies`
- Fácil testing y CI/CD por crate

### 2. **Servo WebView vs Servo Embedding API**
- **WebView**: API de alto nivel, proceso separado, más estable
- **Embedding**: Control fino, mismo proceso, más complejo
- **Decisión**: Empezar con `servo_webview` (WebView) por simplicidad y estabilidad

### 3. **egui vs Tauri/wry vs Druid vs Iced**
- **egui**: Immediate mode, zero-deps, Rust nativo, ideal para tools/debug
- **Tauri/wry**: WebView nativo del OS (WebKit/Edge), no Servo
- **Decisión**: egui para v1 (chrome del navegador), evaluar migración a GPU-driven UI después

### 4. **Proceso Único vs Multi-Proceso**
- Servo WebView ya usa multi-proceso interno (content process)
- axis-app = UI process (egui/winit)
- Comunicación via IPC de Servo WebView

### 5. **Configuración: figment + serde**
- Fuentes: `settings.toml`, `settings.local.toml`, env vars (`SKUA_*`), CLI args
- Hot-reload opcional en desarrollo

---

## Convenciones de Código

```rust
// Estructura de errores
use thiserror::Error;

#[derive(Error, Debug)]
pub enum AxisError {
    #[error("Servo initialization failed: {0}")]
    ServoInit(#[from] servo_webview::Error),
    #[error("Navigation failed: {0}")]
    Navigation(String),
    #[error("Configuration error: {0}")]
    Config(#[from] figment::Error),
}

// Async traits con async-trait
#[async_trait::async_trait]
pub trait NavigationController: Send + Sync {
    async fn navigate(&self, url: &str) -> Result<(), AxisError>;
    async fn go_back(&self) -> Result<(), AxisError>;
    async fn go_forward(&self) -> Result<(), AxisError>;
}

// Config con serde + figment
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(default)]
pub struct BrowserConfig {
    pub homepage: String,
    pub default_zoom: f32,
    pub enable_javascript: bool,
    pub user_agent: Option<String>,
}

impl Default for BrowserConfig {
    fn default() -> Self {
        Self {
            homepage: "https://duckduckgo.com".into(),
            default_zoom: 1.0,
            enable_javascript: true,
            user_agent: None,
        }
    }
}
```

---

## Testing Strategy

| Nivel | Herramienta | Qué testea |
|-------|-------------|------------|
| Unit | `cargo test` | Lógica pura: config, navigation, tab state |
| Integration | `cargo test --test` | Flujo completo: UI → Core → Servo |
| E2E | `cargo test --test e2e` | Carga real de páginas, screenshots |
| Fuzz | `cargo fuzz` | Parsers, URL handling, IPC messages |

---

## Métricas de Calidad (Phase 1)

- ✅ `cargo check` sin warnings
- ✅ `cargo clippy -D warnings`
- ✅ `cargo fmt --check`
- ✅ Cobertura ≥ 80% en `axis-core`
- ✅ Docs: `cargo doc --no-deps` pasa
- ✅ Compilación: < 3 min en CI (release)

---

## Próximos Pasos

Ver [ROADMAP.md](./ROADMAP.md) para el desglose por fases.