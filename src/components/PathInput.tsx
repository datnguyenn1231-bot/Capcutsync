import { open } from '@tauri-apps/plugin-dialog';
import { useCallback, useState, type DragEvent } from 'react';

interface FileFilter {
  name: string;
  extensions: string[];
}

interface PathInputProps {
  icon: string;
  label: string;
  value: string;
  onChange: (value: string) => void;
  placeholder?: string;
  fileMode?: boolean;
  fileFilters?: FileFilter[];
}

export function PathInput({ icon, label, value, onChange, placeholder, fileMode, fileFilters }: PathInputProps) {
  const [isDragOver, setIsDragOver] = useState(false);

  const pickPath = useCallback(async () => {
    if (fileMode) {
      const selected = await open({
        directory: false,
        multiple: false,
        title: `Chọn ${label}`,
        filters: fileFilters,
      });
      if (selected) onChange(selected);
    } else {
      const selected = await open({ directory: true, title: `Chọn ${label}` });
      if (selected) onChange(selected);
    }
  }, [label, onChange, fileMode, fileFilters]);

  const handleDragOver = (e: DragEvent) => {
    e.preventDefault();
    e.stopPropagation();
    setIsDragOver(true);
  };

  const handleDragLeave = (e: DragEvent) => {
    e.preventDefault();
    e.stopPropagation();
    setIsDragOver(false);
  };

  const handleDrop = (e: DragEvent) => {
    e.preventDefault();
    e.stopPropagation();
    setIsDragOver(false);

    const files = e.dataTransfer?.files;
    if (files && files.length > 0) {
      const path = (files[0] as any).path || files[0].name;
      if (path) onChange(path);
    }
  };

  return (
    <div className={`path-input-row compact ${isDragOver ? 'drag-over' : ''}`}>
      <label className="path-label">
        <span className="path-icon">{icon}</span>
        <span>{label}</span>
      </label>
      <div className="path-field-wrap">
        <input
          type="text"
          className="path-input"
          value={value}
          onChange={(e) => onChange(e.target.value)}
          placeholder={placeholder || (fileMode ? 'Chọn file...' : 'Kéo thả thư mục vào đây hoặc nhấn folder')}
          onDragOver={handleDragOver}
          onDragLeave={handleDragLeave}
          onDrop={handleDrop}
        />
        <button className="path-btn" onClick={pickPath} title={fileMode ? 'Chọn file' : 'Chọn thư mục'}>
          {fileMode ? '📄' : '📁'}
        </button>
      </div>
      {!value && isDragOver && <span className="path-hint">Thả file vào đây</span>}
    </div>
  );
}
