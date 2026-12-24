# Abre AClicker en Windows, mide su consumo en reposo y hace capturas.
# Falla si se superan los límites del diseño: 1 % de CPU, 50 MB de RAM y 10 MB de tamaño.
param([string]$Exe = "dist/AClicker.exe", [string]$Salida = "capturas")
$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System; using System.Runtime.InteropServices;
public static class Win {
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindow(string c, string t);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] public static extern int GetWindowLongW(IntPtr h, int i);
  [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern bool SystemParametersInfoW(uint a, uint b, IntPtr c, uint d);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte s, uint f, UIntPtr e);
  [DllImport("user32.dll")] public static extern void mouse_event(uint f, uint x, uint y, uint d, UIntPtr e);
  [DllImport("dwmapi.dll")] public static extern int DwmGetWindowAttribute(IntPtr h, int a, out RECT r, int s);
}
"@
[Win]::SetProcessDPIAware() | Out-Null
# Windows Server trae las animaciones desactivadas (SPI_SETCLIENTAREAANIMATION).
if ($env:CI) { [Win]::SystemParametersInfoW(0x1043, 0, [IntPtr]1, 0) | Out-Null }

$carpeta = Join-Path ([IO.Path]::GetTempPath()) "aclicker-medida"
New-Item -ItemType Directory -Force $carpeta, $Salida | Out-Null
Copy-Item $Exe "$carpeta/AClicker.exe" -Force

function Abrir([string]$config) {
    [IO.File]::WriteAllText("$carpeta/aclicker.toml", $config)
    $p = Start-Process "$carpeta/AClicker.exe" -PassThru
    foreach ($i in 1..100) {
        Start-Sleep -Milliseconds 100
        $p.Refresh()
        if ($p.HasExited) { throw "AClicker se ha cerrado con el código $($p.ExitCode)" }
        if ($p.MainWindowHandle -ne 0) { break }
    }
    if ($p.MainWindowHandle -eq 0) { throw "AClicker no ha mostrado su ventana" }
    Start-Sleep 2
    return $p
}

function Tecla([byte]$vk) {
    [Win]::keybd_event($vk, 0, 0, [UIntPtr]::Zero); [Win]::keybd_event($vk, 0, 2, [UIntPtr]::Zero)
    Start-Sleep -Milliseconds 500
}

function Medir-Cpu($p, [int]$segundos) {
    $p.Refresh(); $antes = $p.TotalProcessorTime.TotalSeconds
    Start-Sleep $segundos
    $p.Refresh()
    return ($p.TotalProcessorTime.TotalSeconds - $antes) / $segundos * 100
}

function Marco($p) {
    $r = New-Object Win+RECT
    [Win]::DwmGetWindowAttribute($p.MainWindowHandle, 9, [ref]$r, 16) | Out-Null
    return $r
}

# Cuántas imágenes distintas se ven en una serie de capturas seguidas.
function Contar-Imagenes($p, [int]$capturas) {
    $r = Marco $p
    $b = New-Object Drawing.Bitmap ($r.R - $r.L), ($r.B - $r.T)
    $g = [Drawing.Graphics]::FromImage($b)
    $vistas = @{}
    foreach ($i in 1..$capturas) {
        $g.CopyFromScreen($r.L, $r.T, 0, 0, $b.Size)
        $m = New-Object IO.MemoryStream
        $b.Save($m, [Drawing.Imaging.ImageFormat]::Bmp)
        $vistas[(Get-FileHash -InputStream ([IO.MemoryStream]::new($m.ToArray()))).Hash] = 1
        Start-Sleep -Milliseconds 40
    }
    $g.Dispose(); $b.Dispose()
    return $vistas.Count
}

function Capturar($p, [string]$nombre) {
    [Win]::SetForegroundWindow($p.MainWindowHandle) | Out-Null
    Start-Sleep -Milliseconds 500
    $r = Marco $p
    $b = New-Object Drawing.Bitmap ($r.R - $r.L), ($r.B - $r.T)
    $g = [Drawing.Graphics]::FromImage($b)
    $g.CopyFromScreen($r.L, $r.T, 0, 0, $b.Size)
    $b.Save((Join-Path (Resolve-Path $Salida) "$nombre.png"))
    $g.Dispose(); $b.Dispose()
}

function Pulsar($p, [int]$desdeDerecha, [int]$desdeAbajo) {
    $r = Marco $p
    [Win]::SetCursorPos($r.R - $desdeDerecha, $r.B - $desdeAbajo) | Out-Null
    Start-Sleep -Milliseconds 200
    [Win]::mouse_event(2, 0, 0, 0, [UIntPtr]::Zero); [Win]::mouse_event(4, 0, 0, 0, [UIntPtr]::Zero)
    Start-Sleep -Milliseconds 500
}

# No sirve MainWindowHandle: winit tiene una ventana auxiliar que Windows considera visible.
function A-La-Vista { [Win]::IsWindowVisible([Win]::FindWindow("Window Class", "AClicker")) }

function Cerrar($p) {
    $p.CloseMainWindow() | Out-Null
    if (-not $p.WaitForExit(5000)) { $p.Kill(); throw "AClicker no se ha cerrado en 5 segundos" }
}

