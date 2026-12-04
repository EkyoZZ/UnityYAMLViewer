$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$workspace = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
$destination = Join-Path $workspace 'assets/default_icons'

function Rounded-Path([single]$x,[single]$y,[single]$w,[single]$h,[single]$radius) {
    $path = [Drawing.Drawing2D.GraphicsPath]::new()
    $diameter = $radius * 2
    $path.AddArc($x,$y,$diameter,$diameter,180,90)
    $path.AddArc($x+$w-$diameter,$y,$diameter,$diameter,270,90)
    $path.AddArc($x+$w-$diameter,$y+$h-$diameter,$diameter,$diameter,0,90)
    $path.AddArc($x,$y+$h-$diameter,$diameter,$diameter,90,90)
    $path.CloseFigure()
    return ,$path
}
function Color([string]$hex) { return [Drawing.ColorTranslator]::FromHtml($hex) }

$master = [Drawing.Bitmap]::new(1024,1024,[Drawing.Imaging.PixelFormat]::Format32bppArgb)
$graphics = [Drawing.Graphics]::FromImage($master)
$graphics.SmoothingMode = [Drawing.Drawing2D.SmoothingMode]::AntiAlias
$graphics.ScaleTransform(4,4)
$antenna = [Drawing.Pen]::new((Color '#68cfff'),10)
$antenna.StartCap = [Drawing.Drawing2D.LineCap]::Round
$antenna.EndCap = [Drawing.Drawing2D.LineCap]::Round
$graphics.DrawLine($antenna,91,35,126,66)
$graphics.DrawLine($antenna,165,35,130,66)
$antenna.Dispose()
$foot = [Drawing.Pen]::new((Color '#547ce5'),10)
$foot.StartCap = [Drawing.Drawing2D.LineCap]::Round
$foot.EndCap = [Drawing.Drawing2D.LineCap]::Round
$graphics.DrawLine($foot,91,210,81,226)
$graphics.DrawLine($foot,165,210,175,226)
$foot.Dispose()
$body = Rounded-Path 20 59 216 154 27
$bezel = [Drawing.Drawing2D.LinearGradientBrush]::new([Drawing.PointF]::new(30,60),[Drawing.PointF]::new(225,212),(Color '#50d4ff'),(Color '#6251df'))
$graphics.FillPath($bezel,$body)
$bezel.Dispose()
$highlight = [Drawing.Pen]::new([Drawing.Color]::FromArgb(100,200,243,255),1.4)
$graphics.DrawPath($highlight,$body)
$highlight.Dispose()
$body.Dispose()
$screen = Rounded-Path 32 71 192 119 18
$screenBrush = [Drawing.Drawing2D.LinearGradientBrush]::new([Drawing.PointF]::new(44,76),[Drawing.PointF]::new(214,188),(Color '#2459b0'),(Color '#111a45'))
$graphics.FillPath($screenBrush,$screen)
$screenBrush.Dispose()
$state = $graphics.Save()
$graphics.SetClip($screen)
$glow = [Drawing.SolidBrush]::new([Drawing.Color]::FromArgb(26,91,225,255))
$graphics.FillEllipse($glow,-20,28,260,138)
$glow.Dispose()
$graphics.Restore($state)
$screen.Dispose()
$play = [Drawing.Drawing2D.GraphicsPath]::new()
$play.AddPolygon([Drawing.PointF[]]@([Drawing.PointF]::new(109,103),[Drawing.PointF]::new(109,158),[Drawing.PointF]::new(153,130.5)))
$white = [Drawing.SolidBrush]::new((Color '#f4fbff'))
$graphics.FillPath($white,$play)
$white.Dispose()
$play.Dispose()
$led = [Drawing.SolidBrush]::new((Color '#a2f7ff'))
$graphics.FillEllipse($led,124.5,197,7,7)
$led.Dispose()
$graphics.Dispose()
foreach ($size in @(16,20,24,32,40,48,64,72,80,96,128,192,256,1024)) {
    $bitmap = [Drawing.Bitmap]::new($size,$size,[Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $canvas = [Drawing.Graphics]::FromImage($bitmap)
    $canvas.InterpolationMode = [Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
    $canvas.PixelOffsetMode = [Drawing.Drawing2D.PixelOffsetMode]::HighQuality
    $canvas.DrawImage($master,[Drawing.Rectangle]::new(0,0,$size,$size))
    $canvas.Dispose()
    $bitmap.Save((Join-Path $destination "tvbox_icon_$size.png"),[Drawing.Imaging.ImageFormat]::Png)
    $bitmap.Dispose()
}
$master.Dispose()

$preview = [Drawing.Bitmap]::new(640,360)
$canvas = [Drawing.Graphics]::FromImage($preview)
$canvas.SmoothingMode = [Drawing.Drawing2D.SmoothingMode]::AntiAlias
$canvas.Clear((Color '#f2f5fa'))
$dark = [Drawing.SolidBrush]::new((Color '#171e30'))
$canvas.FillRectangle($dark,320,0,320,360)
$dark.Dispose()
$image = [Drawing.Image]::FromFile((Join-Path $destination 'tvbox_icon_256.png'))
$canvas.DrawImage($image,64,30,192,192)
$canvas.DrawImage($image,384,30,192,192)
$image.Dispose()
$font = [Drawing.Font]::new('Segoe UI',13)
foreach ($offset in @(0,320)) {
    $brush = [Drawing.SolidBrush]::new($(if($offset -eq 0){Color '#26324a'}else{Color '#eaf4ff'}))
    $canvas.DrawString('.utvbox',$font,$brush,$offset+118,232)
    $brush.Dispose()
    $x = $offset+70
    foreach ($size in @(16,24,32,48)) {
        $small = [Drawing.Image]::FromFile((Join-Path $destination "tvbox_icon_$size.png"))
        $canvas.DrawImage($small,$x,294-$size/2,$size,$size)
        $small.Dispose()
        $x += 52
    }
}
$font.Dispose()
$canvas.Dispose()
$preview.Save((Join-Path $workspace 'target/tvbox-icon-preview.png'),[Drawing.Imaging.ImageFormat]::Png)
$preview.Dispose()
