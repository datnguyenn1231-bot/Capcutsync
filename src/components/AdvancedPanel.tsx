import { useEffect, useRef, useState } from 'react';
import { transitionOptions } from '../data/advancedOptions';

interface AdvancedPanelProps {
  autoPreset: string;
  onApplyAutoPreset: (preset: string) => void;
  defaultImageDuration: number;
  onDefaultImageDurationChange: (value: number) => void;
  audioVolume: number;
  onAudioVolumeChange: (value: number) => void;
  videoSpeed: number;
  onVideoSpeedChange: (value: number) => void;
  transitionPreset: string;
  onTransitionPresetChange: (value: string) => void;
  transitionDuration: number;
  onTransitionDurationChange: (value: number) => void;
  filterPreset: string;
  onFilterPresetChange: (value: string) => void;
  effectPreset: string;
  onEffectPresetChange: (value: string) => void;
  // New advanced props
  animationIn: string;
  onAnimationInChange: (value: string) => void;
  animationOut: string;
  onAnimationOutChange: (value: string) => void;
  animationLoop: string;
  onAnimationLoopChange: (value: string) => void;
  audioFadeIn: number;
  onAudioFadeInChange: (value: number) => void;
  audioFadeOut: number;
  onAudioFadeOutChange: (value: number) => void;
  audioEffectPreset: string;
  onAudioEffectPresetChange: (value: string) => void;
}

type HelpKey =
  | 'auto'
  | 'image'
  | 'video'
  | 'audio'
  | 'filter'
  | 'effect'
  | 'transition'
  | 'transition-duration'
  | 'anim-in'
  | 'anim-out'
  | 'anim-loop'
  | 'audio-fade'
  | 'audio-effect';

const autoPresets = [
  { label: 'Tắt', value: 'custom' },
  { label: 'Tự động', value: 'balanced' },
  { label: 'Beat nhanh', value: 'beat' },
  { label: 'Mượt', value: 'smooth' },
  { label: 'Review', value: 'review' },
];

const imageDurationPresets = [3, 5, 7, 10];
const audioVolumePresets = [
  { label: 'Tắt', value: 0 },
  { label: '50%', value: 0.5 },
  { label: '80%', value: 0.8 },
  { label: '100%', value: 1 },
];
const videoSpeedPresets = [0.8, 1, 1.15, 1.3];
const filterPresets = [
  { label: 'Tắt', value: 'none' },
  { label: 'Lofi', value: 'lofi-ii' },
  { label: 'VHS', value: 'vhs-iii' },
  { label: 'Lạnh', value: 'cold-blue' },
  { label: 'Retro', value: 'retro-industrial' },
];
const effectPresets = [
  { label: 'Tắt', value: 'none' },
  { label: 'Glitch', value: 'light-glitch' },
  { label: 'Film', value: 'bw-film' },
  { label: 'Glow', value: 'gold-glow' },
  { label: 'Shake', value: 'shake-flash' },
];
const transitionDurationPresets = [0.3, 0.5, 0.8, 1];

// Animation presets — mirrors materials.rs
const animInPresets = [
  { label: 'Tắt', value: 'none' },
  { label: 'Fade In', value: 'fade-in' },
  { label: 'Zoom In', value: 'zoom-in' },
  { label: 'Trượt ←', value: 'slide-left-in' },
  { label: 'Trượt ↑', value: 'slide-up-in' },
  { label: 'Blur In', value: 'blur-in' },
];

const animOutPresets = [
  { label: 'Tắt', value: 'none' },
  { label: 'Fade Out', value: 'fade-out' },
  { label: 'Zoom Out', value: 'zoom-out' },
  { label: 'Trượt ←', value: 'slide-left-out' },
  { label: 'Trượt ↑', value: 'slide-up-out' },
];

const animLoopPresets = [
  { label: 'Tắt', value: 'none' },
  { label: 'Thở', value: 'breathe' },
  { label: 'Lơ lửng', value: 'float' },
  { label: 'Rung', value: 'shake' },
];

const audioFadePresets = [
  { label: 'Tắt', value: 0 },
  { label: '0.3s', value: 0.3 },
  { label: '0.5s', value: 0.5 },
  { label: '1.0s', value: 1.0 },
];

