import type { AppTab } from '../types';

interface HeaderBarProps {
  activeTab: AppTab;
  onTabChange: (tab: AppTab) => void;
}

const TABS: { id: AppTab; label: string; icon: string }[] = [
  { id: 'builder', label: 'Builder', icon: '⚡' },
  { id: 'export', label: 'Auto Export', icon: '🚀' },
  { id: 'drafts', label: 'Drafts', icon: '🗂' },
];

export function HeaderBar({ activeTab, onTabChange }: HeaderBarProps) {
  return (
    <header className="header">
      <div className="header-content">
        <div className="header-left">
          <span className="header-icon">⚡</span>
          <div>
            <h1 className="header-title">CapCut Sync Tool</h1>
            <p className="header-sub">AutoCapCut · Tạo Project · Export · Tự động · Nhanh · Chính xác</p>
          </div>
        </div>

        <nav className="header-tabs">
          {TABS.map((tab) => (
            <button
              key={tab.id}
              className={`header-tab ${activeTab === tab.id ? 'active' : ''}`}
              onClick={() => onTabChange(tab.id)}
            >
              <span className="header-tab-icon">{tab.icon}</span>
              <span className="header-tab-label">{tab.label}</span>
            </button>
          ))}
        </nav>

        <div className="header-right">
          <span className="header-version">v2.0</span>
        </div>
      </div>
    </header>
  );
}
