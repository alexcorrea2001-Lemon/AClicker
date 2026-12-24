# AClicker — Documento maestro del proyecto

**Portable Auto Clicker for Windows**

Aplicación de automatización de clics de ratón, ligera, moderna, configurable y portable.

- Versión del documento: 1.0
- Estado: Definición de requisitos
- Licencia: GNU GPL v3.0
- Plataforma: Windows 10 y Windows 11

> Este es el documento original de requisitos. Las decisiones que quedaron pendientes se cerraron en el
> [diseño de la versión básica](docs/superpowers/specs/2026-12-23-version-basica-design.md).

## 1. Descripción del proyecto

AClicker es una aplicación de escritorio para Windows que permite automatizar clics del ratón mediante una interfaz gráfica sencilla y moderna.

El objetivo principal es desarrollar una herramienta:

- Ligera y de bajo consumo de CPU y RAM.
- Portable, sin necesidad de instalación.
- Distribuida como un único archivo ejecutable .exe.
- Completamente funcional sin conexión a Internet.
- Configurable en velocidad, tipo de clic y modo de repetición.
- Fácil de utilizar para usuarios sin conocimientos técnicos.
- Publicada como software libre en GitHub.

La aplicación debe funcionar de manera independiente, sin requerir runtimes externos ni instalaciones adicionales en el equipo de destino.

## 2. Objetivos principales

- Crear un autoclicker sencillo y fiable.
- Minimizar el consumo de recursos.
- Utilizar Rust como lenguaje principal.
- Generar un ejecutable portable para Windows.
- Ofrecer una interfaz moderna y accesible.
- Permitir configurar todos los parámetros principales.
- Incorporar controles mediante teclado.
- Permitir consultar actualizaciones desde GitHub.
- Publicar el código fuente bajo GPL-3.0.
- Automatizar las compilaciones mediante GitHub Actions.

## 3. Plataformas compatibles

### Sistemas operativos

- Windows 10.
- Windows 11.

### Arquitectura

Arquitectura inicial recomendada:

Windows x64 (x86_64).

La compatibilidad con ARM64 podrá estudiarse en futuras versiones.

### Distribución

- Archivo ejecutable único.
- Sin instalador.
- Sin necesidad de permisos de administrador para el funcionamiento habitual.
- Sin dependencias externas de ejecución.
- Funcionamiento offline.

## 4. Tecnologías

| Tecnología | Utilización |
|---|---|
| Rust | Lenguaje principal |
| Cargo | Gestión y compilación |
| egui / eframe | Interfaz gráfica |
| Windows API | Integración con Windows |
| Git | Control de versiones |
| GitHub | Repositorio público |
| GitHub Actions | Automatización |
| GitHub Releases | Distribución |
| GPL-3.0 | Licencia |

### Criterios tecnológicos

Se priorizarán:

- Bibliotecas mantenidas.
- Dependencias mínimas.
- Compatibilidad con Windows 10 y 11.
- Bajo consumo de recursos.
- Código seguro y mantenible.
- Compilación reproducible.

Se deberá revisar la licencia de cada dependencia antes de incorporarla al proyecto.

## 5. Funcionalidades principales

### 5.1. Tipos de clic

La aplicación permitirá seleccionar:

- Clic izquierdo.
- Clic derecho.
- Clic central.

La selección será configurable desde la interfaz.

### 5.2. Configuración de velocidad

Se implementarán tres modalidades:

### Intervalo fijo

El usuario podrá indicar el tiempo entre clics en milisegundos.

Ejemplo:

- 1000 ms: aproximadamente 1 clic por segundo.
- 500 ms: aproximadamente 2 clics por segundo.
- 100 ms: aproximadamente 10 clics por segundo.

### Clics por segundo (CPS)

El usuario podrá indicar directamente la cantidad de clics deseada por segundo.

### Intervalo aleatorio

Permitirá establecer un intervalo mínimo y máximo en milisegundos.

El sistema seleccionará un intervalo variable dentro del rango configurado.

Se evitará establecer un límite artificial de velocidad, aunque se respetarán las limitaciones técnicas del sistema operativo y del temporizador.

### 5.3. Modos de repetición

La aplicación tendrá tres modos:

- Repetición infinita hasta detener manualmente.
- Repetición durante un tiempo determinado.
- Repetición de una cantidad determinada de clics.

