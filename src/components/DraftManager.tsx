import { useEffect } from 'react';
import { useDraftManager } from '../hooks/useDraftManager';

interface DraftManagerProps {
  draftFolder: string;
}

function formatDuration(us: number): string {
  const totalSec = Math.floor(us / 1_000_000);
  const m = Math.floor(totalSec / 60);
  const s = totalSec % 60;
  return `${m}:${s.toString().padStart(2, '0')}`;
}

function formatDate(microseconds: number): string {
  if (microseconds <= 0) return '—';
  // CapCut uses microseconds for timestamps
  const ms = microseconds > 1e12 ? microseconds / 1000 : microseconds;
  const date = new Date(ms);
  return date.toLocaleDateString('vi-VN', {
    day: '2-digit',
    month: '2-digit',
    year: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  });
}

export function DraftManager({ draftFolder }: DraftManagerProps) {
  const dm = useDraftManager(draftFolder);

  useEffect(() => {
    if (draftFolder) {
      dm.scanDrafts();
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [draftFolder]);

  return (
    <div className="draft-manager">
      <div className="draft-manager-header">
        <div className="draft-manager-title-row">
          <span className="draft-manager-icon">🗂</span>
          <div>
            <h2 className="draft-manager-title">Draft Manager</h2>
            <p className="draft-manager-subtitle">
              {draftFolder || 'Chưa chọn thư mục Draft'}
              {dm.drafts.length > 0 && ` · ${dm.drafts.length} draft`}
            </p>
          </div>
        </div>
        <div className="draft-manager-actions-top">
          <button
            className="btn btn-dm-refresh"
            onClick={dm.scanDrafts}
            disabled={dm.isLoading}
          >
            {dm.isLoading ? '⏳ Đang quét...' : '🔄 Refresh'}
          </button>
          {dm.drafts.length > 0 && (
            <button
              className="btn btn-dm-delete-all"
              onClick={() => {
                if (confirm('Xóa TẤT CẢ draft? Hành động này không thể hoàn tác!')) {
                  dm.deleteAllDrafts();
                }
              }}
            >
              🗑️ Xóa tất cả
            </button>
          )}
        </div>
      </div>

      {dm.error && (
        <div className="dm-error-banner">
          ⚠️ {dm.error}
        </div>
      )}

      {dm.drafts.length === 0 && !dm.isLoading && !dm.error && (
        <div className="dm-empty">
          <div className="dm-empty-icon">📂</div>
          <h3>Chưa có draft nào</h3>
          <p>Tạo project ở tab Builder hoặc nhấn Refresh để quét lại.</p>
        </div>
      )}

      <div className="dm-grid">
        {dm.drafts.map((draft) => (
          <div key={draft.id} className="dm-card">
            <div className="dm-card-cover">
              {draft.cover_path ? (
                <img
                  src={`https://asset.localhost/${draft.cover_path}`}
                  alt={draft.name}
                  onError={(e) => {
                    (e.target as HTMLImageElement).style.display = 'none';
                  }}
                />
              ) : (
                <div className="dm-card-cover-placeholder">🎬</div>
              )}
            </div>
            <div className="dm-card-body">
              <div className="dm-card-name">{draft.name}</div>
              <div className="dm-card-meta">
                <span>⏱ {formatDuration(draft.duration_us)}</span>
                <span>📅 {formatDate(draft.modified)}</span>
              </div>
            </div>
            <button
              className="dm-card-delete"
              onClick={() => {
                if (confirm(`Xóa "${draft.name}"?`)) {
                  dm.deleteDraft(draft.folder_path);
                }
              }}
              title="Xóa draft"
            >✕</button>
          </div>
        ))}
      </div>
    </div>
  );
}
