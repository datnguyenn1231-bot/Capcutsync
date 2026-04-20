import { useState } from 'react';

interface DonateModalProps {
  qrImageSrc?: string;
}

export function DonateButton({ qrImageSrc }: DonateModalProps) {
  const [open, setOpen] = useState(false);

  return (
    <>
      <button className="donate-trigger" onClick={() => setOpen(true)} title="Ủng hộ tác giả">
        <span className="donate-trigger-icon">☕</span>
        <span className="donate-trigger-text">Buy me a Coffee</span>
      </button>

      {open && (
        <div className="donate-overlay" onClick={() => setOpen(false)}>
          <div className="donate-card" onClick={(e) => e.stopPropagation()}>
            {/* Glow accent */}
            <div className="donate-card-glow" />

            {/* Close */}
            <button className="donate-close" onClick={() => setOpen(false)}>✕</button>

            {/* Header */}
            <div className="donate-header">
              <span className="donate-emoji">☕</span>
              <h3 className="donate-title">Mua cho tôi ly cafe</h3>
              <p className="donate-subtitle">
                App hoàn toàn <strong>miễn phí</strong>. Nếu bạn thấy hữu ích,
                hãy ủng hộ tác giả một ly cafe nhé! 🧡
              </p>
            </div>

            {/* QR */}
            <div className="donate-qr-wrap">
              {qrImageSrc ? (
                <img src={qrImageSrc} alt="QR Donate" className="donate-qr-img" />
              ) : (
                <div className="donate-qr-placeholder">
                  <span className="donate-qr-placeholder-icon">📱</span>
                  <span className="donate-qr-placeholder-text">QR Code</span>
                  <span className="donate-qr-placeholder-hint">Thay ảnh QR tại đây</span>
                </div>
              )}
            </div>

            {/* Bank info */}
            <div className="donate-bank-info">
              <div className="donate-bank-row">
                <span className="donate-bank-label">Ngân hàng</span>
                <span className="donate-bank-value">MB Bank</span>
              </div>
              <div className="donate-bank-row">
                <span className="donate-bank-label">Số tài khoản</span>
                <span className="donate-bank-value">0343 866 931</span>
              </div>
              <div className="donate-bank-row">
                <span className="donate-bank-label">Chủ tài khoản</span>
                <span className="donate-bank-value">BÙI HỮU BẮC</span>
              </div>
            </div>

            {/* Footer */}
            <p className="donate-thanks">Cảm ơn bạn rất nhiều! 💚</p>
          </div>
        </div>
      )}
    </>
  );
}
