import { useCallback, useEffect, useRef, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type {
  AutoExportRequest,
  DraftInfo,
  ExportProgress,
  ExportQueueItem,
} from '../types';

const DEFAULT_RECENT_LIMIT = 10;

function makeQueueId(draft: DraftInfo) {
  return `${draft.id}::${draft.folder_path}`;
}

function makeQueueItem(draft: DraftInfo): ExportQueueItem {
  return {
    ...draft,
    queue_id: makeQueueId(draft),
    status: 'queued',
  };
}

function sanitizeFileName(input: string) {
  const cleaned = input.trim().replace(/[<>:"/\\|?*\u0000-\u001F]/g, '_');
  return cleaned || 'draft-export';
}

function buildOutputFilePath(
  outputFolder: string,
  draftName: string,
  usedNames: Map<string, number>,
) {
  const folder = outputFolder.trim().replace(/[\\/]+$/, '');
  if (!folder) {
    return undefined;
  }

  const baseName = sanitizeFileName(draftName);
  const currentCount = usedNames.get(baseName) ?? 0;
  usedNames.set(baseName, currentCount + 1);

  const finalName = currentCount === 0 ? baseName : `${baseName}-${currentCount + 1}`;
  return `${folder}\\${finalName}.mp4`;
}

function findDuplicateNames(items: ExportQueueItem[]) {
  const counts = new Map<string, number>();
  for (const item of items) {
    const key = item.name.trim().toLowerCase();
    counts.set(key, (counts.get(key) ?? 0) + 1);
  }

  return items
    .filter((item) => (counts.get(item.name.trim().toLowerCase()) ?? 0) > 1)
    .map((item) => item.name)
    .filter((name, index, list) => list.indexOf(name) === index);
}

export function useAutoExport() {
  const [queue, setQueue] = useState<ExportQueueItem[]>([]);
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
  const [currentDraftName, setCurrentDraftName] = useState('');
  const [currentIndex, setCurrentIndex] = useState(0);
  const [totalItems, setTotalItems] = useState(0);

  const cancelRequestedRef = useRef(false);
  const currentQueueIdRef = useRef<string | null>(null);
  const currentDraftNameRef = useRef('');
  const currentIndexRef = useRef(0);
  const totalItemsRef = useRef(0);
  const lastOutputPathRef = useRef('');

  const addLog = useCallback((msg: string) => {
    setLogs((prev) => [...prev, `[${new Date().toLocaleTimeString()}] ${msg}`]);
  }, []);

  const clearLogs = useCallback(() => {
    setLogs([]);
    setProgress(null);
  }, []);

  const patchQueueItem = useCallback((queueId: string, patch: Partial<ExportQueueItem>) => {
    setQueue((prev) =>
      prev.map((item) => (item.queue_id === queueId ? { ...item, ...patch } : item)),
    );
  }, []);

  const replaceQueue = useCallback((drafts: DraftInfo[]) => {
    setQueue(drafts.map(makeQueueItem));
  }, []);

  const loadQueueFromDrafts = useCallback((drafts: DraftInfo[]) => {
    replaceQueue(drafts);
  }, [replaceQueue]);

  const loadRecentQueueFromDrafts = useCallback((drafts: DraftInfo[]) => {
    replaceQueue(drafts.slice(0, DEFAULT_RECENT_LIMIT));
  }, [replaceQueue]);

  const enqueueDraft = useCallback((draft: DraftInfo) => {
    setQueue((prev) => {
      const queueId = makeQueueId(draft);
      if (prev.some((item) => item.queue_id === queueId)) {
        return prev;
      }
      return [...prev, makeQueueItem(draft)];
    });
  }, []);

  const removeFromQueue = useCallback((queueId: string) => {
    setQueue((prev) => prev.filter((item) => item.queue_id !== queueId));
  }, []);

  const clearQueue = useCallback(() => {
    setQueue([]);
  }, []);

  const duplicateDraftNames = findDuplicateNames(queue);

  useEffect(() => {
    const unlisten = listen<ExportProgress>('export-progress', (event) => {
      const payload = event.payload;
      const batchPrefix =
        currentDraftNameRef.current && totalItemsRef.current > 0
          ? `Video ${currentIndexRef.current}/${totalItemsRef.current}: ${currentDraftNameRef.current}`
          : '';
      const mergedMessage = payload.message
        ? batchPrefix
          ? `${batchPrefix} • ${payload.message}`
          : payload.message
        : batchPrefix || undefined;

      if (payload.output_path) {
        lastOutputPathRef.current = payload.output_path;
      }

      setProgress({
        ...payload,
        message: mergedMessage,
      });

      if (mergedMessage) {
        addLog(`[${payload.status.toUpperCase()}] ${payload.progress}% - ${mergedMessage}`);
      }
    });

    return () => {
      unlisten.then((fn) => fn());
    };
  }, [addLog]);

  const startExport = useCallback(async () => {
    if (isExporting) {
      return;
    }

    if (queue.length === 0) {
      addLog('[ERROR] Chưa có draft nào trong hàng đợi export.');
      return;
    }

    if (duplicateDraftNames.length > 0) {
      addLog(
        `[ERROR] Có draft trùng tên trong hàng đợi: ${duplicateDraftNames.join(', ')}. Hãy đổi tên hoặc bỏ bớt trước khi export.`,
      );
      return;
    }

    cancelRequestedRef.current = false;
    currentQueueIdRef.current = null;
    currentDraftNameRef.current = '';
    currentIndexRef.current = 0;
    totalItemsRef.current = queue.length;
    lastOutputPathRef.current = '';

    setIsExporting(true);
    clearLogs();
    setCurrentIndex(0);
    setCurrentDraftName('');
    setTotalItems(queue.length);
    setProgress({
      status: 'preparing',
      progress: 0,
      message: `Chuẩn bị export ${queue.length} draft`,
    });
    setQueue((prev) =>
      prev.map((item) => ({
        ...item,
        status: 'queued',
        message: '',
        output_path: undefined,
      })),
    );

    addLog(`[START] Bắt đầu batch export ${queue.length} draft.`);
    addLog(`[INFO] App: ${appType} | Độ phân giải: ${resolution} | FPS: ${framerate}`);

    const usedNames = new Map<string, number>();
    let successCount = 0;

    try {
      for (let index = 0; index < queue.length; index += 1) {
        const item = queue[index];

        if (cancelRequestedRef.current) {
          break;
        }

        const exportIndex = index + 1;
        currentQueueIdRef.current = item.queue_id;
        currentDraftNameRef.current = item.name;
        currentIndexRef.current = exportIndex;
        lastOutputPathRef.current = '';

        setCurrentIndex(exportIndex);
        setCurrentDraftName(item.name);
        patchQueueItem(item.queue_id, {
          status: 'running',
          message: `Đang export ${exportIndex}/${queue.length}`,
        });
        setProgress({
          status: 'preparing',
          progress: 0,
          message: `Video ${exportIndex}/${queue.length}: ${item.name}`,
        });
        addLog(`[QUEUE] ${exportIndex}/${queue.length} • ${item.name}`);

        const request: AutoExportRequest = {
          draft_name: item.name.trim(),
          draft_rank: exportIndex,
          output_path: buildOutputFilePath(outputPath, item.name, usedNames),
          app_type: appType,
          resolution,
          framerate,
          timeout,
          shutdown_after: false,
          shutdown_delay: shutdownDelay,
        };

        try {
          const result = await invoke<string>('auto_export', { request });

          if (cancelRequestedRef.current) {
            patchQueueItem(item.queue_id, {
              status: 'cancelled',
              message: 'Đã hủy',
            });
            break;
          }

          const finalOutputPath = lastOutputPathRef.current || result || undefined;
          patchQueueItem(item.queue_id, {
            status: 'completed',
            message: 'Đã export xong',
            output_path: finalOutputPath,
          });
          addLog(
            finalOutputPath
              ? `[DONE] ${item.name} -> ${finalOutputPath}`
              : `[DONE] ${item.name}`,
          );
          successCount += 1;
        } catch (error: any) {
          if (cancelRequestedRef.current) {
            patchQueueItem(item.queue_id, {
              status: 'cancelled',
              message: 'Đã hủy',
            });
            addLog(`[CANCEL] Đã dừng ở "${item.name}".`);
            break;
          }

          const message = String(error);
          patchQueueItem(item.queue_id, {
            status: 'error',
            message,
          });
          addLog(`[ERROR] ${item.name}: ${message}`);
          setProgress({
            status: 'error',
            progress: 0,
            message: `Dừng hàng đợi tại ${item.name}`,
          });
          return;
        }
      }

      if (cancelRequestedRef.current) {
        setProgress({
          status: 'error',
          progress: 0,
          message: 'Đã hủy batch export',
        });
        addLog('[CANCEL] Batch export đã được hủy.');
        return;
      }

      if (successCount === queue.length) {
        setProgress({
          status: 'completed',
          progress: 100,
          message: `Đã export xong ${successCount}/${queue.length} draft`,
        });
        addLog(`[DONE] Batch export hoàn tất ${successCount}/${queue.length} draft.`);

        if (shutdownAfter) {
          const result = await invoke<string>('shutdown_system', {
            delaySeconds: shutdownDelay,
          });
          addLog(`[SHUTDOWN] ${result}`);
          setProgress({
            status: 'shutting_down',
            progress: 100,
            message: `Máy sẽ tắt sau ${shutdownDelay} giây`,
          });
        }
      }
    } finally {
      setIsExporting(false);
      currentQueueIdRef.current = null;
      currentDraftNameRef.current = '';
      currentIndexRef.current = 0;
    }
  }, [
    appType,
    clearLogs,
    duplicateDraftNames,
    isExporting,
    outputPath,
    patchQueueItem,
    queue,
    resolution,
    shutdownAfter,
    shutdownDelay,
    timeout,
    framerate,
    addLog,
  ]);

  const cancelExport = useCallback(async () => {
    cancelRequestedRef.current = true;

    if (currentQueueIdRef.current) {
      patchQueueItem(currentQueueIdRef.current, {
        status: 'cancelled',
        message: 'Đang hủy...',
      });
    }

    try {
      const result = await invoke<string>('cancel_export');
      addLog(`[CANCEL] ${result}`);
    } catch (error: any) {
      addLog(`[ERROR] Không thể hủy export: ${error}`);
    }
  }, [addLog, patchQueueItem]);

  const cancelShutdown = useCallback(async () => {
    try {
      const result = await invoke<string>('cancel_shutdown');
      addLog(`[CANCEL] ${result}`);
    } catch (error: any) {
      addLog(`[ERROR] ${error}`);
    }
  }, [addLog]);

  return {
    queue,
    outputPath,
    setOutputPath,
    appType,
    setAppType,
    resolution,
    setResolution,
    framerate,
    setFramerate,
    timeout,
    setTimeout,
    shutdownAfter,
    setShutdownAfter,
    shutdownDelay,
    setShutdownDelay,
    isExporting,
    progress,
    logs,
    currentDraftName,
    currentIndex,
    totalItems,
    duplicateDraftNames,
    loadQueueFromDrafts,
    loadRecentQueueFromDrafts,
    enqueueDraft,
    removeFromQueue,
    clearQueue,
    startExport,
    cancelExport,
    cancelShutdown,
    clearLogs,
  };
}
