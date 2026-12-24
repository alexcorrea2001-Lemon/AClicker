# AClicker: diseño de la versión básica

Fecha: 23 de diciembre de 2026
Estado: aprobado el 24 de diciembre de 2026

Marcas usadas: **[tuya]** es una decisión que has tomado tú. **[propuesta]** es una decisión mía que puedes cambiar.

## 1. Objetivo

Un autoclicker para Windows 10 y 11 (x64) en un único .exe, que cualquier persona pueda abrir y usar sin instalar nada. El orden de prioridades es el de tu documento: fiabilidad, bajo consumo, portabilidad y facilidad de uso.

La fiabilidad se resume en una regla: **la parada siempre gana**. Ninguna otra función puede retrasarla.

## 2. Alcance

**Incluye** [tuya]
- Clic izquierdo, derecho y central.
- Velocidad por intervalo fijo, CPS o intervalo aleatorio.
- Repetición infinita, por tiempo o por cantidad.
- Posición actual del cursor o posición fija.
- Atajos globales y parada de emergencia.
- Ventana en español e inglés, con tema claro y oscuro.
- Estadísticas de la sesión.
- Configuración guardada junto al .exe.
- README, manual, licencia GPL-3.0 y compilación automática.

**Queda para después:** bandeja del sistema, inicio con Windows y actualizaciones con firma digital.

**No se hará:** ocultar el proceso, instalar controladores o servicios, ni esquivar sistemas antitrampas.

## 3. Opciones de interfaz consideradas

Preparé la misma ventana mínima en varias versiones. La primera cifra de RAM se midió en Wine, un entorno que imita Windows, y solo sirve para comparar. La segunda es la que mediste en tu Windows.

| Opción | RAM en Wine | RAM en tu Windows | Tamaño del .exe |
|---|---|---|---|
| egui con gráfica (eframe) | unos 135 MB | 88 MB | 4,2 MB |
| **egui sin gráfica** [tuya] | unos 33 MB | sin medir | 3,8 MB |
| Controles nativos | unos 20 MB | sin medir | 0,25 MB |

También compilé una ventana con Slint (8,7 MB), pero no llegó a abrirse en Wine por un problema con las fuentes. No tengo datos de su consumo.

**Fallo encontrado y corregido.** La versión sin gráfica gastaba un 6 % de CPU en reposo en tu Windows. La causa está en la biblioteca de dibujo: cuando la ventana pide repintarse más tarde, repinta al instante y sin parar. Con la corrección, en Linux baja del 99 % al 1 % de un núcleo. En tu Windows, la ventana corregida marca un 0 %.

**Riesgos de la opción elegida**
- La biblioteca de dibujo (`egui_software_backend` 0.0.3) es muy joven y obliga a usar egui 0.34 en lugar de la 0.38.
- El proyecto llevará su propia copia corregida de esa biblioteca, con su licencia (MIT o Apache-2.0). Conviene enviar la corrección a sus autores. [propuesta]

**Cómo se limita el riesgo:** el resto del programa no dependerá de esa biblioteca, que quedará aislada en un solo módulo. Si falla, se cambia a eframe sin tocar el motor de clics.

## 4. Comportamiento

### Ventana

```
┌─ AClicker ───────────────────────────────┐
│  ● Detenido                              │
│  [ Iniciar (F6) ]   [ Detener (F6) ]     │
│                                          │
│  Clic       (•) Izq.  ( ) Der. ( ) Cent. │
│  Velocidad  (•) Intervalo ( ) CPS        │
│             ( ) Aleatorio                │
│             [ 100 ] ms                   │
│  Repetir    (•) Sin límite ( ) Tiempo    │
│             ( ) Cantidad                 │
│  Posición   (•) Cursor  ( ) Fija         │
│                                          │
│  Clics 0      Tiempo 00:00:00            │
│  Emergencia: F8              [ Ajustes ] │
└──────────────────────────────────────────┘
```

Solo se muestran los campos del modo elegido. Ajustes contiene tema, idioma, atajos y ubicación de la configuración.

### Velocidad
- El intervalo mínimo es de 1 ms, equivalente a 1000 CPS. [propuesta] Tu documento pedía no poner límite; este existe para que la parada sea fiable.
- El intervalo máximo es de 24 horas. [propuesta]
- CPS admite decimales: 0,5 es un clic cada 2 segundos. [propuesta]
- En modo aleatorio, todos los valores entre el mínimo y el máximo tienen la misma probabilidad. [tuya]
- Si Windows no alcanza la velocidad pedida, AClicker no acumula clics atrasados. Muestra la velocidad real. [propuesta]

### Repetición
- Por tiempo se indica en horas, minutos y segundos. Por cantidad, desde 1 clic.
- Al terminar, se detiene solo y conserva las estadísticas en pantalla. Se ponen a cero con el siguiente inicio. [propuesta]

### Posición
- Nunca hace clic sobre su propia ventana. Esos clics se omiten y no cuentan. [propuesta]
- Para fijar una posición, se pulsa Elegir y se coloca el cursor. A los 3 segundos se guarda el punto. [propuesta]
- En posición fija, el cursor se mueve al punto en cada clic. Funciona con varios monitores y distintas escalas.
- Si el punto guardado ya no existe porque falta un monitor, no inicia y lo explica. [propuesta]

