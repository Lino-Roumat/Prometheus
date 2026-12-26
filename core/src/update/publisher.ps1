# The paths come through environment variables so no path is interpreted as code.
$ErrorActionPreference = 'Stop'
$incoming = Get-AuthenticodeSignature -LiteralPath $env:PROMETHEUS_INSTALLER
$current = Get-AuthenticodeSignature -LiteralPath $env:PROMETHEUS_CURRENT_APP
if ($current.Status -eq 'NotSigned' -and $incoming.Status -eq 'NotSigned') {
    # The current unsigned distribution relies on the pinned GitHub workflow.
    exit 23
}
if ($incoming.Status -ne 'Valid' -or !$incoming.SignerCertificate) { exit 1 }
# The first signed build still has to come through the pinned release workflow.
if ($current.Status -eq 'NotSigned') { exit 23 }
if ($current.Status -ne 'Valid' -or !$current.SignerCertificate) { exit 1 }
if (!$current.SignerCertificate.Equals($incoming.SignerCertificate)) { exit 1 }
exit 23
