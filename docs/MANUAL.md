# Manual de AClicker

- [Primer inicio](#primer-inicio)
- [Tipo de clic](#tipo-de-clic)
- [Velocidad](#velocidad)
- [Repetición](#repetición)
- [Posición](#posición)
- [Atajos de teclado](#atajos-de-teclado)
- [Modo bolsillo](#modo-bolsillo)
- [Bandeja del sistema](#bandeja-del-sistema)
- [Estadísticas](#estadísticas)
- [Configuración portable](#configuración-portable)
- [Actualizaciones](#actualizaciones)
- [Solución de problemas](#solución-de-problemas)

## Primer inicio

1. Guarda `AClicker.exe` en la carpeta que quieras o en una memoria USB. No hay que instalar nada.
2. Ábrelo. Windows puede mostrar un aviso porque el programa no tiene un certificado de pago. Comprueba que lo
   has descargado de este repositorio y, si quieres continuar, pulsa **Más información** y **Ejecutar de todas formas**.
3. Coloca el cursor donde quieras hacer clic y pulsa **F6**. Pulsa **F8** para detenerlo. También puedes
   usar el botón redondo: pulsa **Iniciar** y lleva el cursor al sitio.

AClicker nunca empieza a hacer clic al abrirse. Al cerrar la ventana se detiene y sale del todo, salvo que
elijas que vaya a la [bandeja](#bandeja-del-sistema).

## Tipo de clic

Elige izquierdo, derecho o central. Si en Windows tienes los botones intercambiados para zurdos, «izquierdo» sigue
siendo el clic principal.

## Velocidad

| Modo | Qué indicas | Límites |
|---|---|---|
| **Intervalo** | Segundos entre clics, con decimales. 0,1 segundos son unos 10 clics por segundo | De 0,001 segundos a 24 horas |
| **CPS** | Clics por segundo. Admite decimales: 0,5 es un clic cada 2 segundos | De 0,01 a 1000 |
| **Aleatoria** | Un mínimo y un máximo en segundos. Todos los valores entre ambos son igual de probables | De 0,001 segundos a 24 horas |

La velocidad máxima real depende de Windows y del equipo. Durante la ejecución se muestra la **velocidad real**. Si el
equipo no da abasto, AClicker no acumula clics atrasados.

## Repetición

- **Sin límite:** hasta que lo detengas.
- **Tiempo:** horas, minutos y segundos.
- **Cantidad:** un número exacto de clics.

Al terminar se detiene solo y las cifras quedan en pantalla hasta el siguiente inicio.

## Posición

- **En el cursor:** hace clic donde lo tengas en cada momento.
- **Punto fijo:** pulsa **Elegir**, coloca el cursor en el punto y espera 3 segundos. En cada clic, AClicker lleva el
  cursor a ese punto. Para recuperar el control del ratón, usa F8.

AClicker nunca hace clic sobre su propia ventana. Esos clics se omiten y no cuentan.

## Atajos de teclado

| Atajo | Función |
|---|---|
| **F6** | Inicia |
| **F8** | Detiene al momento |

Funcionan aunque estés en otro programa. Para cambiarlos, abre **Ajustes**, pulsa **Cambiar** y luego la combinación
nueva. Se admiten F1 a F24, y letras o números junto con Ctrl o Alt. Windows se reserva F12 y Alt+F4.

Pulsar F6 con los clics en marcha no hace nada, y F8 nunca los inicia. Si otro programa ya usa el atajo para detener,
AClicker no deja iniciar hasta que elijas otro.

## Modo bolsillo

El botón **Modo bolsillo**, arriba a la derecha, reduce la ventana al botón redondo y a una línea con lo que falta para el
siguiente clic. Con esperas de menos de 2 segundos, la línea muestra la velocidad.

- Queda siempre por encima de los demás programas.
- Arrástrala desde cualquier punto. AClicker recuerda dónde la dejas, y si lo cierras así, vuelve a abrirse así.
- Las flechas de la esquina devuelven la ventana completa. La cruz la cierra.

AClicker tampoco hace clic sobre esta ventana: no la dejes encima del sitio donde quieres hacer clic.

## Bandeja del sistema

En **Ajustes**, **Al cerrar** decide qué pasa al cerrar la ventana:

- **Salir:** se detiene y se cierra del todo. Es lo habitual.
- **Ir a la bandeja:** la ventana desaparece, pero AClicker sigue abierto y aparece un icono junto al reloj. Si estaba
  haciendo clics, continúa. Windows puede guardar el icono en la flecha de iconos ocultos; arrástralo a la barra para
  tenerlo a la vista.

Pulsa el icono para volver a ver la ventana. Con el botón derecho se abre un menú para iniciar, detener y salir.

Con esta opción y la posición **En el cursor**, AClicker no hace clic sobre la barra de tareas, para que siempre puedas
llegar al menú.

## Estadísticas

El panel izquierdo muestra el estado, los clics hechos, el tiempo y la velocidad real. Se ponen a cero con cada inicio.

## Configuración portable

Tus preferencias se guardan solas en la carpeta de datos de tu usuario, `%APPDATA%\AClicker`. Junto al programa no se
crea ningún archivo.

Para llevar AClicker en un USB con tus preferencias, abre **Ajustes** y activa **Guardar junto al programa**. El archivo
`aclicker.toml` pasa a estar al lado de `AClicker.exe`: copia los dos. Al desactivar la opción, el archivo vuelve a tu
carpeta de usuario y no queda nada junto al programa.

Para volver a los valores iniciales, cierra AClicker y borra `aclicker.toml`. En **Ajustes**, deja el
ratón sobre el texto que hay bajo **Guardar junto al programa** para ver dónde está.

## Actualizaciones

En la pestaña **Ajustes**, junto a tu versión, pulsa **Buscar nueva**. Si hay una versión más reciente, **Ver** abre su página de
descarga en el navegador. AClicker no descarga ni instala nada por su cuenta: para actualizar, ciérralo y sustituye el
.exe por el nuevo. Tus preferencias se conservan.

**Buscar al abrir** lo comprueba cada vez que abres el programa. Viene desactivado, y con él así AClicker solo se conecta
a Internet cuando pulsas el botón.

## Solución de problemas

**No hace clic en un programa concreto.** Si ese programa se abrió como administrador, Windows bloquea los clics de los
que no lo son. Cierra AClicker y ábrelo con el botón derecho, **Ejecutar como administrador**. Algunos juegos también
bloquean o prohíben los autoclickers; revisa sus normas.

**«Otro programa ya usa el atajo».** Elige otra combinación en **Ajustes**.

**Se ha detenido solo.** Ocurre al bloquear la pantalla o cuando aparece un aviso de administrador. Vuelve a iniciarlo.

**«El punto fijo está fuera de los monitores conectados».** Falta el monitor donde estaba el punto, o ha cambiado su
posición. Conéctalo o elige otro punto.

**«El archivo de configuración estaba dañado».** Se usan los valores iniciales y el archivo anterior queda en
`aclicker.toml.bak`.

**«No se ha podido comprobar».** No hay conexión, GitHub no responde o la red bloquea el acceso a `api.github.com`. Puedes
mirar las versiones en [Releases](https://github.com/alexcorrea2001-Lemon/AClicker/releases). El resto del programa
funciona igual.
