# Dev-only test target: a WinForms multiline TextBox used to verify selection capture.
# Usage: powershell.exe -NoProfile -STA -ExecutionPolicy Bypass -File scripts\dev\target_form.ps1
Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing

$samplePath = Join-Path $PSScriptRoot "sample.txt"
$sample = (Get-Content -Raw -Encoding UTF8 $samplePath) -replace "`r?`n", "`r`n"

$form = New-Object System.Windows.Forms.Form
$form.Text = "Selection Card Test Target"
$form.StartPosition = "Manual"
$form.Location = New-Object System.Drawing.Point(140, 120)
$form.ClientSize = New-Object System.Drawing.Size(760, 200)
$form.BackColor = [System.Drawing.Color]::White
$form.Font = New-Object System.Drawing.Font("Microsoft YaHei UI", 16)

$box = New-Object System.Windows.Forms.TextBox
$box.Multiline = $true
$box.BorderStyle = "None"
$box.Dock = "Fill"
$box.Font = New-Object System.Drawing.Font("Microsoft YaHei UI", 18)
$box.BackColor = [System.Drawing.Color]::White
$box.ForeColor = [System.Drawing.Color]::FromArgb(30, 41, 59)
$box.Text = $sample.TrimEnd()
$form.Controls.Add($box)

$form.Add_Shown({
    $form.Activate()
    $box.Focus()
    $box.Select(0, 0)
    $r = $box.RectangleToScreen($box.ClientRectangle)
    $f = $form.RectangleToScreen($form.ClientRectangle)
    @{ form = @($f.X, $f.Y, $f.Width, $f.Height); box = @($r.X, $r.Y, $r.Width, $r.Height) } |
        ConvertTo-Json -Compress |
        Set-Content -Encoding UTF8 (Join-Path $PSScriptRoot "rect.json")
})

[System.Windows.Forms.Application]::Run($form)
