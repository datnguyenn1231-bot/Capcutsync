import { useEffect, useState, useMemo } from 'react';
import pepeGrin from '../assets/pepe_grin.png';

const SPLASH_QUOTES = [
  'Pepe đã sẵn sàng phục vụ! 🐸',
  'Chào mừng quay lại, boss! 🫡',
  'Let Pepe cook... 🍳',
  'Loading trí tuệ của Pepe... 🧠',
  '*tiếng ếch kêu* 🐸💨',
  'Tool miễn phí, tình yêu vô giá ❤️',
  'Pepe carry cả team luôn 😤',
  'EZ life EZ tool 🎮',
  'Hôm nay export bao nhiêu video đây? 🎬',
  'Pepe xin chào! Bắt đầu thôi nào 🚀',
];

interface SplashScreenProps {
  onFinish: () => void;
}

export function SplashScreen({ onFinish }: SplashScreenProps) {
  const [phase, setPhase] = useState<'enter' | 'visible' | 'exit'>('enter');
  const quote = useMemo(
    () => SPLASH_QUOTES[Math.floor(Math.random() * SPLASH_QUOTES.length)],
    [],
  );

  useEffect(() => {
    // Enter → visible
    const t1 = setTimeout(() => setPhase('visible'), 50);
    // Start exit
    const t2 = setTimeout(() => setPhase('exit'), 2000);
    // Fully done
    const t3 = setTimeout(() => onFinish(), 2500);

    return () => {
      clearTimeout(t1);
      clearTimeout(t2);
      clearTimeout(t3);
    };
  }, [onFinish]);

  function handleSkip() {
    setPhase('exit');
    setTimeout(onFinish, 350);
  }

  return (
    <div
      className={`splash-backdrop ${phase}`}
      onClick={handleSkip}
      role="button"
      tabIndex={0}
      onKeyDown={(e) => e.key === 'Escape' && handleSkip()}
    >
      <div className={`splash-card ${phase}`}>
        {/* Glow ring behind card */}
        <div className="splash-glow-ring" />

        {/* Pepe avatar */}
        <div className="splash-pepe-wrap">
          <div className="splash-pepe-glow" />
          <img src={pepeGrin} alt="Pepe" className="splash-pepe-img" />
        </div>

        {/* Title */}
        <div className="splash-title">CapCut Sync Tool</div>
        <div className="splash-author">by Đạt Nguyễn</div>

        {/* Quote */}
        <div className="splash-quote">{quote}</div>

        {/* Fake loading bar */}
        <div className="splash-loader-track">
          <div className="splash-loader-fill" />
        </div>

        {/* Skip hint */}
        <div className="splash-skip-hint">Click để bỏ qua</div>
      </div>
    </div>
  );
}
