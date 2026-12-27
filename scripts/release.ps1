# Build and publish a static snapshot for GitHub's managed Pages workflow.
# Run from PowerShell with ./scripts/release.ps1 to verify, then pass -Publish
# to update an existing gh-pages branch. Never force-push or switch branches.
param([switch]$Publish)
$ErrorActionPreference = "Stop"
function Invoke-ReleaseGit {
    $result = & git @args
    if ($LASTEXITCODE -ne 0) { throw "Git failed during the release." }
    return $result
}

Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    cargo test --locked
    if ($LASTEXITCODE -ne 0) { throw "Rust tests failed" }
    & ./build.ps1

    $assets = @("arm.svg", "index.html", "manipulator_lab.js", "manipulator_lab_bg.wasm")
    foreach ($asset in $assets) {
        if ((Get-Item -LiteralPath "dist/$asset").Length -eq 0) { throw "Empty asset $asset" }
    }
    if (-not $Publish) {
        Write-Output "Verified static site in dist. Use -Publish for a release."
        return
    }

    if (Invoke-ReleaseGit status --porcelain --untracked-files=no) { throw "Commit tracked changes before releasing." }
    $source = Invoke-ReleaseGit rev-parse --short HEAD
    Invoke-ReleaseGit fetch origin gh-pages
    $parent = Invoke-ReleaseGit rev-parse FETCH_HEAD
    $oldIndex = $env:GIT_INDEX_FILE
    $index = Join-Path $PWD "target/pages-$([Guid]::NewGuid()).index"
    try {
        $env:GIT_INDEX_FILE = $index
        Invoke-ReleaseGit read-tree --empty
        foreach ($asset in $assets) {
            $blob = Invoke-ReleaseGit hash-object --no-filters -w "dist/$asset"
            Invoke-ReleaseGit update-index --add --cacheinfo "100644,$blob,$asset"
        }
        $tree = Invoke-ReleaseGit write-tree
        $names = Invoke-ReleaseGit ls-tree --name-only $tree
        if (($names -join ",") -ne ($assets -join ",")) { throw "Unexpected asset names." }
        if ($tree -eq (Invoke-ReleaseGit rev-parse "$parent^{tree}")) {
            Write-Output "The release branch already matches this build."
            return
        }
        $commit = Invoke-ReleaseGit commit-tree $tree -p $parent -m "Publish static site built from $source"
    } finally {
        $env:GIT_INDEX_FILE = $oldIndex
        if (Test-Path -LiteralPath $index) { Remove-Item -LiteralPath $index }
    }
    Invoke-ReleaseGit push origin "${commit}:refs/heads/gh-pages"
} finally {
    Pop-Location
}
