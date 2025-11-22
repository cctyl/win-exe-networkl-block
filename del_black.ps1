# 删除所有 DisplayName 以 "Block Outbound:" 开头的防火墙规则
Get-NetFirewallRule | Where-Object { $_.DisplayName -like "Block Outbound:*" } | Remove-NetFirewallRule -Confirm:$false
Write-Host "已删除所有 'Block Outbound:' 规则。" -ForegroundColor Green