Al completar un modo limitado, la aplicación deberá detener automáticamente la ejecución.

### 5.4. Posición del ratón

Se contemplan dos modos:

- Posición actual del cursor.
- Posición fija configurable.

El usuario podrá seleccionar el modo desde la interfaz.

### 5.5. Controles de ejecución

La aplicación dispondrá de:

- Botón Iniciar.
- Botón Detener.
- Atajo de teclado configurable.
- Atajo independiente de parada de emergencia.
- Indicador visual del estado de ejecución.

La parada de emergencia deberá interrumpir inmediatamente la generación de nuevos clics.

Los atajos globales deberán gestionarse mediante mecanismos compatibles con Windows.

### 5.6. Estadísticas

Se incluirá un contador con:

- Clics realizados durante la sesión.
- Tiempo de ejecución.
- Estado actual.
- Modo de repetición seleccionado.

Las estadísticas no deberán afectar significativamente al rendimiento.

## 6. Interfaz gráfica

### Diseño

La interfaz será moderna, compacta y minimalista.

Se priorizará la claridad frente a la cantidad de elementos visuales.

### Apariencia

Se contemplarán:

- Tema oscuro.
- Tema claro.
- Posibilidad de adaptar el tema al sistema operativo.

### Distribución propuesta

**Sección principal**

- Nombre y logotipo de AClicker.
- Estado del autoclicker.
- Botón Iniciar.
- Botón Detener.

**Configuración del clic**

- Tipo de botón.
- Intervalo en milisegundos.
- CPS.
- Configuración aleatoria.

**Configuración de repetición**

- Infinita.
- Por duración.
- Por cantidad.

**Configuración adicional**

- Posición del clic.
- Atajo de inicio y parada.
- Parada de emergencia.

**Estadísticas**

- Contador de clics.
- Tiempo de ejecución.

**Opciones**

- Tema.
- Minimización a bandeja.
- Inicio con Windows.
- Actualizaciones.
- Configuración portable.

## 7. Bandeja del sistema

La aplicación podrá minimizarse a la bandeja del sistema de Windows.

Desde el icono de la bandeja se podrán realizar acciones como:

- Abrir la ventana principal.
- Iniciar el autoclicker.
- Detener el autoclicker.
- Cerrar completamente la aplicación.

El comportamiento al cerrar la ventana será configurable.

## 8. Configuración portable

La aplicación deberá permitir almacenar sus preferencias junto al ejecutable.

Objetivo:

Poder copiar AClicker a una memoria USB y utilizarlo en diferentes equipos sin necesidad de instalarlo.

La configuración incluirá:

- Tipo de clic.
- Intervalo.
- CPS.
- Modo aleatorio.
- Modo de repetición.
- Atajos.
- Tema.
- Preferencias de funcionamiento.

Se deberá ofrecer también un modo de almacenamiento en el directorio de usuario cuando no sea posible escribir junto al ejecutable.

## 9. Inicio con Windows

Se incluirá una opción para iniciar AClicker automáticamente con Windows.

Esta funcionalidad será opcional y estará desactivada inicialmente.

La activación deberá ser reversible desde la propia aplicación.

## 10. Actualizaciones

La aplicación podrá comprobar nuevas versiones mediante GitHub Releases.

### Requisitos

- Comprobación manual o automática.
- Consulta de la versión instalada.
- Consulta de la última versión publicada.
- Aviso de nuevas versiones disponibles.
- Enlace a GitHub Releases.
- Descarga opcional del nuevo ejecutable.

La funcionalidad de actualización no deberá ser necesaria para utilizar la aplicación.

### Seguridad

- Utilizar HTTPS.
- Validar la procedencia de las versiones.
- Verificar los hashes SHA-256 publicados.
- No ejecutar archivos descargados sin confirmación del usuario.
- No sustituir automáticamente el ejecutable en uso.

Las actualizaciones serán opcionales.

## 11. Rendimiento

El rendimiento es uno de los requisitos prioritarios.

Se buscará:

- Bajo consumo de memoria.
- Uso reducido de CPU en reposo.
- Evitar bucles de ejecución ocupados continuamente.
- Utilizar temporizadores y esperas eficientes.
- Evitar procesos innecesarios.
- Reducir dependencias.
- Optimizar la compilación Release.

La interfaz gráfica no deberá bloquearse durante la ejecución del autoclicker.

Los límites reales de precisión y frecuencia dependerán de Windows y del hardware disponible.

