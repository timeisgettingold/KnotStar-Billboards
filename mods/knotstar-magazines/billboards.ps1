# Puts a new batch of billboards in the pictures folder, the ones you've seen least first. The plugin puts them up when the game starts.
# "Put the billboards in.cmd" runs this. It only writes in this folder, never goes online, and leaves pictures you added yourself alone.
#
# The art is locked in billboards.pack, so nobody can lift it out of the repo by hand. The key comes from this script, so with a changed script
# it won't open. It can't stop a programmer with time on their hands: the game has to show the signs, so everything needed is on your PC.
param([int]$HowMany = 44)
$ErrorActionPreference = 'Stop'; Add-Type -AssemblyName System.Drawing
$Seal = '0eihRj5ZnuW8HZGCddUpKvcR7jxlUwD5ksusesDewfE='
$Here = $PSScriptRoot; $Mods = Split-Path $Here
function Stop-Here([string]$why) { Write-Host $why; exit 1 }
function Unlock([byte[]]$key, [byte[]]$iv, [byte[]]$data) {
    $aes = [Security.Cryptography.Aes]::Create()
    try { $aes.Key = $key; $aes.IV = $iv; $d = $aes.CreateDecryptor(); , $d.TransformFinalBlock($data, 0, $data.Length); $d.Dispose() } finally { $aes.Dispose() }
}
if (Test-Path -LiteralPath "$Here\from-the-launcher.txt") { Stop-Here 'KnotStar or BulgeStar already looks after the billboards in this folder, so nothing was changed.' }
foreach ($f in 'billboards.pack', 'billboards.lock', 'swaps.txt') { if (-not (Test-Path -LiteralPath "$Here\$f")) { Stop-Here "$f is missing. Get the zip from the Releases page and unzip all of it. The source code download doesn't have the art." } }
if (-not (Test-Path -LiteralPath "$Mods\knotstar-magazines.asi")) { Stop-Here 'knotstar-magazines.asi is not next to this folder. Unzip the whole zip, so both are in the mods folder.' }

# The list of what's in the pack, opened with the key that belongs to this exact script. Line endings don't count, Git changes those.
$words = [Text.Encoding]::GetEncoding(28591).GetString([IO.File]::ReadAllBytes($PSCommandPath)).Replace("`r", '')
$h = New-Object Security.Cryptography.HMACSHA256 (, [Convert]::FromBase64String($Seal)); $key = $h.ComputeHash([Text.Encoding]::GetEncoding(28591).GetBytes("KSBOARD1$words")); $h.Dispose()
$lock = [IO.File]::ReadAllBytes("$Here\billboards.lock")
try { $list = [Text.Encoding]::UTF8.GetString((Unlock $key $lock[0..15] $lock[16..($lock.Length - 1)])) | ConvertFrom-Json } catch { Stop-Here "This script was changed, so the art won't open. Unzip the mod again." }
if ((Get-FileHash -LiteralPath "$Here\billboards.pack" -Algorithm SHA256).Hash -ne $list.sha256) { Stop-Here 'billboards.pack is broken or was changed. Download the zip again.' }
$artKey = [Convert]::FromBase64String($list.key)

function New-Sign([string]$name, [string]$to, [int]$w, [int]$h, [double]$ad) {
    # The ad on top, the blue of the boat's floats under it, in the exact size of the game's own picture.
    $at = $list.at.$name -split ' '; $pack.Position = [long]$at[0]; $in = $pic = $out = $g = $wrap = $null
    try {
        $in = New-Object IO.MemoryStream (, (Unlock $artKey ([Convert]::FromBase64String($at[2])) $reader.ReadBytes([int]$at[1]))); $pic = [Drawing.Image]::FromStream($in)
        $out = New-Object Drawing.Bitmap $w, $h, ([Drawing.Imaging.PixelFormat]::Format24bppRgb); $g = [Drawing.Graphics]::FromImage($out)
        $g.Clear([Drawing.Color]::FromArgb(0, 93, 136)); $g.InterpolationMode = 'HighQualityBicubic'; $g.PixelOffsetMode = 'HighQuality'
        $wrap = New-Object Drawing.Imaging.ImageAttributes; $wrap.SetWrapMode([Drawing.Drawing2D.WrapMode]::TileFlipXY)
        $g.DrawImage($pic, (New-Object Drawing.Rectangle 0, 0, $w, ([int][Math]::Round($h * $ad))), 0, 0, $pic.Width, $pic.Height, [Drawing.GraphicsUnit]::Pixel, $wrap)
        $out.Save($to, [Drawing.Imaging.ImageFormat]::Png)
    } finally { foreach ($x in $wrap, $g, $out, $pic, $in) { if ($x) { $x.Dispose() } } }
}

# The plugin counts what it showed in seen.txt. One start uses 6 boats, 1 boat seen from far away and 5 blow-up ads.
$seen = @{}; if (Test-Path -LiteralPath "$Here\seen.txt") { foreach ($l in [IO.File]::ReadAllLines("$Here\seen.txt")) { if ($l.Trim() -match '^ad-(\S+) (\d+)$') { $seen[$matches[1]] = [int]$matches[2] } } }
$next = @($list.signs | Sort-Object { [int]$seen[$_] }, { Get-Random } | Select-Object -First ([Math]::Max(11, $HowMany))); $boats = [int][Math]::Ceiling($next.Count * 6 / 11); $far = [int][Math]::Ceiling($boats / 6)
$set = @(for ($i = 0; $i -lt $next.Count; $i++) { if ($i -lt $boats) { "boat $($next[$i])" } else { "blowup $($next[$i])" } }) + @($next | Select-Object -First $far | ForEach-Object { "boat-far $_-far" })
foreach ($l in 'boat', 'boat-far', 'blowup') {
    $d = [IO.Directory]::CreateDirectory("$Here\pictures\$l"); foreach ($x in $d, $d.Parent) { if ($x.Attributes -band [IO.FileAttributes]::ReparsePoint) { Stop-Here "$($x.FullName) is a link to another folder, so nothing was changed." } }
}
$pack = New-Object IO.FileStream "$Here\billboards.pack", 'Open', 'Read', 'Read'; $reader = New-Object IO.BinaryReader $pack; $done = 0
try {
    foreach ($s in $set) {
        $l, $k = $s -split ' '; $to = "$Here\pictures\$l\ad-$k.png"
        if ($l -eq 'boat') { New-Sign "$k-boat" $to 2048 1024 0.675 } elseif ($l -eq 'boat-far') { New-Sign "$($k -replace '-far$')-boat" $to 128 64 0.675 } else { New-Sign "$k-blowup" $to 1024 512 1 }
        $done++; Write-Host "`r$([int](100 * $done / $set.Count))%" -NoNewline
    }
} finally { $reader.Dispose() }
# The old batch goes once the new one is in.
foreach ($l in 'boat', 'boat-far', 'blowup') { foreach ($f in [IO.Directory]::GetFiles("$Here\pictures\$l", 'ad-*.png')) { if ("$l $([IO.Path]::GetFileNameWithoutExtension($f).Substring(3))" -notin $set) { [IO.File]::Delete($f) } } }
Write-Host "`r$($next.Count) of $($list.signs.Count) billboards are in, enough for $far starts without a repeat. Run this again whenever you want new ones."
if (-not (Test-Path -LiteralPath "$Mods\ViceHook.dll")) { Write-Host 'ViceHook.dll is not in this mods folder yet. The billboards need it.' }
