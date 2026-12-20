# ==============================================================================
# start-splee.ps1  —  Start Splee stack (Docker Postgres + Rust backend + Ollama + Next.js)
# ==============================================================================
$ErrorActionPreference = "Stop"

Write-Host "Starting Splee..." -ForegroundColor Cyan

# --- 1. Ensure Docker CLI & Docker Desktop daemon are running ---
Write-Host "[1/5] Checking Docker..." -ForegroundColor Yellow
if (-not (Get-Command docker -ErrorAction SilentlyContinue)) {
    Write-Host "ERROR: Docker is not installed or not in PATH. Install Docker Desktop." -ForegroundColor Red
    exit 1
}

$ErrorActionPreference = "Continue"
docker info *> $null
$dockerUp = ($LASTEXITCODE -eq 0)
if (-not $dockerUp) {
    Write-Host "   Docker daemon is stopped. Starting Docker Desktop..." -ForegroundColor Gray
    docker desktop start *> $null
    $dockerReady = $false
    for ($i = 0; $i -lt 60; $i++) {
        Start-Sleep -Seconds 2
        docker info *> $null
        if ($LASTEXITCODE -eq 0) {
            $dockerReady = $true
            break
        }
    }
    if (-not $dockerReady) {
        Write-Host "ERROR: Docker Desktop did not become ready in time. Open Docker Desktop manually and re-run." -ForegroundColor Red
        exit 1
    }
}
$ErrorActionPreference = "Stop"
Write-Host "   OK: Docker daemon is running." -ForegroundColor Green

# --- 2. Ensure Ollama is running & model is available ---
Write-Host "[2/5] Checking Ollama..." -ForegroundColor Yellow
if (-not (Get-Command ollama -ErrorAction SilentlyContinue)) {
    Write-Host "ERROR: Ollama is not installed. Install it from https://ollama.com" -ForegroundColor Red
    exit 1
}

$ollamaUp = $false
try {
    Invoke-RestMethod -Uri "http://127.0.0.1:11434/api/tags" -TimeoutSec 2 *> $null
    $ollamaUp = $true
} catch {
    Write-Host "   Ollama is not running. Starting Ollama..." -ForegroundColor Gray
    $ollamaApp = Join-Path $env:LOCALAPPDATA "Programs\Ollama\ollama app.exe"
    if (Test-Path $ollamaApp) {
        Start-Process -FilePath $ollamaApp
    } else {
        Start-Process -FilePath "ollama" -ArgumentList "serve" -WindowStyle Hidden
    }
    for ($i = 0; $i -lt 30; $i++) {
        Start-Sleep -Seconds 1
        try {
            Invoke-RestMethod -Uri "http://127.0.0.1:11434/api/tags" -TimeoutSec 2 *> $null
            $ollamaUp = $true
            break
        } catch {}
    }
}
if (-not $ollamaUp) {
    Write-Host "ERROR: Ollama did not start on http://127.0.0.1:11434." -ForegroundColor Red
    exit 1
}

$model = "qwen3:8b"
$tags = Invoke-RestMethod -Uri "http://127.0.0.1:11434/api/tags" -TimeoutSec 5
$hasModel = $tags.models | Where-Object { $_.name -eq $model -or $_.model -eq $model }
if (-not $hasModel) {
    Write-Host "   Pulling $model (first run may take a few minutes)..." -ForegroundColor Gray
    ollama pull $model
    if ($LASTEXITCODE -ne 0) {
        Write-Host "ERROR: Failed to pull Ollama model $model." -ForegroundColor Red
        exit 1
    }
}
Write-Host "   OK: Ollama running with $model." -ForegroundColor Green

# --- 3. Check backend/.env ---
$backendEnv = Join-Path $PSScriptRoot "backend\.env"
if (-not (Test-Path $backendEnv)) {
    Write-Host "ERROR: backend/.env not found." -ForegroundColor Red
    exit 1
}

# --- 4. Start Postgres + Rust backend via Docker Compose ---
Write-Host "[3/5] Starting Postgres and Rust backend (docker compose up -d)..." -ForegroundColor Yellow
Push-Location $PSScriptRoot
try {
    docker compose up -d
    if ($LASTEXITCODE -ne 0) {
        Write-Host "ERROR: docker compose up failed." -ForegroundColor Red
        exit 1
    }
} finally {
    Pop-Location
}

Write-Host "[4/5] Waiting for backend health (http://127.0.0.1:8787/api/health)..." -ForegroundColor Yellow
$backendReady = $false
for ($i = 0; $i -lt 150; $i++) {
    try {
        $health = Invoke-RestMethod -Uri "http://127.0.0.1:8787/api/health" -TimeoutSec 2
        if ($health.ok -eq $true) {
            $backendReady = $true
            break
        }
    } catch {}
    Start-Sleep -Seconds 2
}
if (-not $backendReady) {
    Write-Host "ERROR: Backend did not pass /api/health. Check 'docker compose logs backend'." -ForegroundColor Red
    exit 1
}
Write-Host "   OK: Postgres (127.0.0.1:5434) and backend (127.0.0.1:8787) are healthy." -ForegroundColor Green

# --- 5. Start Next.js frontend ---
Write-Host "[5/5] Starting frontend (pnpm dev)..." -ForegroundColor Yellow
$frontendPath = Join-Path $PSScriptRoot "frontend"
if (-not (Test-Path (Join-Path $frontendPath "package.json"))) {
    Write-Host "ERROR: frontend/package.json not found." -ForegroundColor Red
    exit 1
}

$frontendUp = $false
try {
    $null = Invoke-WebRequest -Uri "http://localhost:3333" -TimeoutSec 2 -UseBasicParsing
    $frontendUp = $true
} catch {}

if (-not $frontendUp) {
    Start-Process powershell -WorkingDirectory $frontendPath -ArgumentList "-NoExit", "-Command", "pnpm dev" -WindowStyle Normal
    Write-Host "   Launched frontend in a new PowerShell window." -ForegroundColor Gray
} else {
    Write-Host "   Frontend is already responding on http://localhost:3333." -ForegroundColor Gray
}

Write-Host ""
Write-Host "============================================================" -ForegroundColor Cyan
Write-Host "Splee is ready!" -ForegroundColor Cyan
Write-Host "  - Frontend : http://localhost:3333" -ForegroundColor Gray
Write-Host "  - Backend  : http://127.0.0.1:8787/api/health" -ForegroundColor Gray
Write-Host "  - Postgres : 127.0.0.1:5434" -ForegroundColor Gray
Write-Host "  - Ollama   : http://127.0.0.1:11434 ($model)" -ForegroundColor Gray
Write-Host ""
Write-Host "Next steps in the UI (http://localhost:3333):" -ForegroundColor Yellow
Write-Host "  1. Create your account (first account = org owner)" -ForegroundColor Gray
Write-Host "  2. Create StrongSkin segments (see SEGMENTS_US.md)" -ForegroundColor Gray
Write-Host "  3. Click Explore on each segment" -ForegroundColor Gray
Write-Host "  4. Review leads, connect a secondary domain mailbox, launch outreach" -ForegroundColor Gray
Write-Host "============================================================" -ForegroundColor Cyan
