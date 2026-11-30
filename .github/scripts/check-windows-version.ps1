param([Parameter(Mandatory)][string]$Executable)

$ErrorActionPreference = 'Stop'
$package = cargo metadata --no-deps --locked --format-version 1 | ConvertFrom-Json
if ($LASTEXITCODE -ne 0) { throw "cargo metadata failed" }
$version = ($package.packages | Where-Object name -eq 'epholang').version
if (-not $version) { throw "Missing Epholang package version" }

$info = (Get-Item -LiteralPath $Executable).VersionInfo
$expected = @{
    CompanyName      = 'ItsMeQuote'
    ProductName      = 'Epholang'
    FileDescription  = 'Epholang Programming Language'
    OriginalFilename = 'epholang.exe'
    InternalName     = 'epholang'
    LegalCopyright   = 'Copyright (c) 2026 ItsMeQuote'
    FileVersion      = $version
    ProductVersion   = $version
}
foreach ($key in $expected.Keys) {
    if ($info.$key -cne $expected[$key]) {
        throw "${key}: expected '$($expected[$key])', found '$($info.$key)'"
    }
}
foreach ($prefix in 'File', 'Product') {
    $parts = foreach ($part in 'Major', 'Minor', 'Build', 'Private') {
        $info."${prefix}${part}Part"
    }
    if (($parts -join '.') -ne "$version.0") {
        throw "Unexpected numeric ${prefix}Version: $($parts -join '.')"
    }
}
$info | Format-List -Property CompanyName, ProductName, FileDescription, OriginalFilename, InternalName, LegalCopyright, FileVersion, ProductVersion
