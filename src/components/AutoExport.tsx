import { useEffect, useRef, useMemo, useState } from 'react';
import { useAutoExport } from '../hooks/useAutoExport';
import { useDraftManager } from '../hooks/useDraftManager';

import pepeExportIdle from '../assets/pepe_export_idle.png';
import pepeExportRunning from '../assets/pepe_export_running.png';
import pepeExportDone from '../assets/pepe_export_done.png';
import pepeRocket from '../assets/pepe_rocket.png';
import pepeSmug from '../assets/pepe_smug.png';
import pepeCool from '../assets/pepe_cool.png';
import pepeAngry from '../assets/pepe_angry.png';
import pepeThink from '../assets/pepe_think.png';
import pepeHappy from '../assets/pepe_happy.png';
import pepeTrash from '../assets/pepe_trash.png';

const P = ({ src, alt }: { src: string; alt: string }) => (
  <img src={src} alt={alt} className="pepe-label-icon" />
);

const RESOLUTIONS = ['720P', '1080P', '2K', '4K'];
const FRAMERATES = ['24fps', '30fps', '60fps'];

const PEPE_IDLE_QUOTES = [
  'Chờ gì nữa mà không bấm export đi bro... 😴',
  'Pepe ngồi đây chờ mốc meo luôn rồi nè...',
  'Hàng đợi trống trơn, buồn quá trời buồn 🐸',
  'Export đi cho Pepe còn đi ngủ...',
  'Bấm đi bro, đừng để Pepe chờ thêm nữa 😤',
  'Pepe sẵn sàng xuất video, còn bạn thì sao?',
  'Ngáp quá... có gì export không ta? 🥱',
  '*ngồi gãi đầu chờ draft*',
];

const PEPE_RUNNING_QUOTES = [
  'AAAAGH đang render kìa đừng tắt máy!!! 😱',
  'Pepe đang dồn hết CPU vào render cho bạn đó 🔥',
  'Mồ hôi mồ kê chảy ròng ròng... 💦',
  'Export hoài export mãi... khi nào mới xong?!',
  'ĐỪNG ĐỤNG VÀO MÁY TÍNH!!! 🚨',
  'Pepe đang cháy máy cho bạn đó, biết ơn đi 😤',
  'CPU 100%... fan quay vù vù... Pepe stress quá!',
  'Render ơi là render... đời Pepe sao buồn thế 🫠',
];

const PEPE_DONE_QUOTES = [
  'EZ GG! Export xong rồi bro, quá dễ! 😎🏆',
  'Pepe thần thánh đã hoàn thành sứ mệnh! 🐸✨',
  'Video ngon lành cành đào, cảm ơn Pepe đi! 💰',
  'Xong hết rồi! Pepe giờ đi flex thôi 💪😎',
  'VICTORY ROYALE! Export hoàn tất! 🎉',
  'Quá bự bro! Pepe carry cả team! 🏅',
  'Ai bảo Pepe không làm được? HÃY TAG HẮN VÀO! 🐸🔥',
  'Done deal! Pepe pha render cực phẩm 🤌',
];

const PEPE_EXPORT_TOOLTIPS = [
  '🐸 Bấm đi, ngại gì!',
  '🐸 Export thôi bro!',
  '🐸 Cho nó chạy đê!',
  '🐸 YOLO nhấn đi!',
  '🐸 Let Pepe cook! 🍳',
  '🐸 Render time baby!',
  '🐸 Trust the Pepe!',
  '🐸 EZ export EZ life!',
];

function getExportPepeState(isExporting: boolean, progressStatus?: string) {
  if (isExporting) return 'running';
  if (progressStatus === 'completed') return 'done';
  return 'idle';
}

function getExportPepeImage(state: 'idle' | 'running' | 'done') {
  switch (state) {
    case 'running': return pepeExportRunning;
    case 'done': return pepeExportDone;
    default: return pepeExportIdle;
  }
}

