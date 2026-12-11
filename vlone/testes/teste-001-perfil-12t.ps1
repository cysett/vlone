<#
.SYNOPSIS
    Teste A/B imediato (sem recompilar) para simular o perfil 6C/12T (P-cores) no VODKA v0.5.2.
.DESCRIPTION
    Define as variáveis de ambiente LARP_* que ativam as proteções de 6 núcleos/12 threads
    (prioridade de áudio/threads, desativação do MMCSS Games em relay/land e ajuste de
    submits por frame) e inicia o vodka-launcher.exe na pasta informada.
#>
param(
    [string]$Pasta = "C:\Users\Administrador\Downloads\vodka-win64"
)

$launcher = Join-Path $Pasta "vodka-launcher.exe"
if (-not (Test-Path $launcher)) {
    Write-Error "Não foi encontrado vodka-launcher.exe em: $Pasta"
    exit 1
}

# Simula as proteções de CPU <= 12T (equivalente ao ajuste VLONE-001 para P-cores do i5-14400F)
$env:LARP_TITLE_PRIORITY_MAX = "1"
$env:LARP_MMCSS_RELAY = "0"
$env:LARP_SEND_AS_PREPARED_MIN_WEIGHT = "512"
$env:LARP_SEND_AS_PREPARED_PARTS = "2"

Write-Host "=== VLONE Teste 001: Perfil 12T (sem recompilar) ===" -ForegroundColor Cyan
Write-Host "Pasta: $Pasta"
Write-Host "Variáveis aplicadas:"
Write-Host "  LARP_TITLE_PRIORITY_MAX         = $env:LARP_TITLE_PRIORITY_MAX"
Write-Host "  LARP_MMCSS_RELAY                = $env:LARP_MMCSS_RELAY"
Write-Host "  LARP_SEND_AS_PREPARED_MIN_WEIGHT = $env:LARP_SEND_AS_PREPARED_MIN_WEIGHT"
Write-Host "  LARP_SEND_AS_PREPARED_PARTS     = $env:LARP_SEND_AS_PREPARED_PARTS"
Write-Host ""
Write-Host "INSTRUÇÕES DE MEDIÇÃO:" -ForegroundColor Yellow
Write-Host "  1. No launcher, DESLIGUE o Frame Generation (para medir FPS nativo real)."
Write-Host "  2. Inicie o jogo com cache aquecido no mesmo local/rota."
Write-Host "  3. Pressione F9 para abrir o overlay e anote: FPS médio, 1% low e se o áudio ainda picota."
Write-Host ""

Start-Process -FilePath $launcher -WorkingDirectory $Pasta