# Consumo en reposo
$p = Abrir "language = `"es`"`n"
Start-Sleep 5
$cpu = (Medir-Cpu $p 15) / [Environment]::ProcessorCount
$privada = $p.PrivateMemorySize64 / 1MB
$residente = $p.WorkingSet64 / 1MB
$tamano = (Get-Item $Exe).Length / 1MB
Cerrar $p
# En marcha, con la animación. Porcentaje de un solo núcleo, que es lo que importa al dibujar.
$p = Abrir "language = `"es`"`n[speed]`ninterval_ms = 2000`n"
[Win]::SetCursorPos(5, 5) | Out-Null
$quieta = Contar-Imagenes $p 10
Tecla 0x75
$marcha = Medir-Cpu $p 10
$movida = Contar-Imagenes $p 10
if ($quieta -ne 1) { throw "La ventana se redibuja en reposo ($quieta imágenes de 10)" }
if ($movida -lt 8) { throw "La animación no se mueve ($movida imágenes de 10)" }
Write-Host "Animación: $movida imágenes distintas de 10 en marcha, $quieta en reposo"
Tecla 0x77
Cerrar $p
$filas = @(
    "| Medida en $((Get-CimInstance Win32_OperatingSystem).Caption) | Valor | Límite |", "|---|---|---|",
    ("| CPU en reposo | {0:N2} % | 1 % |" -f $cpu), ("| CPU en marcha, con animación | {0:N1} % de un núcleo | 25 % |" -f $marcha), ("| RAM privada | {0:N1} MB | 50 MB |" -f $privada),
    ("| RAM residente | {0:N1} MB | |" -f $residente), ("| Tamaño del .exe | {0:N1} MB | 10 MB |" -f $tamano))
$filas | Write-Host
if ($env:GITHUB_STEP_SUMMARY) { $filas | Add-Content $env:GITHUB_STEP_SUMMARY }

# Capturas para el README y el manual
$p = Abrir "language = `"es`"`ntheme = `"light`"`n"
Capturar $p "principal-claro"
Pulsar $p 350 60
Capturar $p "ajustes"
Cerrar $p
$p = Abrir "language = `"es`"`ntheme = `"dark`"`n[speed]`nmode = `"random`"`n[repeat]`nmode = `"count`"`ncount = 500`n[position]`nmode = `"fixed`"`npoint = [640, 360]`n"
Capturar $p "principal-oscuro"
Cerrar $p
$p = Abrir "language = `"en`"`ntheme = `"light`"`n[speed]`nmode = `"cps`"`n[repeat]`nmode = `"duration`"`n"
Capturar $p "main-english"
Cerrar $p

# Modo bolsillo: ventana pequeña y siempre encima; al ampliar vuelve la completa.
function Ancho { $r = New-Object Win+RECT; [Win]::GetClientRect([Win]::FindWindow("Window Class", "AClicker"), [ref]$r) | Out-Null; return $r.R }
$p = Abrir "language = `"es`"`ntheme = `"dark`"`npocket = true`npocket_at = [300, 200]`n[speed]`ninterval_ms = 30000`n"
$ventana = [Win]::FindWindow("Window Class", "AClicker")
$pequena = Ancho
$encima = [Win]::GetWindowLongW($ventana, -20) -band 8
$r = New-Object Win+RECT
[Win]::DwmGetWindowAttribute($ventana, 9, [ref]$r, 16) | Out-Null
if ($r.L -ne 300 -or $r.T -ne 200) { throw "El modo bolsillo no recuerda su sitio: $($r.L), $($r.T)" }
if (-not $encima) { throw "El modo bolsillo no queda siempre encima" }
[Win]::SetCursorPos($r.R - 16, $r.T + 16) | Out-Null
Start-Sleep -Milliseconds 200
[Win]::mouse_event(2, 0, 0, 0, [UIntPtr]::Zero); [Win]::mouse_event(4, 0, 0, 0, [UIntPtr]::Zero)
Start-Sleep 1
$completa = Ancho
if ($completa -lt 3 * $pequena) { throw "No se ha ampliado: de $pequena a $completa" }
if ([Win]::GetWindowLongW($ventana, -20) -band 8) { throw "La ventana completa no debe quedar siempre encima" }
Write-Host "Modo bolsillo: $pequena píxeles de ancho, y $completa al ampliar"
$p.Kill(); $p.WaitForExit()

# Bandeja: al cerrar, la ventana se oculta; una segunda copia la vuelve a mostrar.
$p = Abrir "language = `"es`"`non_close = `"tray`"`n"
Start-Sleep 1
if (-not (A-La-Vista)) { throw "No se encuentra la ventana de AClicker" }
$p.CloseMainWindow() | Out-Null
Start-Sleep 2
$p.Refresh()
if ($p.HasExited) {
    Write-Host "::warning::Este Windows no admite iconos en la bandeja: AClicker se ha cerrado, como debe"
} else {
    if (A-La-Vista) { throw "La ventana sigue a la vista después de cerrarla" }
    $otra = Start-Process "$carpeta/AClicker.exe" -PassThru
    if (-not $otra.WaitForExit(5000)) { throw "La segunda copia no se ha cerrado" }
    Start-Sleep 1
    if (-not (A-La-Vista)) { throw "La ventana no ha vuelto de la bandeja" }
    $p.Kill()
    Write-Host "Bandeja: se oculta y vuelve correctamente"
}

if ($cpu -ge 1 -or $marcha -ge 25 -or $privada -ge 50 -or $tamano -ge 10) { throw "Se ha superado un límite del diseño" }
