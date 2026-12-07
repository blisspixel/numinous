# Fast local quality gate (Windows). Use verify.ps1 for coverage, build, and artifacts.
# See docs/ENGINEERING.md.
$ErrorActionPreference = "Stop"
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"

function Invoke-Step($name, $script) {
    Write-Host "== $name =="
    & $script
    if ($LASTEXITCODE -ne 0) { Write-Error "$name failed"; exit 1 }
}

Invoke-Step "fmt"         { cargo fmt --all --check }
Invoke-Step "ignored test wiring" { python scripts/test-ignored-tests-run-somewhere.py }
Invoke-Step "clippy"      { cargo clippy --workspace --all-targets -- -D warnings }
Invoke-Step "GPU post and App presentation" {
    cargo clippy -p numinous-gpu --all-features --all-targets -- -D warnings
    if ($LASTEXITCODE -ne 0) { throw "GPU post clippy failed" }
    cargo test -p numinous-gpu --all-features --all-targets --locked
    if ($LASTEXITCODE -ne 0) { throw "GPU post tests failed" }
    cargo clippy -p numinous-app --all-features --all-targets -- -D warnings
    if ($LASTEXITCODE -ne 0) { throw "GPU App clippy failed" }
    cargo test -p numinous-app --all-features --all-targets --locked
}
Invoke-Step "docs"        {
    $savedRustdocFlags = Get-Item Env:RUSTDOCFLAGS -ErrorAction SilentlyContinue
    try {
        $env:RUSTDOCFLAGS = "-D warnings"
        cargo doc --workspace --no-deps --locked
        if ($LASTEXITCODE -ne 0) { throw "docs failed" }
        cargo test --workspace --doc --locked
        if ($LASTEXITCODE -ne 0) { throw "doctests failed" }
    } finally {
        if ($null -ne $savedRustdocFlags) {
            $env:RUSTDOCFLAGS = $savedRustdocFlags.Value
        } else {
            Remove-Item Env:RUSTDOCFLAGS -ErrorAction SilentlyContinue
        }
    }
}
Invoke-Step "test"        { cargo test --workspace --all-targets --locked }
Invoke-Step "MCP play driver" { python scripts/test-mcp-play.py }
Invoke-Step "local agent playtest contract" { python scripts/test-local-agent-playtest.py }
Invoke-Step "agent cohort contracts" { python scripts/test-agent-cohort.py }
Invoke-Step "agent hallway cohort" { python scripts/agent-hallway.py }
Invoke-Step "agent tactile cohort" { python scripts/agent-tactile.py }
Invoke-Step "agent first-contact suite" { python scripts/agent-first-contact.py }
Invoke-Step "public MCP play example" { python scripts/mcp-example.py --check }
Invoke-Step "flagship visual and audio goldens" { python scripts/flagship-goldens.py }
Invoke-Step "creator roundtrip" { python scripts/creator-roundtrip.py }
Invoke-Step "creator parity" { python scripts/creator-parity.py }
Invoke-Step "reduced motion contract" { python scripts/test-reduced-motion.py }
Invoke-Step "reduced motion" { python scripts/reduced-motion.py }
Invoke-Step "no color contract" { python scripts/test-no-color.py }
Invoke-Step "no color" { python scripts/no-color.py }
Invoke-Step "one gate resolver" { python scripts/test-gate-cli.py }
Invoke-Step "am soak contract" { python scripts/test-am-soak.py }
Invoke-Step "am soak" { python scripts/am-soak.py }
Invoke-Step "catalog scorecard" { python scripts/catalog-scorecard.py }
Invoke-Step "understanding am dry-run" { python scripts/test-understanding-am.py }
Invoke-Step "understanding am registration audit" { python scripts/understanding-am-pipeline.py --check-only docs/evidence/understanding-0.4/registration-dry-run.json }
Invoke-Step "understanding study runner" { python scripts/test-understanding-study.py }
Invoke-Step "understanding study collector" { python scripts/test-understanding-collect.py }
Invoke-Step "release packaging" { python scripts/test-package-release.py }
Invoke-Step "portable agent plugin" { python scripts/test-agent-plugin.py }
Invoke-Step "interoperability validator contracts" { python scripts/test-agent-interoperability.py }
Invoke-Step "production knowledge export conformance" { python scripts/agent-interoperability.py }
Invoke-Step "Sensory Lift platform proof contract" { python scripts/test-sensory-platform-proof.py }
Invoke-Step "Sensory Lift physical set contract" { python scripts/test-sensory-platform-set.py }
Invoke-Step "release engagement contract" { python scripts/test-release-engagement-smoke.py }
Invoke-Step "physical input session contract" { python scripts/test-input-hardware-session.py }
Invoke-Step "release SBOM contract" { python scripts/test-release-sbom.py }
Invoke-Step "release workflow contract" { python scripts/test-release-workflow.py }
Invoke-Step "workflow action policy" { python scripts/test-workflow-pins.py }
Invoke-Step "dependency migration performance contract" { python scripts/test-dependency-migration-performance.py }
Invoke-Step "dependency migration performance receipt" { python scripts/dependency-migration-performance.py --verify-receipt docs/evidence/dependency-migration-2026-08-02.json }
Invoke-Step "house style" { powershell -NoProfile -ExecutionPolicy Bypass -File scripts/check-style.ps1 }
Write-Host "All checks passed."
