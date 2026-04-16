import { useState } from 'react';
import './App.css';
import { HeaderBar } from './components/HeaderBar';
import { AdvancedPanel } from './components/AdvancedPanel';
import { PathInput } from './components/PathInput';
import { LogTerminal } from './components/LogTerminal';
import { ProgressBar } from './components/ProgressBar';
import { ActionButtons } from './components/ActionButtons';
import { BannerAds } from './components/BannerAds';
import { AutoExport } from './components/AutoExport';
import { DraftManager } from './components/DraftManager';
import { useProjectBuilder } from './hooks/useProjectBuilder';
import type { AppTab } from './types';

function App() {
  const state = useProjectBuilder();
  const [activeTab, setActiveTab] = useState<AppTab>('builder');

  return (
    <div className="app">
      <HeaderBar activeTab={activeTab} onTabChange={setActiveTab} />

      {/* ── Tab: Builder ── */}
      {activeTab === 'builder' && (
        <div className="builder-shell">
          <div className={`info-bar ${state.projectInfo.startsWith('OK') ? 'success' : 'warning'}`}>
            {state.projectInfo || 'Đang kiểm tra...'}
          </div>

          <div className="top-workspace">
            <div className="top-primary">
              <div className={`drop-scanner compact-drop ${state.isDropActive ? 'active' : ''}`}>
                <div className="drop-scanner-title">Thả một lượt</div>
                <div className="drop-scanner-text">
                  {state.dropSummary || 'Thả media / MP3 / draft vào đây để app tự nhận diện.'}
                </div>
              </div>

              <div className="form-body compact-form path-grid">
                <div className="path-grid-item">
                  <PathInput
                    icon="📁"
                    label="Thư mục ẢNH / VIDEO"
                    value={state.mediaFolder}
                    onChange={state.setMediaFolder}
                  />
                </div>
                <div className="path-grid-item">
                  <PathInput
                    icon="🎵"
                    label="Thư mục MP3 (tùy chọn)"
                    value={state.audioFolder}
                    onChange={state.setAudioFolder}
                  />
                </div>
                <div className="path-grid-item wide">
                  <PathInput
                    icon="🗂"
                    label="Thư mục CapCut Draft"
                    value={state.draftFolder}
                    onChange={state.setDraftFolder}
                  />
                </div>
              </div>
            </div>

            <aside className="top-sidebar">
              <div className="name-input-row compact">
                <label className="name-label">
                  <span>📝</span>
                  <span>Tên project</span>
                </label>
                <input
                  type="text"
                  className="name-input"
                  value={state.projectName}
                  onChange={(event) => state.setProjectName(event.target.value)}
                  placeholder="Nhập tên project..."
                />
              </div>

              <AdvancedPanel
                autoPreset={state.autoPreset}
                onApplyAutoPreset={state.applyAutoPreset}
                defaultImageDuration={state.defaultImageDuration}
                onDefaultImageDurationChange={state.setDefaultImageDuration}
                audioVolume={state.audioVolume}
                onAudioVolumeChange={state.setAudioVolume}
                videoSpeed={state.videoSpeed}
                onVideoSpeedChange={state.setVideoSpeed}
                filterPreset={state.filterPreset}
                onFilterPresetChange={state.setFilterPreset}
                effectPreset={state.effectPreset}
                onEffectPresetChange={state.setEffectPreset}
                transitionPreset={state.transitionPreset}
                onTransitionPresetChange={state.setTransitionPreset}
                transitionDuration={state.transitionDuration}
                onTransitionDurationChange={state.setTransitionDuration}
                animationIn={state.animationIn}
                onAnimationInChange={state.setAnimationIn}
                animationOut={state.animationOut}
                onAnimationOutChange={state.setAnimationOut}
                animationLoop={state.animationLoop}
                onAnimationLoopChange={state.setAnimationLoop}
              />

              <BannerAds />
            </aside>
          </div>

          <div className="divider" />

          <ProgressBar current={state.progress.current} total={state.progress.total} />

          <LogTerminal logs={state.logs} />

          <ActionButtons
            isBuilding={state.isBuilding}
            status={state.status}
            onBuild={state.build}
            onRepair={state.repair}
          />
        </div>
      )}

      {/* ── Tab: Auto Export ── */}
      {activeTab === 'export' && (
        <div className="tab-content-scroll">
          <AutoExport />
        </div>
      )}

      {/* ── Tab: Draft Manager ── */}
      {activeTab === 'drafts' && (
        <div className="tab-content-scroll">
          <DraftManager draftFolder={state.draftFolder} />
        </div>
      )}

      {/* Drop overlay (always on top) */}
      {state.isDropActive && (
        <div className="drop-overlay">
          <div className="drop-overlay-card">
            <div className="drop-overlay-title">Thả vào đây</div>
            <div className="drop-overlay-text">
              App sẽ tự quét media, audio và CapCut Draft cho bạn
            </div>
          </div>
        </div>
      )}
    </div>
  );
}

export default App;
