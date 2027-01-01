@echo off
REM installer/RemoveService.cmd v0.1.0
REM 幂等清理本工具自建的重启兜底计划任务（docs/ARCHITECTURE.md §9.3、§12）。
REM 仅操作 "\rust-uninstaller\PendingDeleteCleanup"，不触碰其他计划任务、服务或用户数据。
setlocal
set "TASK_NAME=\rust-uninstaller\PendingDeleteCleanup"
schtasks /query /tn "%TASK_NAME%" >nul 2>&1
if not errorlevel 1 (
    schtasks /delete /tn "%TASK_NAME%" /f >nul 2>&1
)
endlocal
exit /b 0