### Atajos y parada
- F6 inicia y detiene; F8 es la parada de emergencia. [tuya] Ambos se pueden cambiar, pero no pueden coincidir.
- F8 solo detiene, nunca inicia.
- Si otro programa ya usa el atajo de emergencia, AClicker avisa y no permite iniciar hasta elegir otro. [propuesta]
- Los atajos funcionan aunque la ventana esté ocupada.

### Cierre y arranque
- Cerrar la ventana detiene los clics y sale del todo. [tuya]
- Nunca empieza a hacer clic al abrirse.
- Si ya está abierto, un segundo intento muestra la ventana existente. [propuesta]

### Configuración
- Se guarda en `aclicker.toml`, junto al .exe. Si no se puede escribir ahí, se usa la carpeta de datos del usuario. Ajustes indica cuál está en uso.
- Si el archivo está dañado, se conserva una copia, se cargan los valores iniciales y se avisa. [propuesta]
- Valores iniciales: clic izquierdo, 100 ms, sin límite, cursor actual, tema e idioma del sistema. [propuesta] Si Windows no está en español, se usa inglés.

## 5. Estructura técnica

| Parte | Responsabilidad |
|---|---|
| `clicker/scheduler` | Calcula cuándo toca el siguiente clic y cuándo terminar. No depende de Windows, así que se prueba sin él. |
| `clicker/engine` | Hilo propio que espera al siguiente clic **o** a la orden de parada, lo que llegue antes. No consume CPU mientras espera. |
| `input/mouse` | Envía pulsar y soltar en una sola operación, para que ningún botón quede pulsado. |
| `input/hotkeys` | Hilo propio para los atajos. Detiene el motor directamente, sin pasar por la ventana. |
| `config` | Lee, valida y guarda la configuración. |
| `ui` | Ventana, textos en dos idiomas y temas. Aquí queda aislada la biblioteca de dibujo. |

- **Compilación pública:** GitHub Actions en Windows, con todo incluido en el .exe. Publica también su SHA-256.
- **Dependencias:** licencias compatibles con GPL-3.0, comprobadas en cada compilación.

## 6. Cuándo se considera terminada

| Comprobación | Objetivo [propuesta] |
|---|---|
| Parada con F8 | Ningún clic nuevo pasados 50 ms |
| Precisión a 10 CPS durante 1 minuto | 600 clics, con un margen del 2 % |
| Repetición por cantidad | Número exacto |
| CPU en reposo | Menos del 1 % |
| RAM con la ventana abierta | Menos de 50 MB |
| Tamaño del .exe | Menos de 10 MB |
| Equipo limpio | Se abre sin instalar nada y sin Internet |

El cálculo de tiempos y la configuración tendrán pruebas automáticas. Las comprobaciones en Windows 10 y 11 reales y las capturas finales requieren tu equipo.

## 7. Límites que explicará el manual

- Windows o el antivirus pueden mostrar avisos, porque el .exe no tendrá certificado de pago.
- Los clics no llegan a programas abiertos como administrador, salvo que AClicker también lo esté.
- Algunos juegos prohíben los autoclickers o los bloquean.

## 8. Pendiente de confirmar

1. La RAM de la versión sin gráfica en Windows real. Se medirá en la primera versión que funcione y no bloquea el desarrollo.
2. La cuenta de GitHub donde se publicará. No bloquea el desarrollo.

## 9. Cambios tras la primera prueba (24 de diciembre de 2026)

- **Intervalos en segundos** [tuya]: se muestran y se escriben en segundos, con decimales. El mínimo sigue siendo 1 ms (0,001 segundos).
- **Sin archivos junto al programa** [tuya]: la configuración se guarda en la carpeta del usuario. Guardarla junto al .exe pasa a ser una opción de Ajustes, desactivada al principio. Sustituye a lo indicado en «Configuración».
- **Icono y logotipo** [tuya].

## 10. Versión 0.2.0 (24 de diciembre de 2026)

- **Atajos** [tuya]: F6 solo inicia y F8 solo detiene. Desaparece la «parada de emergencia» como función aparte: detener ya es inmediato. Sin un atajo para detener no se puede iniciar.
- **Bandeja** [tuya]: opcional, en Ajustes, «Al cerrar». Al principio, cerrar sale del todo.
- **Barra de tareas** [propuesta]: con la bandeja activada y la posición en el cursor, no se hace clic sobre ella.
- **Inicio con Windows** [tuya]: descartado.

## 11. Versión 0.3.0 (24 de diciembre de 2026)

- **Actualizaciones** [tuya]: solo avisar. Se consulta la lista de versiones de GitHub por HTTPS y se abre la página de descarga. No se descarga nada, así que no hace falta firma digital.
- **Búsqueda al abrir** [tuya]: opcional y desactivada al principio.
- **Qué cuenta como versión** [propuesta]: solo etiquetas `v1.2.3`. Las que llevan sufijo, como `-beta`, no se ofrecen.
- **Ventana** [tuya]: paneles rediseñados y animación fluida. Pestañas en lugar de botones para cambiar de panel, opciones en grupos y anillos a 60 fotogramas por segundo solo mientras hay movimiento.

## 12. Versión 0.4.0 (24 de diciembre de 2026)

- **Modo bolsillo** [tuya]: solo el botón redondo y cuánto falta para el siguiente clic.
- **Cómo se usa** [propuesta]: se entra con un botón junto a las pestañas y se sale con las flechas de la esquina. Sin marco, siempre encima, se arrastra desde cualquier punto y recuerda su sitio y el modo.
- **Esperas de menos de 2 segundos** [propuesta]: muestra la velocidad, porque la cuenta atrás no daría tiempo a leerse.
