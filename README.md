<img src="assets/branding/logo-256.png" alt="Logotipo de AClicker" width="96">

# AClicker

Autoclicker ligero y portable para Windows 10 y 11. Un solo archivo, sin instalación. Funciona sin conexión a Internet.

> **Versión preliminar.** Funciona, pero todavía se ha probado en pocos equipos. Si algo falla, abre una
> [incidencia](https://github.com/alexcorrea2001-Lemon/AClicker/issues).

![Ventana principal de AClicker](assets/screenshots/principal.png)

## Características

- Clic izquierdo, derecho o central.
- Velocidad por intervalo, por clics por segundo (hasta 1000) o aleatoria entre dos valores.
- Repetición sin límite, durante un tiempo o por cantidad exacta de clics.
- Clic donde esté el cursor o en un punto fijo.
- Atajos globales configurables: uno para iniciar y otro para detener al momento.
- Modo bolsillo: una ventana pequeña, siempre a la vista, con solo el botón y lo que falta para el siguiente clic.
- Puede quedarse en la bandeja del sistema, junto al reloj.
- Avisa de versiones nuevas si se lo pides. Nunca descarga nada por su cuenta.
- Español e inglés, con tema claro y oscuro.
- No deja archivos junto al programa. Si lo quieres llevar en un USB, puede guardar ahí tus preferencias.

<details>
<summary>Más capturas</summary>

| Ajustes | En marcha |
|---|---|
| ![Ajustes](assets/screenshots/ajustes.png) | ![En marcha](assets/screenshots/principal-oscuro.png) |

| Tema claro | Modo bolsillo |
|---|---|
| ![Tema claro](assets/screenshots/principal-claro.png) | ![Modo bolsillo](assets/screenshots/bolsillo.png) |

</details>

## Requisitos

Windows 10 u 11 de 64 bits. No necesita permisos de administrador.

## Descarga

Descarga `AClicker.exe` desde [Releases](https://github.com/alexcorrea2001-Lemon/AClicker/releases). Windows puede avisar
de que no reconoce el programa, porque no tiene un certificado de pago; en las
[preguntas frecuentes](docs/FAQ.md) se explica cómo comprobar la descarga.

### Code signing policy

AClicker está solicitando entrar en el programa gratuito de firma de [SignPath Foundation](https://signpath.org). De momento las
descargas **no están firmadas**. Consulta la [política de firma](docs/CODE_SIGNING_POLICY.md) y la
[política de privacidad](docs/PRIVACY.md).

*AClicker is applying to the SignPath Foundation programme for code signing. Current downloads are not signed yet.*

## Uso

1. Abre `AClicker.exe`. No hay que instalar nada.
2. Elige el tipo de clic, la velocidad y cuántas veces repetir.
3. Pulsa **F6** para iniciar y **F8** para detener.

Más detalles en el [manual](docs/MANUAL.md) y en las [preguntas frecuentes](docs/FAQ.md).

## Para desarrolladores

- [Compilar desde el código](docs/COMPILATION.md)
- [Cómo contribuir](CONTRIBUTING.md)
- [Cambios](CHANGELOG.md)
- [Requisitos del proyecto](PROJECT.md) y [diseño de la versión básica](docs/superpowers/specs/2026-12-23-version-basica-design.md)

## Licencia

[GNU General Public License v3.0](LICENSE). Incluye una copia modificada de
[egui_software_backend](vendor/egui_software_backend/CAMBIOS.md), con licencia MIT o Apache-2.0. Las licencias
de las demás bibliotecas están en [LICENCIAS-TERCEROS.txt](LICENCIAS-TERCEROS.txt).
