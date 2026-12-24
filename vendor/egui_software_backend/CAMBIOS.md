# Cambios respecto al original

Copia de [egui_software_backend](https://github.com/DGriffin91/egui_software_backend) 0.0.3, de DGriffin91,
con licencia MIT o Apache-2.0. Los cambios se ofrecen con esas mismas licencias.

1. **Repintados aplazados** (`src/winit.rs`). El original repintaba al instante cuando egui pedía hacerlo más
   tarde. Con `request_repaint_after` la ventana se repintaba sin parar y gastaba CPU en reposo. Ahora espera.
2. **Tema del sistema** (`src/winit.rs`). Se informa a egui del tema de Windows, y «tema del sistema» deja de
   forzar el tema claro.
3. **Cierre** (`src/winit.rs`). La aplicación puede impedir que la ventana se cierre, con `App::on_close`.
4. **Límite de fotogramas** (`src/winit.rs`). Las animaciones no pasan de 60 por segundo; el original no tenía tope.
5. **Arrastrar la ventana** (`src/winit.rs`). Se admite `ViewportCommand::StartDrag`.
6. Se han quitado las pruebas de imagen, los ejemplos y sus dependencias.
