# Compilar AClicker

Necesitas Windows 10 u 11 de 64 bits.

1. Instala [Rust](https://rustup.rs) y, cuando lo pida, las herramientas de compilación de C++ de Visual Studio.
2. Descarga el código y compila:

   ```powershell
   git clone https://github.com/alexcorrea2001-Lemon/AClicker.git
   cd AClicker
   cargo build --release
   ```

3. El programa queda en `target\release\aclicker.exe`. Lleva todo incluido y funciona en equipos sin Rust.

La versión exacta de Rust está en `rust-toolchain.toml` y se instala sola. `Cargo.lock` fija las dependencias.

## Pruebas

```powershell
cargo test
```

Mueven el ratón y registran atajos durante unos segundos: cierra AClicker y no uses el equipo mientras tanto.

Para medir el consumo:

```powershell
./scripts/medir.ps1 -Exe target/release/aclicker.exe
```

## Organización del código

| Carpeta | Contenido |
|---|---|
| `src/clicker` | Cálculo de tiempos y motor de clics |
| `src/input` | Ratón y atajos globales |
| `src/controller.rs` | Une configuración, atajos y motor |
| `src/config.rs` | Preferencias y archivo de configuración |
| `src/ui` | Ventana |
| `vendor/egui_software_backend` | Copia corregida de la biblioteca de dibujo ([cambios](../vendor/egui_software_backend/CAMBIOS.md)) |

## Publicar una versión

1. Cambia `version` en `Cargo.toml` y anota los cambios en un apartado con ese número en `CHANGELOG.md`.
   Si han cambiado las dependencias, ejecuta `python scripts/licencias.py`.
2. Con el cambio ya en `main`, abre **Actions**, **Publicar versión**, y pulsa **Run workflow**.

GitHub Actions compila, prueba, crea la etiqueta y publica `AClicker.exe` con su SHA-256. Las versiones `0.x` salen como preliminares.
