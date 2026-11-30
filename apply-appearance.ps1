$ErrorActionPreference = "Stop"
$main = Get-ChildItem -Path "src" -Filter "main.ts*" | Select-Object -First 1
if (-not $main) { Write-Host "main.tsx non trovato in src/"; exit 1 }
$text = [System.IO.File]::ReadAllText($main.FullName)
if ($text -match "theme/appearance") {
  Write-Host "main gia' aggiornato, niente da fare."
} else {
  $header = @"
import "./theme/appearance.css";
import { loadAppearance, applyAppearance } from "./theme/appearance";
import { mountAppearancePanel } from "./theme/mountAppearancePanel";
applyAppearance(loadAppearance());
mountAppearancePanel();

"@
  $enc = New-Object System.Text.UTF8Encoding($false)
  [System.IO.File]::WriteAllText($main.FullName, $header + $text, $enc)
  Write-Host "Aggiornato $($main.Name)"
}
Remove-Item "apply-appearance.ps1" -Force
Write-Host "Fatto. Avvia: npm run tauri dev"
