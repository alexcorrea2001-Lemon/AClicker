# Preguntas frecuentes

**¿Es gratis?** Sí. Es software libre con licencia GPL-3.0.

**¿Por qué Windows avisa de que es un programa desconocido?** Porque el .exe no está firmado con un certificado de pago.
Descárgalo solo de este repositorio y comprueba su SHA-256:

```powershell
Get-FileHash AClicker.exe
```

El resultado debe coincidir con el del archivo `AClicker.exe.sha256` publicado junto a él.

**¿Mi antivirus lo marca?** Puede pasar con cualquier programa que controla el ratón. El código está a la vista y puedes
[compilarlo tú](COMPILATION.md).

**¿Se conecta a Internet o envía datos?** No.

**¿Necesita permisos de administrador?** No, salvo para hacer clic en programas abiertos como administrador.

**¿Funciona en juegos?** Depende del juego. AClicker no intenta ocultarse ni esquivar sistemas antitrampas. Usarlo donde
está prohibido puede costarte la cuenta.

**¿Hay versión para ARM, Linux o macOS?** No. Solo Windows 10 y 11 de 64 bits.
