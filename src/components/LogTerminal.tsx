import { useEffect, useRef } from 'react';

interface LogTerminalProps {
  logs: string[];
}

export function LogTerminal({ logs }: LogTerminalProps) {
  const ref = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (ref.current) {
      ref.current.scrollTop = ref.current.scrollHeight;
    }
  }, [logs]);

  const colorize = (line: string) => {
    if (line.includes('✅') || line.includes('✓')) return 'log-success';
    if (line.includes('⚠') || line.includes('🔧')) return 'log-warning';
    if (line.includes('❌')) return 'log-error';
    if (line.includes('🚀') || line.includes('📂') || line.includes('📋') || line.includes('📁') || line.includes('📝') || line.includes('🖼') || line.includes('📄')) return 'log-info';
    if (line.includes('🎬')) return 'log-video';
    return '';
  };

  return (
    <div className="log-terminal" ref={ref}>
      {logs.length === 0 ? (
        <div className="log-empty">📋 Log sẽ hiển thị ở đây...</div>
      ) : (
        logs.map((line, i) => (
          <div key={i} className={`log-line ${colorize(line)}`}>{line}</div>
        ))
      )}
    </div>
  );
}
