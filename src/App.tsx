import { useState, useCallback } from 'react';
import './App.css';
import { HeaderBar } from './components/HeaderBar';
import { AdvancedPanel } from './components/AdvancedPanel';
import { PathInput } from './components/PathInput';
import { LogTerminal } from './components/LogTerminal';
import { ProgressBar } from './components/ProgressBar';
import { ActionButtons } from './components/ActionButtons';
import { BannerAds } from './components/BannerAds';
import { CafeDonate } from './components/CafeDonate';
import { AutoExport } from './components/AutoExport';
import { DraftManager } from './components/DraftManager';
import { SplashScreen } from './components/SplashScreen';
import { useProjectBuilder } from './hooks/useProjectBuilder';
import type { AppTab } from './types';

function App() {
  const state = useProjectBuilder();
  const [activeTab, setActiveTab] = useState<AppTab>('builder');
  const [showSplash, setShowSplash] = useState(true);

  const dismissSplash = useCallback(() => setShowSplash(false), []);

  return (
    <>
      {showSplash && <SplashScreen onFinish={dismissSplash} />}

      <div className={`app ${showSplash ? 'app-behind-splash' : 'app-revealed'}`}>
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
                  <div className="path-grid-item">
                    <PathInput
                      icon="📝"
                      label="File SRT (tùy chọn)"
                      value={state.srtFile}
                      onChange={state.setSrtFile}
                      placeholder="Chọn file .srt để thêm phụ đề"
                      fileMode
                      fileFilters={[{ name: 'SRT Subtitle', extensions: ['srt'] }]}
                    />
                  </div>
                  <div className="path-grid-item wide">
                    <div className="bgm-row">
                      <PathInput
                        icon="🎶"
                        label="Nhạc nền (tùy chọn)"
                        value={state.bgmFile}
                        onChange={state.setBgmFile}
                        placeholder="Chọn file MP3 làm nhạc nền xuyên suốt"
                        fileMode
                        fileFilters={[{ name: 'Audio', extensions: ['mp3', 'wav', 'aac', 'm4a', 'ogg', 'flac'] }]}
                      />
                      {state.bgmFile && (
                        <div className="bgm-volume-chips">
                          <span className="bgm-volume-label">Vol:</span>
                          {[
                            { label: '30%', value: 0.3 },
                            { label: '50%', value: 0.5 },
                            { label: '80%', value: 0.8 },
                            { label: '100%', value: 1 },
                          ].map((p) => (
                            <button
                              key={p.value}
                              type="button"
                              className={`quick-chip mini ${Math.abs(state.bgmVolume - p.value) < 0.01 ? 'active' : ''}`}
                              onClick={() => state.setBgmVolume(p.value)}
                            >
                              {p.label}
                            </button>
                          ))}
                        </div>
                      )}
                    </div>
                  </div>
                </div>

                <CafeDonate />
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
                  audioFadeIn={state.audioFadeIn}
                  onAudioFadeInChange={state.setAudioFadeIn}
                  audioFadeOut={state.audioFadeOut}
                  onAudioFadeOutChange={state.setAudioFadeOut}
                  audioEffectPreset={state.audioEffectPreset}
                  onAudioEffectPresetChange={state.setAudioEffectPreset}
                />

                <BannerAds />
              </aside>
            </div>

            <div className="divider" />

            <ActionButtons
              isBuilding={state.isBuilding}
              status={state.status}
              onBuild={state.build}
              onBatchBuild={state.batchBuild}
              onRepair={state.repair}
            />

            <ProgressBar current={state.progress.current} total={state.progress.total} />

            <LogTerminal logs={state.logs} />
          </div>
        )}

        {/* ── Tab: Auto Export ── */}
        {activeTab === 'export' && (
          <div className="tab-content-scroll">
            <AutoExport draftFolder={state.draftFolder} />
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
    </>
  );
}

export default App;