## 12. Seguridad y fiabilidad

La aplicación deberá incorporar:

- Parada inmediata de la ejecución.
- Validación de parámetros.
- Gestión correcta de errores.
- Liberación de recursos.
- Control de los hilos de ejecución.
- Gestión segura del cierre de la aplicación.
- Prevención de ejecuciones simultáneas accidentales.

No se instalarán controladores ni servicios de Windows.

No se realizarán acciones de ocultación del proceso.

La aplicación deberá detener los clics antes de finalizar.

## 13. Estructura del repositorio

Estructura propuesta:

```text
AClicker/
│
├── Cargo.toml
├── Cargo.lock
├── rust-toolchain.toml
├── README.md
├── PROJECT.md
├── LICENSE
├── CHANGELOG.md
├── CONTRIBUTING.md
├── .gitignore
│
├── .github/
│   ├── workflows/
│   │   ├── build.yml
│   │   └── release.yml
│   │
│   └── ISSUE_TEMPLATE/
│
├── assets/
│   ├── icon/
│   ├── screenshots/
│   └── branding/
│
├── docs/
│   ├── MANUAL.md
│   ├── COMPILATION.md
│   └── FAQ.md
│
├── src/
│   ├── main.rs
│   ├── app.rs
│   ├── config.rs
│   ├── settings.rs
│   ├── clicker/
│   │   ├── mod.rs
│   │   ├── engine.rs
│   │   └── scheduler.rs
│   │
│   ├── input/
│   │   ├── mod.rs
│   │   ├── mouse.rs
│   │   └── hotkeys.rs
│   │
│   ├── ui/
│   │   ├── mod.rs
│   │   ├── main_window.rs
│   │   ├── settings_panel.rs
│   │   └── statistics.rs
│   │
│   ├── system/
│   │   ├── mod.rs
│   │   ├── tray.rs
│   │   └── startup.rs
│   │
│   └── updater/
│       ├── mod.rs
│       └── github.rs
│
└── tests/
    ├── config_tests.rs
    └── scheduler_tests.rs
```

La estructura podrá adaptarse durante el desarrollo sin perder la separación de responsabilidades.

## 14. Configuración de compilación

Se utilizará Cargo para gestionar el proyecto.

Objetivo principal:

Generar un ejecutable optimizado para Windows x64.

La configuración Release deberá estudiar las siguientes opciones:

- Optimizaciones de rendimiento.
- Eliminación de símbolos de depuración cuando corresponda.
- Reducción del tamaño del ejecutable.
- Optimización del enlazado.
- Eliminación de dependencias innecesarias.

Se deberán probar las compilaciones en Windows 10 y Windows 11.

El ejecutable final deberá poder ejecutarse en una máquina limpia sin instalar Rust ni herramientas de desarrollo.

## 15. GitHub Actions

Se automatizarán las compilaciones mediante GitHub Actions.

### Build

Al realizar cambios en el repositorio:

- Descargar dependencias.
- Compilar el proyecto.
- Ejecutar pruebas.
- Comprobar errores.
- Generar el ejecutable.

### Release

Al crear una etiqueta de versión:

- Compilar en modo Release.
- Generar el .exe.
- Calcular SHA-256.
- Publicar los archivos.
- Crear las notas de versión.

Las versiones publicadas seguirán un esquema semántico:

MAJOR.MINOR.PATCH

Ejemplo:

v1.0.0

## 16. Documentación

El repositorio deberá incluir:

### README.md

En español.

Contenido:

- Presentación.
- Características.
- Capturas de pantalla.
- Requisitos.
- Descarga.
- Instalación y ejecución portable.
- Instrucciones básicas.
- Enlace a versiones.
- Licencia.

### MANUAL.md

Manual de usuario:

- Primer inicio.
- Configuración de clics.
- Intervalos y CPS.
- Modos de repetición.
- Atajos de teclado.
- Parada de emergencia.
- Configuración portable.
- Actualizaciones.
- Solución de problemas.

### COMPILATION.md

Instrucciones para compilar desde el código fuente.

### CHANGELOG.md

Historial de modificaciones.

### Capturas de pantalla

Se incluirán imágenes de:

- Ventana principal.
- Configuración de velocidad.
- Configuración de repetición.
- Estadísticas.
- Preferencias.

## 17. Licencia

El proyecto utilizará:

