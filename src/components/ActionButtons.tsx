import pepeStart from '../assets/pepe_start.png';
import pepeRepair from '../assets/pepe_repair.png';
import pepeSuccess from '../assets/pepe_success.png';
import pepeError from '../assets/pepe_error.png';
import pepeWorking from '../assets/pepe_working.png';

interface ActionButtonsProps {
  isBuilding: boolean;
  status: { text: string; type: 'idle' | 'success' | 'error' | 'working' };
  onBuild: () => void;
  onBatchBuild: () => void;
  onRepair: () => void;
}

const PEPE_QUOTES = [
  '🐸 Bấm vô đi, sợ gì!',
  '🐸 Ê, bấm nè!',
  '🐸 Nhấn đi rồi biết!',
  '🐸 GO GO GO!',
  '🐸 Let him cook!',
  '🐸 Trust the process!',
  '🐸 YOLO bấm đi!',
  '🐸 Ngại gì không bấm?',
  '🐸 Bấm là có ăn!',
  '🐸 Just do it! 🖕',
];

const STATUS_QUOTES = {
  idle: ['Chờ gì nữa?', 'Bấm đi bro!', 'Sẵn sàng chiến!'],
  success: ['GG EZ! 🎉', 'Quá đỉnh! 🔥', 'Xong rồi nè!', 'Ngon lành! 💪'],
  error: ['Ối giời ơi...', 'Hỏng rồi bro 😭', 'F in chat...', 'Buồn quá đi...'],
  working: ['Đang cook đây...', 'Chờ xíu nha...', 'Let me cook! 🍳', 'Đang xử lý...'],
};

function getRandomQuote() {
  return PEPE_QUOTES[Math.floor(Math.random() * PEPE_QUOTES.length)];
}

function getStatusQuote(type: 'idle' | 'success' | 'error' | 'working') {
  const quotes = STATUS_QUOTES[type];
  return quotes[Math.floor(Math.random() * quotes.length)];
}

/** Pick the right Pepe face for current status */
function getStatusPepe(type: 'idle' | 'success' | 'error' | 'working') {
  switch (type) {
    case 'success': return pepeSuccess;
    case 'error': return pepeError;
    case 'working': return pepeWorking;
    default: return pepeStart;
  }
}

function getStatusAnimation(type: 'idle' | 'success' | 'error' | 'working') {
  switch (type) {
    case 'success': return 'bounce';
    case 'error': return 'shake-sad';
    case 'working': return 'spin';
    default: return '';
  }
}

export function ActionButtons({ isBuilding, status, onBuild, onBatchBuild, onRepair }: ActionButtonsProps) {
  const statusClass = {
    idle: 'status-idle',
    success: 'status-success',
    error: 'status-error',
    working: 'status-working',
  }[status.type];

  const statusPepe = getStatusPepe(status.type);
  const statusAnim = getStatusAnimation(status.type);

  return (
    <div className="action-bar">
      {/* Status Pepe mascot */}
      <div className="pepe-status-mascot">
        <img
          src={statusPepe}
          alt="Pepe Status"
          className={`pepe-status-icon ${statusAnim}`}
        />
        <div className="pepe-status-info">
          <span className={`status-text ${statusClass}`}>{status.text}</span>
          <span className="pepe-status-quote">{getStatusQuote(status.type)}</span>
        </div>
      </div>

      <div className="action-buttons">
        {/* Repair button with Pepe */}
        <button className="pepe-repair-btn" onClick={onRepair} disabled={isBuilding}>
          <img src={pepeRepair} alt="Repair" className="pepe-mini-icon" />
          <span>Sửa lỗi</span>
        </button>

        {/* Batch Build button */}
        <button className="pepe-batch-btn" onClick={onBatchBuild} disabled={isBuilding} title="Chọn nhiều thư mục để tạo project hàng loạt">
          <span className="batch-icon">📦</span>
          <span>Batch</span>
        </button>

        {/* Main Start button with Pepe */}
        <button
          className={`pepe-start-btn ${isBuilding ? 'building' : ''}`}
          onClick={onBuild}
          disabled={isBuilding}
          title={getRandomQuote()}
        >
          <div className="pepe-btn-inner">
            <img
              src={pepeStart}
              alt="Pepe Start"
              className={`pepe-icon ${isBuilding ? 'spin' : 'wiggle'}`}
            />
            <span className="pepe-btn-label">
              {isBuilding ? '⏳ Đang xử lý...' : 'TẠO PROJECT'}
            </span>
          </div>
          {!isBuilding && <span className="pepe-tooltip">{getRandomQuote()}</span>}
          {!isBuilding && <div className="pepe-ring" />}
        </button>
      </div>
    </div>
  );
}
