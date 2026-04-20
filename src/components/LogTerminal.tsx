import { useEffect, useRef, useState } from 'react';

interface LogTerminalProps {
  logs: string[];
}

export function LogTerminal({ logs }: LogTerminalProps) {
  const ref = useRef<HTMLDivElement>(null);
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    if (ref.current) {
      ref.current.scrollTop = ref.current.scrollHeight;
    }
  }, [logs]);

  const handleCopy = () => {
    navigator.clipboard.writeText(logs.join('\n'));
    setCopied(true);
    setTimeout(() => setCopied(false), 2000);
  };

  const colorize = (line: string) => {
    if (line.includes('✅') || line.includes('✓')) return 'log-success';
    if (line.includes('⚠') || line.includes('🔧')) return 'log-warning';
    if (line.includes('❌') || line.includes('Lỗi')) return 'log-error';
    if (line.includes('🚀') || line.includes('📂') || line.includes('📋') || line.includes('📁') || line.includes('📝') || line.includes('🖼') || line.includes('📄')) return 'log-info';
    if (line.includes('🎬')) return 'log-video';
    return '';
  };

  return (
    <div className="log-terminal-container">
      <div className="log-terminal-header">
        <div className="log-mac-dots">
          <div className="mac-dot red"></div>
          <div className="mac-dot yellow"></div>
          <div className="mac-dot green"></div>
        </div>
        <div className="log-terminal-title">LIVE CONSOLE</div>
        <button className="log-copy-btn" onClick={handleCopy}>
          {copied ? '✓ Đã Copy' : '📋 Copy Logs'}
        </button>
      </div>
      <div className="log-terminal" ref={ref}>
        {logs.length === 0 ? (
          <div className="log-empty">Waiting for actions...</div>
        ) : (
          logs.map((line, i) => (
            <div key={i} className={`log-line ${colorize(line)}`}>
              <span className="log-timestamp">[{new Date().toLocaleTimeString('vi-VN', { hour12: false })}]</span> {line}
            </div>
          ))
        )}
      </div>
    </div>
  );
}
