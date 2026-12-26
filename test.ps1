$ErrorActionPreference='Stop'
$exe=Join-Path $PSScriptRoot 'target\release\system-pulse.exe'
$log=Join-Path $PSScriptRoot 'smoke.log'
$before=if(Test-Path $log){@(Get-Content $log).Count}else{0}
$started=Get-Date
$p=Start-Process $exe -WorkingDirectory $PSScriptRoot -ArgumentList '--smoke' -PassThru
if (!$p.WaitForExit(35000)) {throw 'Smoke test timed out'}
$rows=@(Get-Content $log | Select-Object -Skip $before)
$rows
if($rows.Count -ne 17 -or ($rows -match 'inside=false')){throw 'Bounds test failed'}
$states='false true 1','false true 1','false false 1','true false 1','true true 1','true false 1','true false 0','true false 1'
$states+='true false 1'
$states+=@('true true 1')*8
for($i=0;$i -lt 17;$i++){
 $d,$e,$v=$states[$i].Split(' ')
 if(!$rows[$i].Contains("dock=$d expanded=$e visible=$v inside=true")){throw "Layout mismatch at $i"}
}
if(!($rows -match 'load: \[Some.+memory: "[0-9]')){throw 'No CPU or memory data'}
foreach($name in @('panel','appearance','detached-0','detached-1','detached-2') + (0..7 | ForEach-Object {"style-$_"})){
 if((Get-Item (Join-Path $PSScriptRoot "$name.bmp")).LastWriteTime -lt $started){throw "Missing preview $name"}
}
'PASS'
