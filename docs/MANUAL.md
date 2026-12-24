# Manual de AClicker

- [Primer inicio](#primer-inicio)
- [Tipo de clic](#tipo-de-clic)
- [Velocidad](#velocidad)
- [Repetición](#repetición)
- [Posición](#posición)
- [Atajos de teclado](#atajos-de-teclado)
- [Parada de emergencia](#parada-de-emergencia)
- [Estadísticas](#estadísticas)
- [Configuración portable](#configuración-portable)
- [Actualizaciones](#actualizaciones)
- [Solución de problemas](#solución-de-problemas)

## Primer inicio

1. Guarda `AClicker.exe` en la carpeta que quieras o en una memoria USB. No hay que instalar nada.
2. Ábrelo. Windows puede mostrar un aviso porque el programa no tiene un certificado de pago. Comprueba que lo
   has descargado de este repositorio y, si quieres continuar, pulsa **Más información** y **Ejecutar de todas formas**.
3. Coloca el cursor donde quieras hacer clic y pulsa **F6**. Vuelve a pulsar **F6** para detenerlo. También puedes
   usar el botón redondo: pulsa **Iniciar** y lleva el cursor al sitio.

AClicker nunca empieza a hacer clic al abrirse. Al cerrar la ventana se detiene y sale del todo.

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
  cursor a ese punto. Para recuperar el control del ratón, usa F6 o F8.

AClicker nunca hace clic sobre su propia ventana. Esos clics se omiten y no cuentan.

## Atajos de teclado

| Atajo | Función |
|---|---|
| **F6** | Inicia y detiene |
| **F8** | Parada de emergencia |

Funcionan aunque estés en otro programa. Para cambiarlos, abre **Ajustes**, pulsa **Cambiar** y luego la combinación
nueva. Se admiten F1 a F24, y letras o números junto con Ctrl o Alt. Windows se reserva F12 y Alt+F4.

## Parada de emergencia

**F8** detiene los clics al momento y nunca los inicia. Si otro programa ya usa ese atajo, AClicker no deja iniciar
hasta que elijas otro.

## Estadísticas

El panel izquierdo muestra el estado, los clics hechos, el tiempo y la velocidad real. Se ponen a cero con cada inicio.

## Configuración portable

Tus preferencias se guardan solas en la carpeta de datos de tu usuario, `%APPDATA%\AClicker`. Junto al programa no se
crea ningún archivo.

Para llevar AClicker en un USB con tus preferencias, abre **Ajustes** y activa **Guardar junto al programa**. El archivo
`aclicker.toml` pasa a estar al lado de `AClicker.exe`: copia los dos. Al desactivar la opción, el archivo vuelve a tu
carpeta de usuario y no queda nada junto al programa.

Para volver a los valores iniciales, cierra AClicker y borra `aclicker.toml`. **Ajustes** indica dónde está.

## Actualizaciones

Esta versión no busca actualizaciones ni se conecta a Internet. Las versiones nuevas aparecen en
[GitHub Releases](https://github.com/alexcorrea2001-Lemon/AClicker/releases).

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
