# Preguntas frecuentes

**¿Es gratis?** Sí. Es software libre con licencia GPL-3.0.

**¿Por qué Windows avisa de que es un programa desconocido?** Porque el .exe no está firmado con un certificado de pago.
Descárgalo solo de este repositorio y comprueba su SHA-256:

```powershell
Get-FileHash AClicker.exe
```

El resultado debe coincidir con el del archivo `AClicker.exe.sha256` publicado junto a él.

Si coincide, puedes abrirlo con **Más información** y **Ejecutar de todas formas**. Este aviso, «Windows protegió su PC»,
no dice que haya un virus: solo que el programa es nuevo y poca gente lo ha descargado.

**¿Mi antivirus dice que es una amenaza?** Es otro aviso distinto, y trae el nombre de la amenaza. Puede pasar por error
con programas que controlan el ratón. No lo abras sin comprobar antes que lo descargaste de aquí y que el SHA-256 coincide.
Después abre una [incidencia](https://github.com/alexcorrea2001-Lemon/AClicker/issues) con el nombre de la amenaza y la
versión de AClicker, para poder pedir a Microsoft que lo revise. El código está a la vista y puedes
[compilarlo tú](COMPILATION.md).

**¿Se conecta a Internet o envía datos?** Solo para buscar versiones nuevas, cuando pulsas el botón o si activas la
búsqueda al abrir. Entonces pregunta a GitHub por las versiones publicadas. GitHub ve tu dirección IP, como en cualquier
visita a su web, y la versión de AClicker. No se envía nada más. Para todo lo demás funciona sin conexión.

**¿Necesita permisos de administrador?** No, salvo para hacer clic en programas abiertos como administrador.

**¿Funciona en juegos?** Depende del juego. AClicker no intenta ocultarse ni esquivar sistemas antitrampas. Usarlo donde
está prohibido puede costarte la cuenta.

**¿Hay versión para ARM, Linux o macOS?** No. Solo Windows 10 y 11 de 64 bits.
