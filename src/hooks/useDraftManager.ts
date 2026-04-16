import { useCallback, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import type { DraftInfo } from '../types';

/**
 * Reads draft_meta_info.json files by scanning the draft folder
 * and returns structured draft information.
 * Uses the Rust scan commands since we already have filesystem access.
 */
export function useDraftManager(draftFolder: string) {
  const [drafts, setDrafts] = useState<DraftInfo[]>([]);
  const [isLoading, setIsLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const scanDrafts = useCallback(async () => {
    if (!draftFolder) {
      setError('Chưa chọn thư mục CapCut Draft');
      return;
    }

    setIsLoading(true);
    setError(null);

    try {
      // Use detect_projects to find the real draft path
      const result = await invoke<DraftInfo[]>('scan_drafts', { draftFolder });
      setDrafts(result);
    } catch {
      // Fallback: the backend might not have scan_drafts yet
      // In that case we'll handle it gracefully
      setDrafts([]);
      setError('Chưa kết nối được backend. Hãy dùng nút Refresh sau khi build.');
    } finally {
      setIsLoading(false);
    }
  }, [draftFolder]);

  const deleteDraft = useCallback(async (folderPath: string) => {
    try {
      await invoke('delete_draft', { folderPath });
      setDrafts((prev) => prev.filter((d) => d.folder_path !== folderPath));
    } catch (err: any) {
      setError(`Không thể xóa draft: ${err}`);
    }
  }, []);

  const deleteAllDrafts = useCallback(async () => {
    try {
      for (const draft of drafts) {
        await invoke('delete_draft', { folderPath: draft.folder_path });
      }
      setDrafts([]);
    } catch (err: any) {
      setError(`Lỗi xóa draft: ${err}`);
    }
  }, [drafts]);

  return {
    drafts,
    isLoading,
    error,
    scanDrafts,
    deleteDraft,
    deleteAllDrafts,
  };
}