const audioEffectPresets = [
  { label: 'Tắt', value: 'none' },
  { label: 'Echo', value: 'echo' },
  { label: 'Reverb', value: 'reverb' },
  { label: 'Trầm', value: 'deep-voice' },
  { label: 'Chipmunk', value: 'chipmunk' },
];

const helpContent: Record<HelpKey, { title: string; text: string }> = {
  auto: {
    title: 'Preset tự động',
    text: 'Bấm một preset để app tự đặt nhanh Ảnh rời, Video, Audio, Filter, Effect, Chuyển và Độ dài theo kiểu dựng tương ứng. Chọn Tắt nếu muốn chỉnh tay từng dòng.',
  },
  image: {
    title: 'Ảnh rời',
    text: 'Chỉ áp dụng cho ảnh chưa có MP3 đi kèm hoặc chưa được căn thời lượng sẵn. Nếu ảnh đã khớp nhạc rồi thì dòng này gần như không cần chỉnh.',
  },
  video: {
    title: 'Video',
    text: 'Đây là tốc độ phát của video. 1.00x là giữ nguyên, cao hơn là chạy nhanh hơn, thấp hơn là chạy chậm hơn.',
  },
  audio: {
    title: 'Audio',
    text: 'Điều chỉnh âm lượng của MP3 hoặc audio được nhập vào project. Chọn Tắt nếu chỉ muốn lấy hình và video mà không dùng nhạc nền.',
  },
  filter: {
    title: 'Filter',
    text: 'Bộ lọc màu sẽ được áp lên clip sau khi import vào draft. Chọn Tắt nếu muốn giữ nguyên màu gốc của video.',
  },
  effect: {
    title: 'Effect',
    text: 'Hiệu ứng hình ảnh để tạo cảm giác glitch, film, glow hoặc rung khung hình. Chọn Tắt nếu muốn video sạch và đơn giản.',
  },
  transition: {
    title: 'Chuyển',
    text: 'Đây là kiểu chuyển cảnh giữa hai clip hoặc hai ảnh. Không chuyển cảnh là nối thẳng, còn các lựa chọn khác sẽ thêm hiệu ứng ở điểm cắt.',
  },
  'transition-duration': {
    title: 'Độ dài',
    text: 'Thời lượng của chuyển cảnh. Số càng lớn thì hiệu ứng chuyển càng rõ và kéo dài hơn ở giữa hai cảnh.',
  },
  'anim-in': {
    title: 'Hiệu ứng vào',
    text: 'Animation lúc clip xuất hiện. Fade In mượt nhất, Zoom In gây chú ý, Slide để tạo chuyển động. Áp lên mọi clip khi tạo project.',
  },
  'anim-out': {
    title: 'Hiệu ứng ra',
    text: 'Animation lúc clip kết thúc trước khi chuyển sang clip tiếp theo. Kết hợp với Anim Vào để tạo cảm giác chuyên nghiệp.',
  },
  'anim-loop': {
    title: 'Animation lặp',
    text: 'Hiệu ứng chạy liên tục trong suốt clip. Thở (Breathe) zoom nhẹ, Lơ lửng (Float) dịch chuyển, Rung (Shake) tạo động.',
  },
  'audio-fade': {
    title: 'Audio Fade',
    text: 'Hiệu ứng tăng/giảm âm lượng ở đầu và cuối mỗi đoạn audio. Giúp chuyển đoạn mượt hơn, tránh bị ngắt đột ngột.',
  },
  'audio-effect': {
    title: 'Giọng',
    text: 'Hiệu ứng âm thanh áp lên audio. Echo tạo tiếng vang, Reverb tạo cảm giác phòng, Trầm làm giọng trầm hơn, Chipmunk làm giọng cao và nhanh.',
  },
};

function isActive(current: number, target: number) {
  return Math.abs(current - target) < 0.001;
}

interface SettingLabelProps {
  helpKey: HelpKey;
  isOpen: boolean;
  label: string;
  onToggle: (key: HelpKey) => void;
  subtle?: boolean;
}

