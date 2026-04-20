import { useState } from 'react';
import pepeCafe from '../assets/pepe_cafe.png';

const CAFE_QUOTES = [
  'Cho xin ly cf đi bro... 🥺',
  'Code mệt quá, cần cafe! ☕',
  'Free tool, nhưng dev cần sống 😭',
  'Pepe đói cafe rồi bro ơi...',
  '1 ly cf = 1000 dòng code 🐸',
  'Ủng hộ dev nghèo nè... 💚',
];

function getRandomCafeQuote() {
  return CAFE_QUOTES[Math.floor(Math.random() * CAFE_QUOTES.length)];
}

export function CafeDonate() {
  // VietQR API - VietinBank (ICB), Account: 100876294364
  const qrUrl = 'https://img.vietqr.io/image/ICB-100876294364-compact2.png?amount=0&addInfo=Moi%20ly%20cafe&accountName=NGUYEN%20VAN%20DAT';
  const [qrFailed, setQrFailed] = useState(false);

  return (
    <section className="cafe-donate-section">
      {/* Glow effect */}
      <div className="cafe-donate-glow" />

      {/* Left: Pepe + text */}
      <div className="cafe-donate-left">
        <img src={pepeCafe} alt="Pepe Cafe" className="cafe-pepe-img" />
        <div className="cafe-donate-text">
          <span className="cafe-donate-title">☕ Mời mình ly cf tại đây</span>
          <span className="cafe-donate-quote">{getRandomCafeQuote()}</span>
          <div className="cafe-bank-compact">
            <span>🏦 VietinBank</span>
            <span>💳 100876294364</span>
            <span>👤 NGUYEN VAN DAT</span>
          </div>
        </div>
      </div>

      {/* Right: QR */}
      <div className="cafe-qr-wrap">
        <div className="cafe-qr-glow-ring" />
        {qrFailed ? (
          <a
            href={qrUrl}
            target="_blank"
            rel="noreferrer"
            className="cafe-qr-fallback"
            title="Mở QR bên ngoài"
          >
            <span className="cafe-qr-fallback-title">QR lỗi tải</span>
            <span className="cafe-qr-fallback-hint">Mở bên ngoài</span>
          </a>
        ) : (
          <img
            src={qrUrl}
            alt="QR Donate"
            className="cafe-qr-img"
            loading="lazy"
            onError={() => setQrFailed(true)}
          />
        )}
      </div>
    </section>
  );
}
