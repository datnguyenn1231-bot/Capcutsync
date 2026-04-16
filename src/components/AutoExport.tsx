import { useAutoExport } from '../hooks/useAutoExport';
import { useRef, useEffect } from 'react';

const RESOLUTIONS = ['720P', '1080P', '2K', '4K'];
const FRAMERATES = ['24fps', '30fps', '60fps'];

export function AutoExport() {
  const exp = useAutoExport();
  const logRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (logRef.current) {
      logRef.current.scrollTop = logRef.current.scrollHeight;
    }
  }, [exp.logs]);

  const progressPercent = exp.progress?.progress ?? 0;

  return (
    <div className="export-panel">
      <div className="export-header">
        <div className="export-title-row">
          <span className="export-icon">🚀</span>
          <div>
            <h2 className="export-title">Aura Export</h2>
            <p className="export-subtitle">Tự động export draft từ CapCut / Jianying bằng UI Automation</p>
          </div>
        </div>
        {exp.isExporting && (
          <div className="export-status-badge exporting">
            <span className="pulse-dot" />
            Đang export...
          </div>
        )}
      </div>

      <div className="export-body">
        {/* Left column: settings */}
        <div className="export-settings">
          {/* Draft name */}
          <div className="export-field">
            <label className="export-label">📝 Tên draft (hiện trong CapCut)</label>
            <input
              className="export-input"
              value={exp.draftName}
              onChange={(e) => exp.setDraftName(e.target.value)}
              placeholder="Nhập tên draft cần export..."
            />
          </div>

          {/* App type */}
          <div className="export-field">
            <label className="export-label">🎬 Ứng dụng</label>
            <div className="export-chip-group">
              <button
                className={`export-chip ${exp.appType === 'capcut' ? 'active' : ''}`}
                onClick={() => exp.setAppType('capcut')}
              >CapCut</button>
              <button
                className={`export-chip ${exp.appType === 'jianying' ? 'active' : ''}`}
                onClick={() => exp.setAppType('jianying')}
              >Jianying</button>
            </div>
          </div>

          {/* Resolution */}
          <div className="export-field">
            <label className="export-label">📐 Độ phân giải</label>
            <div className="export-chip-group">
              {RESOLUTIONS.map((res) => (
                <button
                  key={res}
                  className={`export-chip ${exp.resolution === res ? 'active' : ''}`}
                  onClick={() => exp.setResolution(res)}
                >{res}</button>
              ))}
            </div>
          </div>

          {/* Framerate */}
          <div className="export-field">
            <label className="export-label">🎞️ Framerate</label>
            <div className="export-chip-group">
              {FRAMERATES.map((fr) => (
                <button
                  key={fr}
                  className={`export-chip ${exp.framerate === fr ? 'active' : ''}`}
                  onClick={() => exp.setFramerate(fr)}
                >{fr}</button>
              ))}
            </div>
          </div>

          {/* Output path */}
          <div className="export-field">
            <label className="export-label">📂 Thư mục xuất (tùy chọn)</label>
            <input
              className="export-input"
              value={exp.outputPath}
              onChange={(e) => exp.setOutputPath(e.target.value)}
              placeholder="Mặc định: thư mục export của CapCut"
            />
          </div>

          {/* Shutdown section */}
          <div className="export-shutdown-section">
            <label className="export-toggle-row">
              <input
                type="checkbox"
                checked={exp.shutdownAfter}
                onChange={(e) => exp.setShutdownAfter(e.target.checked)}
              />
              <span>⚡ Tắt máy sau khi export xong</span>
            </label>
            {exp.shutdownAfter && (
              <div className="export-delay-row">
                <span className="export-delay-label">Tắt sau</span>
                <input
                  type="number"
                  className="export-input-small"
                  value={exp.shutdownDelay}
                  onChange={(e) => exp.setShutdownDelay(Math.max(10, parseInt(e.target.value) || 60))}
                  min={10}
                  max={600}
                />
                <span className="export-delay-label">giây</span>
              </div>
            )}
          </div>
        </div>

        {/* Right column: progress + logs */}
        <div className="export-monitor">
          {/* Progress bar */}
          <div className="export-progress-section">
            <div className="export-progress-header">
              <span className="export-progress-label">Tiến độ</span>
              <span className="export-progress-value">{progressPercent}%</span>
            </div>
            <div className="export-progress-track">
              <div
                className="export-progress-fill"
                style={{ width: `${progressPercent}%` }}
              />
            </div>
            {exp.progress?.status && (
              <div className={`export-status-text ${exp.progress.status}`}>
                {exp.progress.status === 'completed' && '✅ Export hoàn tất!'}
                {exp.progress.status === 'error' && `❌ Lỗi: ${exp.progress.message ?? ''}`}
                {exp.progress.status === 'exporting' && `⏳ Đang render... ${exp.progress.message ?? ''}`}
                {exp.progress.status === 'preparing' && '🔄 Đang chuẩn bị...'}
                {exp.progress.status === 'clicking' && '🖱️ Đang thao tác UI...'}
                {exp.progress.status === 'shutting_down' && `⚡ ${exp.progress.message ?? 'Đang tắt máy...'}`}
              </div>
            )}
          </div>

          {/* Log terminal */}
          <div className="export-log" ref={logRef}>
            {exp.logs.length === 0 ? (
              <div className="log-empty">Nhấn "Bắt đầu Export" để chạy...</div>
            ) : (
              exp.logs.map((line, i) => (
                <div key={i} className={`log-line ${
                  line.includes('[ERROR]') ? 'log-error' :
                  line.includes('[DONE]') ? 'log-success' :
                  line.includes('[START]') ? 'log-info' :
                  line.includes('[CANCEL]') ? 'log-warning' : ''
                }`}>{line}</div>
              ))
            )}
          </div>
        </div>
      </div>

      {/* Action bar */}
      <div className="export-actions">
        <div className="export-actions-left">
          {!exp.isExporting && (
            <button className="btn btn-export-secondary" onClick={exp.clearLogs}>
              🗑️ Xóa log
            </button>
          )}
          {exp.shutdownAfter && (
            <button className="btn btn-export-danger" onClick={exp.cancelShutdown}>
              ⛔ Hủy tắt máy
            </button>
          )}
        </div>
        <div className="export-actions-right">
          {exp.isExporting ? (
            <button className="btn btn-export-cancel" onClick={exp.cancelExport}>
              ⬛ Hủy Export
            </button>
          ) : (
            <button className="btn btn-export-start" onClick={exp.startExport}>
              🚀 Bắt đầu Export
            </button>
          )}
        </div>
      </div>
    </div>
  );
}