GNU General Public License v3.0 (GPL-3.0).

Se incluirá el texto oficial de la licencia en el archivo LICENSE.

Se revisará la compatibilidad de las dependencias con GPL-3.0 y sus condiciones de redistribución.

## 18. Criterios de aceptación

El proyecto se considerará funcionalmente completo cuando cumpla los siguientes puntos:

- Funciona en Windows 10.
- Funciona en Windows 11.
- Se compila para x64.
- Se distribuye como un único EXE.
- No requiere instalación.
- Funciona sin Internet.
- Permite clic izquierdo, derecho y central.
- Permite intervalos en milisegundos.
- Permite configurar CPS.
- Permite intervalos aleatorios.
- Permite repetición infinita.
- Permite repetición por duración.
- Permite repetición por cantidad.
- Permite utilizar la posición actual del ratón.
- Permite configurar posición fija.
- Dispone de controles gráficos.
- Dispone de atajos globales.
- Dispone de parada de emergencia.
- Dispone de contador de clics.
- Permite minimizar a la bandeja.
- Permite guardar configuración.
- Permite utilizar configuración portable.
- Permite iniciar con Windows.
- Permite consultar actualizaciones.
- Dispone de README en español.
- Dispone de manual.
- Incluye capturas de pantalla.
- Se publica bajo GPL-3.0.
- Dispone de compilación automatizada.

## 19. Fases de desarrollo

### Fase 1 — Preparación

- Crear repositorio.
- Configurar Cargo.
- Configurar Rust.
- Preparar estructura.
- Añadir licencia.
- Preparar GitHub Actions.

### Fase 2 — Motor de autoclick

- Implementar generación de clics.
- Implementar intervalos.
- Implementar CPS.
- Implementar intervalos aleatorios.
- Implementar modos de repetición.
- Implementar parada de emergencia.

### Fase 3 — Interfaz

- Diseñar ventana principal.
- Crear panel de configuración.
- Implementar estadísticas.
- Implementar temas.
- Añadir controles.

### Fase 4 — Integración con Windows

- Atajos globales.
- Bandeja del sistema.
- Inicio con Windows.
- Configuración portable.
- Integración con el sistema.

### Fase 5 — Actualizaciones

- Consultar GitHub Releases.
- Comparar versiones.
- Descargar versiones.
- Verificar integridad.

### Fase 6 — Pruebas y optimización

- Pruebas funcionales.
- Pruebas de rendimiento.
- Pruebas en Windows 10.
- Pruebas en Windows 11.
- Revisión de dependencias.
- Optimización del ejecutable.

### Fase 7 — Publicación

- README definitivo.
- Manual de usuario.
- Capturas de pantalla.
- Primera versión estable.
- GitHub Release.

## 20. Decisiones pendientes

Los siguientes parámetros deberán cerrarse antes de la implementación definitiva:

| Parámetro | Estado |
|---|---|
| Nombre | AClicker, confirmado |
| Lenguaje | Rust, confirmado |
| GUI | egui/eframe, propuesto |
| Windows | 10 y 11, confirmado |
| Arquitectura | x64, propuesta |
| Licencia | GPL-3.0, confirmada |
| Tema inicial | Pendiente |
| Atajo principal | Pendiente |
| Atajo de emergencia | Pendiente |
| Comportamiento al cerrar | Pendiente |
| Posición del clic | Ambos modos previstos |
| Intervalos aleatorios | Pendiente de modalidad |
| Actualizaciones | Pendiente de comportamiento |
| Repositorio | Nombre AClicker propuesto |

## 21. Resultado final esperado

AClicker deberá ser una aplicación de escritorio pequeña, moderna y eficiente que permita automatizar clics del ratón de forma sencilla.

El usuario deberá poder descargar un único archivo ejecutable desde GitHub Releases, abrirlo directamente y comenzar a utilizarlo sin instalación ni conexión a Internet.

El código fuente permanecerá disponible públicamente bajo GPL-3.0.

Prioridad general del proyecto:

- Fiabilidad.
- Bajo consumo de recursos.
- Portabilidad.
- Facilidad de uso.
- Configurabilidad.
- Mantenimiento y evolución.

- Nombre del proyecto: AClicker
- Repositorio propuesto: AClicker
- Lenguaje: Rust
- Plataforma: Windows 10/11 x64
- Licencia: GPL-3.0
- Estado: Especificación inicial del proyecto.
