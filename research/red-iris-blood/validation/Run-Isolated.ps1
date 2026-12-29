# Optional lab replay only. Read SETUP.md first.
Set-Location (Join-Path $PSScriptRoot 'Host')
$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Windows.Forms
foreach($lib in 'NLog','Newtonsoft.Json','Lively.Models','Lively.Common','Lively'){[void][Reflection.Assembly]::LoadFrom("$pwd/$lib.dll")}
$t=[Lively.Core.Wallpapers.ExtPrograms]
$ctor=$t.GetConstructors()[0]
$lm=$ctor.GetParameters()[1].ParameterType
$info=$lm.GetProperty('LivelyInfo').PropertyType
Add-Type -Path "$pwd/Isolation.cs"
[void][Lab]::SetThreadDpiAwarenessContext(-4)
[Lab]::Start()
function Start-LabEye($folder,$params){
 $dir=(Resolve-Path "../$folder").Path
 $model=[Lively.Models.LibraryModel]::new()
 $model.LivelyInfo=[Newtonsoft.Json.JsonConvert]::DeserializeObject((Get-Content "$dir/LivelyInfo.json" -Raw),$info)
 $model.LivelyInfo.Arguments=$params
 $script:player=[Lively.Core.Wallpapers.ExtPrograms]::new("$dir/$($model.LivelyInfo.FileName)",$model,[Lively.Models.DisplayMonitor]::new(),10000)
 $job=$player.ShowAsync()
 if(!$job.Wait(15000)){ throw 'launch timed out' }
 $script:h=$player.Handle
 $script:eyeId=$player.Pid
 if(!$eyeId -or ![Lab]::Attach($h)){throw 'no embedded player'}
 "Embedded $folder pid=$eyeId hwnd=$h parent=$([Lab]::GetParent($h))"
}
function Stop-LabEye{
 if($eyeId){
 $p=Get-Process -Id $eyeId -ErrorAction SilentlyContinue
 if($p){[void][Lab]::PostMessage($h,16,0,0);if(!$p.WaitForExit(3000)){$player.Terminate();throw 'WM_CLOSE failed'};"Exit $($p.ExitCode)"}
 }
 if($player){$player.Dispose()}
}
function Save-Window($handle,$name){
 if(!$handle){throw 'No 3840 window'}
 $bmp=[Drawing.Bitmap]::new(3840,2400)
 $g=[Drawing.Graphics]::FromImage($bmp)
 $dc=$g.GetHdc()
 try{[Lab]::PrintWindow($handle,$dc,3)}finally{$g.ReleaseHdc($dc);$g.Dispose()}
 $bmp.Save("$pwd/$name.png",[Drawing.Imaging.ImageFormat]::Png)
 $bmp.GetThumbnailImage(768,480,$null,[IntPtr]::Zero).Save("$pwd/$name.jpg",[Drawing.Imaging.ImageFormat]::Jpeg)
 $bmp.Dispose()
}
Add-Type -Path "$pwd/Display.cs"
$env:TEMP="$pwd"
$env:TMP="$pwd"
foreach($folder in 'RustControl','InstallFinal'){
 try{
 Start-LabEye $folder '--probe'
 [void][Display]::SetWindowPos([Lab]::Parent,0,-24,-16,3840,2400,0x50)
 Start-Sleep -Seconds 3
 $p=Get-Process -Id $eyeId
 $base=$p.CPU
 $clock=[Diagnostics.Stopwatch]::StartNew()
 $rows=Get-Counter '\GPU Engine(*)\Utilization Percentage','\GPU Process Memory(*)\Shared Usage','\GPU Process Memory(*)\Dedicated Usage' -MaxSamples 12 -SampleInterval 1 -ErrorAction SilentlyContinue|ForEach-Object {
 $samples=$_.CounterSamples|Where-Object {$_.InstanceName -like "pid_${eyeId}_*"}
 $pr=Get-Process -Id $eyeId
 [pscustomobject]@{
 seconds=$clock.Elapsed.TotalSeconds
 cpu=$pr.CPU-$base
 ws=$pr.WorkingSet64/1MB
 private=$pr.PrivateMemorySize64/1MB
 gpu=($samples|Where-Object Path -like '*engtype_3d)*'|Measure-Object CookedValue -Sum).Sum
 shared=($samples|Where-Object Path -like '*shared usage'|Measure-Object CookedValue -Sum).Sum/1MB
 dedicated=($samples|Where-Object Path -like '*dedicated usage'|Measure-Object CookedValue -Sum).Sum/1MB
 }
 }
 $rows|Export-Csv "$folder.csv"
 $rows[-1]|Format-List
 Save-Window $h "$folder-visible"
 [Lab]::Motion($h)
 [Lab]::Buttons($h)
 Start-Sleep -Milliseconds 160
 Save-Window $h "$folder-wave"
 Start-Sleep 2
 [void][Lab]::ShowWindowAsync($h,0)
 Start-Sleep 1
 $sleepCPU=(Get-Process -Id $eyeId).CPU
 Start-Sleep 2
 "Hidden CPU seconds $(((Get-Process -Id $eyeId).CPU)-$sleepCPU)"
 [void][Lab]::ShowWindowAsync($h,4)
 Start-Sleep 2
 }finally{[void][Display]::SetWindowPos([Lab]::Parent,0,-5000,0,3840,2400,0x50);Stop-LabEye}
 if($folder -eq 'RustControl'){Get-Content RedRaptor-frames.csv -Tail 2}else{Get-Content ../InstallFinal/blood-frames.csv -Tail 2}
}

