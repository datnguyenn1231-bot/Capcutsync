interface ActionButtonsProps {
  isBuilding: boolean;
  status: { text: string; type: 'idle' | 'success' | 'error' | 'working' };
  onBuild: () => void;
  onRepair: () => void;
}

export function ActionButtons({ isBuilding, status, onBuild, onRepair }: ActionButtonsProps) {
  const statusClass = {
    idle: 'status-idle',
    success: 'status-success',
    error: 'status-error',
    working: 'status-working',
  }[status.type];

  return (
    <div className="action-bar">
      <span className={`status-text ${statusClass}`}>{status.text}</span>
      <div className="action-buttons">
        <button className="btn btn-repair" onClick={onRepair} disabled={isBuilding}>
          🔧 Sửa lỗi
        </button>
        <button className="btn btn-build" onClick={onBuild} disabled={isBuilding}>
          {isBuilding ? '⏳ Xử lý...' : '▶ TẠO PROJECT'}
        </button>
      </div>
    </div>
  );
}