function SettingLabel({
  helpKey,
  isOpen,
  label,
  onToggle,
  subtle = false,
}: SettingLabelProps) {
  return (
    <button
      type="button"
      className={`quick-settings-label-wrap ${isOpen ? 'open' : ''}`}
      onClick={() => onToggle(helpKey)}
      aria-expanded={isOpen}
      aria-label={`Bấm để xem hướng dẫn ${label}`}
      title={`Bấm để xem hướng dẫn ${label}`}
    >
      <span className={`quick-settings-label ${subtle ? 'subtle' : ''}`}>{label}</span>
      <span className={`quick-help-toggle ${isOpen ? 'open' : ''}`} aria-hidden="true" />
    </button>
  );
}

interface HelpPopoverProps {
  helpKey: HelpKey;
}

function HelpPopover({ helpKey }: HelpPopoverProps) {
  const content = helpContent[helpKey];

  return (
    <div className="quick-help-popover" role="note">
      <div className="quick-help-title">{content.title}</div>
      <div className="quick-help-text">{content.text}</div>
    </div>
  );
}

export function AdvancedPanel({
  autoPreset,
  onApplyAutoPreset,
  defaultImageDuration,
  onDefaultImageDurationChange,
  audioVolume,
  onAudioVolumeChange,
  videoSpeed,
  onVideoSpeedChange,
  transitionPreset,
  onTransitionPresetChange,
  transitionDuration,
  onTransitionDurationChange,
  filterPreset,
  onFilterPresetChange,
  effectPreset,
  onEffectPresetChange,
  animationIn,
  onAnimationInChange,
  animationOut,
  onAnimationOutChange,
  animationLoop,
  onAnimationLoopChange,
  audioFadeIn,
  onAudioFadeInChange,
  audioFadeOut,
  onAudioFadeOutChange,
  audioEffectPreset,
  onAudioEffectPresetChange,
}: AdvancedPanelProps) {
  const [openHelp, setOpenHelp] = useState<HelpKey | null>(null);
  const panelRef = useRef<HTMLElement | null>(null);

  useEffect(() => {
    function handlePointerDown(event: MouseEvent) {
      if (!panelRef.current?.contains(event.target as Node)) {
        setOpenHelp(null);
      }
    }

    function handleEscape(event: KeyboardEvent) {
      if (event.key === 'Escape') {
        setOpenHelp(null);
      }
    }

    document.addEventListener('mousedown', handlePointerDown);
    document.addEventListener('keydown', handleEscape);

    return () => {
      document.removeEventListener('mousedown', handlePointerDown);
      document.removeEventListener('keydown', handleEscape);
    };
  }, []);

  function toggleHelp(helpKey: HelpKey) {
    setOpenHelp((current) => (current === helpKey ? null : helpKey));
  }

  return (
    <section ref={panelRef} className="quick-settings">
      <div className="quick-settings-row">
        <SettingLabel
          helpKey="auto"
          isOpen={openHelp === 'auto'}
          label="Auto"
          onToggle={toggleHelp}
        />
        <div className="quick-chip-group">
          {autoPresets.map((preset) => (
            <button
              key={preset.value}
              type="button"
              className={`quick-chip ${autoPreset === preset.value ? 'active' : ''}`}
              onClick={() => onApplyAutoPreset(preset.value)}
            >
              {preset.label}
            </button>
          ))}
        </div>
        {openHelp === 'auto' && <HelpPopover helpKey="auto" />}
      </div>

      <div className="quick-settings-row">
        <SettingLabel
          helpKey="image"
          isOpen={openHelp === 'image'}
          label="Ảnh rời"
          onToggle={toggleHelp}
        />
        <div className="quick-chip-group">
          {imageDurationPresets.map((preset) => (
            <button
              key={preset}
              type="button"
              className={`quick-chip ${isActive(defaultImageDuration, preset) ? 'active' : ''}`}
              onClick={() => onDefaultImageDurationChange(preset)}
            >
              {preset}s
            </button>
          ))}
        </div>
        {openHelp === 'image' && <HelpPopover helpKey="image" />}
      </div>

      <div className="quick-settings-row">
        <SettingLabel
          helpKey="video"
          isOpen={openHelp === 'video'}
          label="Video"
          onToggle={toggleHelp}
        />
        <div className="quick-chip-group">
          {videoSpeedPresets.map((preset) => (
            <button
              key={preset}
              type="button"
              className={`quick-chip ${isActive(videoSpeed, preset) ? 'active' : ''}`}
              onClick={() => onVideoSpeedChange(preset)}
            >
              {preset.toFixed(2)}x
            </button>
          ))}
        </div>
        {openHelp === 'video' && <HelpPopover helpKey="video" />}
      </div>

      <div className="quick-settings-row">
        <SettingLabel
          helpKey="audio"
          isOpen={openHelp === 'audio'}
          label="Audio"
          onToggle={toggleHelp}
        />
        <div className="quick-chip-group">
          {audioVolumePresets.map((preset) => (
            <button
              key={preset.label}
              type="button"
              className={`quick-chip ${isActive(audioVolume, preset.value) ? 'active' : ''}`}
              onClick={() => onAudioVolumeChange(preset.value)}
            >
              {preset.label}
            </button>
          ))}
        </div>
        {openHelp === 'audio' && <HelpPopover helpKey="audio" />}
      </div>

      <div className="quick-settings-row">
        <SettingLabel
          helpKey="filter"
          isOpen={openHelp === 'filter'}
          label="Filter"
          onToggle={toggleHelp}
        />
        <div className="quick-chip-group">
          {filterPresets.map((preset) => (
            <button
              key={preset.value}
              type="button"
              className={`quick-chip ${filterPreset === preset.value ? 'active' : ''}`}
              onClick={() => onFilterPresetChange(preset.value)}
            >
              {preset.label}
            </button>
          ))}
        </div>
        {openHelp === 'filter' && <HelpPopover helpKey="filter" />}
      </div>

      <div className="quick-settings-row">
        <SettingLabel
          helpKey="effect"
          isOpen={openHelp === 'effect'}
          label="Effect"
          onToggle={toggleHelp}
        />
        <div className="quick-chip-group">
          {effectPresets.map((preset) => (
            <button
              key={preset.value}
              type="button"
              className={`quick-chip ${effectPreset === preset.value ? 'active' : ''}`}
              onClick={() => onEffectPresetChange(preset.value)}
            >
              {preset.label}
            </button>
          ))}
        </div>
        {openHelp === 'effect' && <HelpPopover helpKey="effect" />}
      </div>

      {/* ── Animations ── */}
      <div className="quick-settings-row">
        <SettingLabel
          helpKey="anim-in"
          isOpen={openHelp === 'anim-in'}
          label="Anim Vào"
          onToggle={toggleHelp}
        />
        <div className="quick-chip-group">
          {animInPresets.map((preset) => (
            <button
              key={preset.value}
              type="button"
              className={`quick-chip ${animationIn === preset.value ? 'active' : ''}`}
              onClick={() => onAnimationInChange(preset.value)}
            >
              {preset.label}
            </button>
          ))}
        </div>
        {openHelp === 'anim-in' && <HelpPopover helpKey="anim-in" />}
      </div>

      <div className="quick-settings-row">
        <SettingLabel
          helpKey="anim-out"
          isOpen={openHelp === 'anim-out'}
          label="Anim Ra"
          onToggle={toggleHelp}
        />
        <div className="quick-chip-group">
          {animOutPresets.map((preset) => (
            <button
              key={preset.value}
              type="button"
              className={`quick-chip ${animationOut === preset.value ? 'active' : ''}`}
              onClick={() => onAnimationOutChange(preset.value)}
            >
              {preset.label}
            </button>
          ))}
        </div>
        {openHelp === 'anim-out' && <HelpPopover helpKey="anim-out" />}
      </div>

      <div className="quick-settings-row">
        <SettingLabel
          helpKey="anim-loop"
          isOpen={openHelp === 'anim-loop'}
          label="Anim Lặp"
          onToggle={toggleHelp}
        />
        <div className="quick-chip-group">
          {animLoopPresets.map((preset) => (
            <button
              key={preset.value}
              type="button"
              className={`quick-chip ${animationLoop === preset.value ? 'active' : ''}`}
              onClick={() => onAnimationLoopChange(preset.value)}
            >
              {preset.label}
            </button>
          ))}
        </div>
        {openHelp === 'anim-loop' && <HelpPopover helpKey="anim-loop" />}
      </div>

      {/* ── Audio Fade ── */}
      <div className="quick-settings-row quick-settings-row-stack">
        <div className="quick-settings-inline">
          <SettingLabel
            helpKey="audio-fade"
            isOpen={openHelp === 'audio-fade'}
            label="Fade In"
            onToggle={toggleHelp}
          />
          <div className="quick-chip-group">
            {audioFadePresets.map((preset) => (
              <button
                key={`fin-${preset.value}`}
                type="button"
                className={`quick-chip ${isActive(audioFadeIn, preset.value) ? 'active' : ''}`}
                onClick={() => onAudioFadeInChange(preset.value)}
              >
                {preset.label}
              </button>
            ))}
          </div>
          {openHelp === 'audio-fade' && <HelpPopover helpKey="audio-fade" />}
        </div>
        <div className="quick-settings-inline quick-settings-inline-duration">
          <SettingLabel
            helpKey="audio-fade"
            isOpen={false}
            label="Fade Out"
            onToggle={toggleHelp}
            subtle
          />
          <div className="quick-chip-group">
            {audioFadePresets.map((preset) => (
              <button
                key={`fout-${preset.value}`}
                type="button"
                className={`quick-chip subtle ${isActive(audioFadeOut, preset.value) ? 'active' : ''}`}
                onClick={() => onAudioFadeOutChange(preset.value)}
              >
                {preset.label}
              </button>
            ))}
          </div>
        </div>
      </div>

      {/* ── Audio Effect ── */}
      <div className="quick-settings-row">
        <SettingLabel
          helpKey="audio-effect"
          isOpen={openHelp === 'audio-effect'}
          label="Giọng"
          onToggle={toggleHelp}
        />
        <div className="quick-chip-group">
          {audioEffectPresets.map((preset) => (
            <button
              key={preset.value}
              type="button"
              className={`quick-chip ${audioEffectPreset === preset.value ? 'active' : ''}`}
              onClick={() => onAudioEffectPresetChange(preset.value)}
            >
              {preset.label}
            </button>
          ))}
        </div>
        {openHelp === 'audio-effect' && <HelpPopover helpKey="audio-effect" />}
      </div>

      {/* ── Transitions ── */}
      <div className="quick-settings-row quick-settings-row-stack">
        <div className="quick-settings-inline">
          <SettingLabel
            helpKey="transition"
            isOpen={openHelp === 'transition'}
            label="Chuyển"
            onToggle={toggleHelp}
          />
          <div className="quick-chip-group">
            {transitionOptions.map((option) => (
              <button
                key={option.value}
                type="button"
                className={`quick-chip ${transitionPreset === option.value ? 'active' : ''}`}
                title={option.hint}
                onClick={() => {
                  onTransitionPresetChange(option.value);
                  if (option.defaultDuration > 0) {
                    onTransitionDurationChange(option.defaultDuration);
                  }
                }}
              >
                {option.label}
              </button>
            ))}
          </div>
          {openHelp === 'transition' && <HelpPopover helpKey="transition" />}
        </div>

        {transitionPreset !== 'none' && (
          <div className="quick-settings-inline quick-settings-inline-duration">
            <SettingLabel
              helpKey="transition-duration"
              isOpen={openHelp === 'transition-duration'}
              label="Độ dài"
              onToggle={toggleHelp}
              subtle
            />
            <div className="quick-chip-group">
              {transitionDurationPresets.map((preset) => (
                <button
                  key={preset}
                  type="button"
                  className={`quick-chip subtle ${isActive(transitionDuration, preset) ? 'active' : ''}`}
                  onClick={() => onTransitionDurationChange(preset)}
                >
                  {preset.toFixed(1)}s
                </button>
              ))}
            </div>
            {openHelp === 'transition-duration' && (
              <HelpPopover helpKey="transition-duration" />
            )}
          </div>
        )}
      </div>
    </section>
  );
}