function getExportPepeQuote(state: 'idle' | 'running' | 'done') {
  const quotes =
    state === 'running' ? PEPE_RUNNING_QUOTES :
    state === 'done' ? PEPE_DONE_QUOTES :
    PEPE_IDLE_QUOTES;
  return quotes[Math.floor(Math.random() * quotes.length)];
}

interface AutoExportProps {
  draftFolder: string;
}

function formatDuration(us: number) {
  const totalSec = Math.floor(us / 1_000_000);
  const minutes = Math.floor(totalSec / 60);
  const seconds = totalSec % 60;
  return `${minutes}:${seconds.toString().padStart(2, '0')}`;
}

function formatDate(timestamp: number) {
  if (!timestamp) {
    return '—';
  }

  const ms = timestamp > 1e12 ? timestamp / 1000 : timestamp * 1000;
  return new Date(ms).toLocaleString('vi-VN', {
    day: '2-digit',
    month: '2-digit',
    year: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  });
}

export function AutoExport({ draftFolder }: AutoExportProps) {
  const exp = useAutoExport();
  const dm = useDraftManager(draftFolder);
  const logRef = useRef<HTMLDivElement>(null);
  const [showConfirm, setShowConfirm] = useState(false);

  useEffect(() => {
    if (draftFolder) {
      dm.scanDrafts();
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [draftFolder]);

  useEffect(() => {
    if (logRef.current) {
      logRef.current.scrollTop = logRef.current.scrollHeight;
    }
  }, [exp.logs]);

  const progressPercent = exp.progress?.progress ?? 0;
  const queueIds = new Set(exp.queue.map((item) => item.queue_id));
  const canStart =
    exp.queue.length > 0 && exp.duplicateDraftNames.length === 0 && !exp.isExporting;

  const pepeState = getExportPepeState(exp.isExporting, exp.progress?.status);
  const pepeImg = getExportPepeImage(pepeState);
  // eslint-disable-next-line react-hooks/exhaustive-deps
  const pepeQuote = useMemo(() => getExportPepeQuote(pepeState), [pepeState]);
  const pepeAnim =
    pepeState === 'running' ? 'export-pepe-panic' :
    pepeState === 'done' ? 'export-pepe-victory' :
    'export-pepe-chill';

  return (
    <div className="export-panel">
      {/* Pepe Export Mascot 🐸 */}
      <div className={`export-pepe-mascot ${pepeState}`}>
        <div className="export-pepe-glow" />
        <img
          src={pepeImg}
          alt="Pepe Export"
          className={`export-pepe-img ${pepeAnim}`}
        />
        <div className="export-pepe-info">
          <span className="export-pepe-state-label">
            {pepeState === 'running' && '🔥 ĐANG RENDER...'}
            {pepeState === 'done' && '🏆 HOÀN TẤT!'}
            {pepeState === 'idle' && '🐸 Pepe chờ lệnh'}
          </span>
          <span className="export-pepe-quote">{pepeQuote}</span>
        </div>
        {exp.isExporting && (
          <div className="export-status-badge exporting">
            <span className="pulse-dot" />
            Đang export batch...
          </div>
        )}
      </div>

      {!draftFolder && (
        <div className="dm-error-banner">
          ⚠️ Chưa chọn thư mục CapCut Draft ở tab Builder nên Auto Export chưa thể quét danh sách.
        </div>
      )}

      {dm.error && (
        <div className="dm-error-banner">
          ⚠️ {dm.error}
        </div>
      )}

      {exp.duplicateDraftNames.length > 0 && (
        <div className="export-warning-banner">
          ⚠️ Có draft trùng tên trong hàng đợi: {exp.duplicateDraftNames.join(', ')}.
          Script export hiện vẫn tìm theo tên draft, nên bạn cần bỏ bớt hoặc đổi tên để tránh click nhầm.
        </div>
      )}

      <div className="export-body">
        <div className="export-settings">
          <div className="export-field">
            <div className="export-source-row">
              <div>
                <label className="export-label"><P src={pepeSmug} alt="smug" /> Nguồn từ Draft Manager</label>
                <div className="export-source-note">
                  {draftFolder
                    ? `${dm.drafts.length} draft đang có trong máy`
                    : 'Chưa có đường dẫn draft'}
                </div>
              </div>
              <div className="export-source-actions">
                <button
                  type="button"
                  className="export-chip"
                  onClick={dm.scanDrafts}
                  disabled={dm.isLoading || !draftFolder}
                >
                  {dm.isLoading ? 'Đang quét...' : 'Refresh'}
                </button>
                <button
                  type="button"
                  className="export-chip"
                  onClick={() => exp.loadRecentQueueFromDrafts(dm.drafts)}
                  disabled={dm.drafts.length === 0 || exp.isExporting}
                >
                  Tải 10 mới
                </button>
                <button
                  type="button"
                  className="export-chip"
                  onClick={() => exp.loadQueueFromDrafts(dm.drafts)}
                  disabled={dm.drafts.length === 0 || exp.isExporting}
                >
                  Tải tất cả
                </button>
              </div>
            </div>
          </div>

          <div className="export-field">
            <label className="export-label">
              <P src={pepeHappy} alt="happy" /> Hàng đợi export ({exp.queue.length})
            </label>
            <div className="export-queue-list">
              {exp.queue.length === 0 ? (
                <div className="export-queue-empty">
                  Chưa có draft nào trong hàng đợi. Hãy tải từ Draft Manager hoặc bấm dấu cộng ở danh sách bên phải.
                </div>
              ) : (
                exp.queue.map((item, index) => (
                  <div key={item.queue_id} className={`export-queue-item ${item.status}`}>
                    <div className="export-queue-main">
                      <div className="export-queue-index">{index + 1}</div>
                      <div className="export-queue-content">
                        <div className="export-queue-name">{item.name}</div>
                        <div className="export-queue-meta">
                          <span>{formatDuration(item.duration_us)}</span>
                          <span>{formatDate(item.modified)}</span>
                          <span className={`export-queue-status ${item.status}`}>
                            {item.status === 'queued' && 'Chờ'}
                            {item.status === 'running' && 'Đang chạy'}
                            {item.status === 'completed' && 'Xong'}
                            {item.status === 'error' && 'Lỗi'}
                            {item.status === 'cancelled' && 'Đã hủy'}
                          </span>
                        </div>
                        {item.message && <div className="export-queue-message">{item.message}</div>}
                      </div>
                    </div>
                    {!exp.isExporting && (
                      <button
                        type="button"
                        className="export-queue-remove"
                        onClick={() => exp.removeFromQueue(item.queue_id)}
                        title="Bỏ draft khỏi hàng đợi"
                      >
                        ✕
                      </button>
                    )}
                  </div>
                ))
              )}
            </div>
          </div>

          <div className="export-field">
            <label className="export-label"><P src={pepeCool} alt="cool" /> Ứng dụng</label>
            <div className="export-chip-group">
              <button
                type="button"
                className={`export-chip ${exp.appType === 'capcut' ? 'active' : ''}`}
                onClick={() => exp.setAppType('capcut')}
              >
                CapCut
              </button>
              <button
                type="button"
                className={`export-chip ${exp.appType === 'jianying' ? 'active' : ''}`}
                onClick={() => exp.setAppType('jianying')}
              >
                Jianying
              </button>
            </div>
          </div>

          <div className="export-field">
            <label className="export-label"><P src={pepeThink} alt="think" /> Độ phân giải</label>
            <div className="export-chip-group">
              {RESOLUTIONS.map((res) => (
                <button
                  key={res}
                  type="button"
                  className={`export-chip ${exp.resolution === res ? 'active' : ''}`}
                  onClick={() => exp.setResolution(res)}
                >
                  {res}
                </button>
              ))}
            </div>
          </div>

          <div className="export-field">
            <label className="export-label"><P src={pepeThink} alt="think" /> Framerate</label>
            <div className="export-chip-group">
              {FRAMERATES.map((fr) => (
                <button
                  key={fr}
                  type="button"
                  className={`export-chip ${exp.framerate === fr ? 'active' : ''}`}
                  onClick={() => exp.setFramerate(fr)}
                >
                  {fr}
                </button>
              ))}
            </div>
          </div>

          <div className="export-field">
            <label className="export-label"><P src={pepeSmug} alt="smug" /> Thư mục xuất video (tùy chọn)</label>
            <input
              className="export-input"
              value={exp.outputPath}
              onChange={(event) => exp.setOutputPath(event.target.value)}
              placeholder="Ví dụ: D:\ExportVideo. Mỗi draft sẽ tự thành 1 file MP4."
            />
          </div>

          <div className="export-shutdown-section">
            <label className="export-toggle-row">
              <input
                type="checkbox"
                checked={exp.shutdownAfter}
                onChange={(event) => exp.setShutdownAfter(event.target.checked)}
              />
              <span><P src={pepeAngry} alt="angry" /> Chỉ tắt máy sau khi export xong toàn bộ hàng đợi</span>
            </label>
            {exp.shutdownAfter && (
              <div className="export-delay-row">
                <span className="export-delay-label">Tắt sau</span>
                <input
                  type="number"
                  className="export-input-small"
                  value={exp.shutdownDelay}
                  onChange={(event) =>
                    exp.setShutdownDelay(Math.max(0, parseInt(event.target.value, 10) || 0))
                  }
                  min={0}
                  max={600}
                />
                <span className="export-delay-label">giây</span>
              </div>
            )}
          </div>
        </div>

        <div className="export-monitor">
          <div className="export-draft-source">
            <div className="export-progress-header">
              <span className="export-progress-label">Draft có trong tool</span>
              <span className="export-progress-value">{dm.drafts.length}</span>
            </div>
            <div className="export-draft-list">
              {dm.drafts.length === 0 ? (
                <div className="export-queue-empty">
                  Chưa quét được draft nào. Hãy sang Builder chọn đúng thư mục draft rồi quay lại đây.
                </div>
              ) : (
                dm.drafts.map((draft) => {
                  const queueId = `${draft.id}::${draft.folder_path}`;
                  const isQueued = queueIds.has(queueId);

                  return (
                    <div key={queueId} className={`export-draft-item ${isQueued ? 'queued' : ''}`}>
                      <div className="export-draft-content">
                        <div className="export-draft-name">{draft.name}</div>
                        <div className="export-draft-meta">
                          <span>{formatDuration(draft.duration_us)}</span>
                          <span>{formatDate(draft.modified)}</span>
                        </div>
                      </div>
                      <button
                        type="button"
                        className={`export-chip compact ${isQueued ? 'active' : ''}`}
                        onClick={() => exp.enqueueDraft(draft)}
                        disabled={isQueued || exp.isExporting}
                      >
                        {isQueued ? 'Đã thêm' : 'Thêm'}
                      </button>
                    </div>
                  );
                })
              )}
            </div>
          </div>

          <div className="export-progress-section">
            <div className="export-progress-header">
              <span className="export-progress-label">Tiến độ batch</span>
              <span className="export-progress-value">{progressPercent}%</span>
            </div>
            <div className="export-progress-track">
              <div
                className="export-progress-fill"
                style={{ width: `${progressPercent}%` }}
              />
            </div>
            <div className="export-batch-caption">
              {exp.currentDraftName && exp.totalItems > 0
                ? `Đang xử lý video ${exp.currentIndex}/${exp.totalItems}: ${exp.currentDraftName}`
                : 'Sẵn sàng export từ Draft Manager'}
            </div>
            {exp.progress?.status && (
              <div className={`export-status-text ${exp.progress.status}`}>
                {exp.progress.status === 'completed' && '✅ Export hàng đợi hoàn tất!'}
                {exp.progress.status === 'error' && `❌ ${exp.progress.message ?? 'Có lỗi xảy ra'}`}
                {exp.progress.status === 'exporting' && `⏳ ${exp.progress.message ?? 'Đang render...'}`}
                {exp.progress.status === 'preparing' && `🔄 ${exp.progress.message ?? 'Đang chuẩn bị...'}`}
                {exp.progress.status === 'clicking' && `🖱 ${exp.progress.message ?? 'Đang thao tác UI...'}`}
                {exp.progress.status === 'shutting_down' && `⚡ ${exp.progress.message ?? 'Đang tắt máy...'}`}
              </div>
            )}
          </div>

          <div className="export-log" ref={logRef}>
            {exp.logs.length === 0 ? (
              <div className="log-empty">Nhấn "Bắt đầu Export" để chạy hàng đợi draft...</div>
            ) : (
              exp.logs.map((line, index) => (
                <div
                  key={index}
                  className={`log-line ${
                    line.includes('[ERROR]') ? 'log-error' :
                    line.includes('[DONE]') ? 'log-success' :
                    line.includes('[START]') ? 'log-info' :
                    line.includes('[CANCEL]') ? 'log-warning' : ''
                  }`}
                >
                  {line}
                </div>
              ))
            )}
          </div>
        </div>
      </div>

      <div className="export-actions">
        <div className="export-actions-left">
          {!exp.isExporting && (
            <>
              <button type="button" className="btn btn-export-secondary" onClick={exp.clearLogs}>
                <P src={pepeTrash} alt="trash" /> Xóa log
              </button>
              <button type="button" className="btn btn-export-secondary" onClick={exp.clearQueue}>
                <P src={pepeTrash} alt="trash" /> Xóa hàng đợi
              </button>
            </>
          )}
          {exp.shutdownAfter && (
            <button type="button" className="btn btn-export-danger" onClick={exp.cancelShutdown}>
              <P src={pepeAngry} alt="angry" /> Hủy tắt máy
            </button>
          )}
        </div>
        <div className="export-actions-right">
          {exp.isExporting ? (
            <button
              type="button"
              className="pepe-export-cancel-btn"
              onClick={exp.cancelExport}
            >
              <img src={pepeExportRunning} alt="Cancel" className="pepe-mini-icon" />
              <span>⬛ HỦY EXPORT</span>
            </button>
          ) : (
            <button
              type="button"
              className={`pepe-export-start-btn ${!canStart ? 'disabled' : ''}`}
              onClick={() => setShowConfirm(true)}
              disabled={!canStart}
              title={PEPE_EXPORT_TOOLTIPS[Math.floor(Math.random() * PEPE_EXPORT_TOOLTIPS.length)]}
            >
              <div className="pepe-btn-inner">
                <img
                  src={pepeRocket}
                  alt="Pepe Export"
                  className={`pepe-icon ${canStart ? 'wiggle' : ''}`}
                />
                <span className="pepe-btn-label">BẮT ĐẦU EXPORT</span>
              </div>
              {canStart && <span className="pepe-tooltip">{PEPE_EXPORT_TOOLTIPS[Math.floor(Math.random() * PEPE_EXPORT_TOOLTIPS.length)]}</span>}
              {canStart && <div className="pepe-ring" />}
            </button>
          )}
        </div>
      </div>

      {showConfirm && (
        <div className="export-confirm-overlay">
          <div className="export-confirm-modal">
            <div className="export-confirm-icon">⚠️</div>
            <h3 className="export-confirm-title">Cảnh báo chiếm chuột</h3>
            <p className="export-confirm-desc">
              Quá trình auto export sẽ giả lập thao tác click chuột và bàn phím.
              <strong> Vui lòng không sử dụng máy tính trong lúc này.</strong>
            </p>
            <p className="export-confirm-prompt">
              Nếu bạn đã sẵn sàng, hãy bấm OK để bắt đầu!
            </p>
            <div className="export-confirm-actions">
              <button 
                className="btn btn-export-secondary" 
                onClick={() => setShowConfirm(false)}
              >
                Hủy bỏ
              </button>
              <button 
                className="btn btn-build" 
                onClick={() => {
                  setShowConfirm(false);
                  exp.startExport();
                }}
              >
                OK, Bắt đầu!
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
