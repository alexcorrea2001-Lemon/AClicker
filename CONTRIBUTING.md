# Cómo contribuir

1. Abre una incidencia para contar el problema o la idea antes de un cambio grande.
2. Trabaja en una rama y abre una pull request contra `main`.
3. Antes de enviarla, en Windows:

   ```powershell
   cargo fmt
   cargo clippy --all-targets -- -D warnings
   cargo test
   ```

Las pruebas mueven el ratón y registran atajos durante unos segundos. No uses el equipo mientras se ejecutan.

Las contribuciones se publican bajo GPL-3.0. Las dependencias nuevas deben tener una licencia compatible; la compilación automática lo comprueba.
