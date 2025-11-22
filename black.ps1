# ================== 配置区域 ==================
$TargetFolder = "D:\download\FH5"  # <<< 修改为你的目标文件夹路径
$Recursive = $true  # $true 表示包含子文件夹，$false 仅当前目录
# =============================================

# 检查是否以管理员运行
$CurrentPrincipal = New-Object Security.Principal.WindowsPrincipal([Security.Principal.WindowsIdentity]::GetCurrent())
if (-not $CurrentPrincipal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    Write-Error "此脚本必须以管理员身份运行！"
    Read-Host "按任意键退出..."
    exit 1
}

# 检查文件夹是否存在
if (-not (Test-Path $TargetFolder)) {
    Write-Error "目标文件夹不存在：$TargetFolder"
    exit 1
}

# 获取所有 .exe 文件
$ExeFiles = Get-ChildItem -Path $TargetFolder -Filter *.exe -Recurse:$Recursive -File | ForEach-Object { $_.FullName }

if ($ExeFiles.Count -eq 0) {
    Write-Host "在 $TargetFolder 中未找到任何 .exe 文件。" -ForegroundColor Yellow
    exit 0
}

Write-Host "发现 $($ExeFiles.Count) 个 .exe 文件，正在为它们创建防火墙阻止规则..." -ForegroundColor Green

$Processed = 0
$Skipped = 0

foreach ($ExePath in $ExeFiles) {
    $RuleName = "Block Outbound: $((Get-Item $ExePath).Name)"

    # 检查是否已存在同名规则
    if (Get-NetFirewallRule -DisplayName $RuleName -ErrorAction SilentlyContinue) {
        Write-Host "跳过已存在的规则: $RuleName" -ForegroundColor Gray
        $Skipped++
        continue
    }

    try {
        New-NetFirewallRule `
            -DisplayName $RuleName `
            -Direction Outbound `
            -Program $ExePath `
            -Action Block `
            -Enabled True `
            -Profile Any `
            -Description "阻止 $ExePath 联网"

        Write-Host "? 已创建阻止规则: $RuleName" -ForegroundColor Green
        $Processed++
    }
    catch {
        Write-Warning "? 创建规则失败 ($RuleName): $($_.Exception.Message)"
    }
}

Write-Host "`n? 完成！成功创建 $Processed 个规则，跳过 $Skipped 个已存在的规则。" -ForegroundColor Cyan
Write-Host "提示：你可以在 'Windows Defender 防火墙' -> '高级设置' 中查看和管理这些规则。" -ForegroundColor Yellow

Read-Host "按任意键退出..."