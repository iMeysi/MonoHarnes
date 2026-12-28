# MonoAI Zero-Python Local Server & CORS-Free Proxy (Built-in Windows PowerShell)
param([int]$Port = 4731)
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

$scriptDir = $PSScriptRoot
$htmlPath = @(
    (Join-Path (Split-Path $scriptDir -Parent) "monoai.html"),
    (Join-Path $scriptDir "monoai.html")
) | Where-Object { Test-Path $_ } | Select-Object -First 1

$listener = New-Object System.Net.HttpListener
$listener.Prefixes.Add("http://127.0.0.1:$Port/")
$listener.Start()

try {
    while ($listener.IsListening) {
        $ctx = $listener.GetContext()
        $req = $ctx.Request
        $res = $ctx.Response
        $res.Headers.Add("Access-Control-Allow-Origin", "*")
        $res.Headers.Add("Access-Control-Allow-Methods", "GET, POST, OPTIONS")
        $res.Headers.Add("Access-Control-Allow-Headers", "Content-Type, Authorization")

        try {
            if ($req.HttpMethod -eq "OPTIONS") {
                $res.StatusCode = 204
                $res.Close()
                continue
            }

            $path = $req.Url.AbsolutePath
            if ($path -eq "/ping") {
                $json = '{"ok":true,"platform":"windows-powershell","proxy":true,"cwd":"' + (($PWD.Path) -replace '\\','\\\\') + '"}'
                $buf = [System.Text.Encoding]::UTF8.GetBytes($json)
                $res.ContentType = "application/json; charset=utf-8"
                $res.OutputStream.Write($buf, 0, $buf.Length)
                $res.Close()
                continue
            }

            if ($path -eq "/" -or $path -eq "/monoai.html" -or $path -eq "/index.html") {
                if ($htmlPath -and (Test-Path $htmlPath)) {
                    $buf = [System.IO.File]::ReadAllBytes($htmlPath)
                    $res.ContentType = "text/html; charset=utf-8"
                    $res.OutputStream.Write($buf, 0, $buf.Length)
                } else {
                    $res.StatusCode = 404
                }
                $res.Close()
                continue
            }

            if ($path -eq "/proxy" -and $req.HttpMethod -eq "POST") {
                $reader = New-Object System.IO.StreamReader($req.InputStream, [System.Text.Encoding]::UTF8)
                $raw = $reader.ReadToEnd()
                $payload = $raw | ConvertFrom-Json
                $targetUrl = [string]$payload.url
                $method = if ($payload.method) { ([string]$payload.method).ToUpper() } else { "GET" }

                $webReq = [System.Net.HttpWebRequest]::Create($targetUrl)
                $webReq.Method = $method
                $webReq.Timeout = 120000
                $webReq.UserAgent = "MonoAI-Harness/3.7"

                if ($payload.headers) {
                    foreach ($prop in $payload.headers.PSObject.Properties) {
                        $hName = $prop.Name
                        $hVal = [string]$prop.Value
                        if ($hName -ieq "Content-Type") { $webReq.ContentType = $hVal }
                        elseif ($hName -ieq "Accept") { $webReq.Accept = $hVal }
                        elseif ($hName -ine "Origin") { $webReq.Headers.Add($hName, $hVal) }
                    }
                }

                if ($payload.body -ne $null -and $method -ne "GET") {
                    $bodyStr = if ($payload.body -is [string]) { $payload.body } else { ($payload.body | ConvertTo-Json -Depth 16 -Compress) }
                    $bodyBytes = [System.Text.Encoding]::UTF8.GetBytes($bodyStr)
                    $webReq.ContentLength = $bodyBytes.Length
                    $rs = $webReq.GetRequestStream()
                    $rs.Write($bodyBytes, 0, $bodyBytes.Length)
                    $rs.Close()
                }

                try {
                    $webResp = $webReq.GetResponse()
                    $res.StatusCode = [int]$webResp.StatusCode
                    $res.ContentType = if ($webResp.ContentType) { $webResp.ContentType } else { "application/json" }
                    $respStream = $webResp.GetResponseStream()
                    $respStream.CopyTo($res.OutputStream)
                    $respStream.Close()
                    $webResp.Close()
                } catch [System.Net.WebException] {
                    if ($_.Exception.Response) {
                        $errResp = $_.Exception.Response
                        $res.StatusCode = [int]$errResp.StatusCode
                        $res.ContentType = if ($errResp.ContentType) { $errResp.ContentType } else { "application/json" }
                        $es = $errResp.GetResponseStream()
                        $es.CopyTo($res.OutputStream)
                        $es.Close()
                        $errResp.Close()
                    } else {
                        $res.StatusCode = 502
                        $errJson = '{"error":{"message":"' + (($_.Exception.Message) -replace '"','\"') + '"}}'
                        $buf = [System.Text.Encoding]::UTF8.GetBytes($errJson)
                        $res.ContentType = "application/json"
                        $res.OutputStream.Write($buf, 0, $buf.Length)
                    }
                }
                $res.Close()
                continue
            }

            $res.StatusCode = 404
            $res.Close()
        } catch {
            try { $res.StatusCode = 500; $res.Close() } catch {}
        }
    }
} finally {
    $listener.Stop()
}
