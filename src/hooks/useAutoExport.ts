import { useCallback, useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { AutoExportRequest, ExportProgress } from '../types';

export function useAutoExport() {
  const [draftName, setDraftName] = useState('');
  const [outputPath, setOutputPath] = useState('');
  const [appType, setAppType] = useState<'capcut' | 'jianying'>('capcut');
  const [resolution, setResolution] = useState('1080P');
  const [framerate, setFramerate] = useState('30fps');
  const [timeout, setTimeout] = useState(1200);
  const [shutdownAfter, setShutdownAfter] = useState(false);
  const [shutdownDelay, setShutdownDelay] = useState(60);

  const [isExporting, setIsExporting] = useState(false);
  const [progress, setProgress] = useState<ExportProgress | null>(null);
  const [logs, setLogs] = useState<string[]>([]);

  const addLog = useCallback((msg: string) => {
    setLogs((prev) => [...prev, `[${new Date().toLocaleTimeString()}] ${msg}`]);
  }, []);

  const clearLogs = useCallback(() => {
    setLogs([]);
    setProgress(null);
  }, []);

  // Listen to export-progress events from Tauri backend
  useEffect(() => {
    const unlisten = listen<ExportProgress>('export-progress', (event) => {
      const p = event.payload;
      setProgress(p);

      if (p.message) {
        addLog(`[${p.status.toUpperCase()}] ${p.progress}% — ${p.message}`);
      }

      if (p.status === 'completed' || p.status === 'error') {
        setIsExporting(false);
      }
    });

    return () => {
      unlisten.then((fn) => fn());
    };
  }, [addLog]);

  const startExport = useCallback(async () => {
    if (isExporting) return;
    if (!draftName.trim()) {
      addLog('[ERROR] Nhập tên draft cần export!');
      return;
    }

    setIsExporting(true);
    setProgress(null);
    clearLogs();
    addLog(`[START] Bắt đầu export "${draftName}"...`);
    addLog(`[INFO] App: ${appType} | Res: ${resolution} | FPS: ${framerate}`);

    try {
      const request: AutoExportRequest = {
        draft_name: draftName.trim(),
        output_path: outputPath.trim() || undefined,
        app_type: appType,
        resolution,
        framerate,
        timeout,
        shutdown_after: shutdownAfter,
        shutdown_delay: shutdownDelay,
      };

      const result = await invoke<string>('auto_export', { request });
      addLog(`[DONE] Export hoàn tất: ${result}`);
    } catch (err: any) {
      addLog(`[ERROR] ${err}`);
      setIsExporting(false);
    }
  }, [draftName, outputPath, appType, resolution, framerate, timeout, shutdownAfter, shutdownDelay, isExporting, addLog, clearLogs]);

  const cancelExport = useCallback(async () => {
    try {
      const result = await invoke<string>('cancel_export');
      addLog(`[CANCEL] ${result}`);
      setIsExporting(false);
    } catch (err: any) {
      addLog(`[ERROR] Không thể hủy: ${err}`);
    }
  }, [addLog]);

  const shutdownSystem = useCallback(async () => {
    try {
      const result = await invoke<string>('shutdown_system', { delaySeconds: shutdownDelay });
      addLog(`[SHUTDOWN] ${result}`);
    } catch (err: any) {
      addLog(`[ERROR] ${err}`);
    }
  }, [shutdownDelay, addLog]);

  const cancelShutdown = useCallback(async () => {
    try {
      const result = await invoke<string>('cancel_shutdown');
      addLog(`[CANCEL] ${result}`);
    } catch (err: any) {
      addLog(`[ERROR] ${err}`);
    }
  }, [addLog]);

  return {
    // State
    draftName, setDraftName,
    outputPath, setOutputPath,
    appType, setAppType,
    resolution, setResolution,
    framerate, setFramerate,
    timeout, setTimeout,
    shutdownAfter, setShutdownAfter,
    shutdownDelay, setShutdownDelay,
    isExporting,
    progress,
    logs,
    // Actions
    startExport,
    cancelExport,
    shutdownSystem,
    cancelShutdown,
    clearLogs,
  };
}
