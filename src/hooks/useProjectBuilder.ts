import { useCallback, useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { open as dialogOpen } from '@tauri-apps/plugin-dialog';
import type {
  AutoDetectResult,
  BatchBuildResult,
  BuildLog,
  BuildProgress,
  BuildRequest,
  BuildResult,
  ScanResult,
} from '../types';

function clamp(value: number, min: number, max: number) {
  return Math.min(max, Math.max(min, value));
}

const AUTO_PRESET_LABELS: Record<string, string> = {
  balanced: 'Tự động',
  beat: 'Beat nhanh',
  smooth: 'Mượt',
  review: 'Review',
  custom: 'Tắt',
};

export function useProjectBuilder() {
  const [mediaFolder, setMediaFolderState] = useState('');
  const [audioFolder, setAudioFolderState] = useState('');
  const [draftFolder, setDraftFolderState] = useState('');
  const [detectedMediaFiles, setDetectedMediaFiles] = useState<string[]>([]);
  const [detectedAudioFiles, setDetectedAudioFiles] = useState<string[]>([]);
  const [dropSummary, setDropSummary] = useState('');
  const [isDropActive, setIsDropActive] = useState(false);
  const [projectName, setProjectName] = useState('ep68');
  const [autoPreset, setAutoPreset] = useState('balanced');
  const [defaultImageDuration, setDefaultImageDurationState] = useState(5);
  const [audioVolume, setAudioVolumeState] = useState(1);
  const [videoSpeed, setVideoSpeedState] = useState(1);
  const [filterPreset, setFilterPresetState] = useState('none');
  const [effectPreset, setEffectPresetState] = useState('none');
  const [transitionPreset, setTransitionPresetState] = useState('blend');
  const [transitionDuration, setTransitionDurationState] = useState(0.8);
  const [animationIn, setAnimationInState] = useState('none');
  const [animationOut, setAnimationOutState] = useState('none');
  const [animationLoop, setAnimationLoopState] = useState('none');
  const [audioFadeIn, setAudioFadeInState] = useState(0);
  const [audioFadeOut, setAudioFadeOutState] = useState(0);
  const [audioEffectPreset, setAudioEffectPresetState] = useState('none');
  const [srtFile, setSrtFileState] = useState('');
  const [bgmFile, setBgmFileState] = useState('');
  const [bgmVolume, setBgmVolumeState] = useState(0.5);
  const [logs, setLogs] = useState<string[]>([]);
  const [progress, setProgress] = useState({ current: 0, total: 0 });
  const [isBuilding, setIsBuilding] = useState(false);
  const [status, setStatus] = useState<{ text: string; type: 'idle' | 'success' | 'error' | 'working' }>({
    text: 'Sẵn sàng.',
    type: 'idle',
  });
  const [projectInfo, setProjectInfo] = useState('');

  const addLog = useCallback((msg: string) => {
    setLogs((prev) => [...prev, msg]);
  }, []);

  const clearLogs = useCallback(() => {
    setLogs([]);
    setProgress({ current: 0, total: 0 });
  }, []);

  const markCustom = useCallback(() => {
    setAutoPreset('custom');
  }, []);

  const setMediaFolder = useCallback((value: string) => {
    setMediaFolderState(value);
    setDetectedMediaFiles([]);
  }, []);

  const setAudioFolder = useCallback((value: string) => {
    setAudioFolderState(value);
    setDetectedAudioFiles([]);
  }, []);

  const setDraftFolder = useCallback((value: string) => {
    setDraftFolderState(value);
  }, []);

  const setDefaultImageDuration = useCallback(
    (value: number) => {
      markCustom();
      setDefaultImageDurationState(clamp(value, 1, 20));
    },
    [markCustom],
  );

  const setAudioVolume = useCallback(
    (value: number) => {
      markCustom();
      setAudioVolumeState(clamp(value, 0, 2));
    },
    [markCustom],
  );

  const setVideoSpeed = useCallback(
    (value: number) => {
      markCustom();
      setVideoSpeedState(clamp(value, 0.5, 2));
    },
    [markCustom],
  );

  const setFilterPreset = useCallback(
    (value: string) => {
      markCustom();
      setFilterPresetState(value);
    },
    [markCustom],
  );

  const setEffectPreset = useCallback(
    (value: string) => {
      markCustom();
      setEffectPresetState(value);
    },
    [markCustom],
  );

  const setTransitionPreset = useCallback(
    (value: string) => {
      markCustom();
      setTransitionPresetState(value);
    },
    [markCustom],
  );

  const setTransitionDuration = useCallback(
    (value: number) => {
      markCustom();
      setTransitionDurationState(clamp(value, 0.2, 4));
    },
    [markCustom],
  );

  const setAnimationIn = useCallback(
    (value: string) => {
      markCustom();
      setAnimationInState(value);
    },
    [markCustom],
  );

  const setAnimationOut = useCallback(
    (value: string) => {
      markCustom();
      setAnimationOutState(value);
    },
    [markCustom],
  );

  const setAnimationLoop = useCallback(
    (value: string) => {
      markCustom();
      setAnimationLoopState(value);
    },
    [markCustom],
  );

  const setAudioFadeIn = useCallback(
    (value: number) => {
      markCustom();
      setAudioFadeInState(value);
    },
    [markCustom],
  );

  const setAudioFadeOut = useCallback(
    (value: number) => {
      markCustom();
      setAudioFadeOutState(value);
    },
    [markCustom],
  );

  const setAudioEffectPreset = useCallback(
    (value: string) => {
      markCustom();
      setAudioEffectPresetState(value);
    },
    [markCustom],
  );

  const setSrtFile = useCallback((value: string) => {
    setSrtFileState(value);
  }, []);

  const setBgmFile = useCallback((value: string) => {
    setBgmFileState(value);
  }, []);

  const setBgmVolume = useCallback(
    (value: number) => {
      setBgmVolumeState(clamp(value, 0, 1));
    },
    [],
  );

  const applyAutoPreset = useCallback(
    (preset: string) => {
      setAutoPreset(preset);

      switch (preset) {
        case 'custom':
          addLog('[AUTO] Đã tắt preset tự động, chuyển sang chỉnh tay');
          return;
        case 'beat':
          setDefaultImageDurationState(3);
          setAudioVolumeState(1);
          setVideoSpeedState(1.15);
          setFilterPresetState('vhs-iii');
          setEffectPresetState('light-glitch');
          setTransitionPresetState('flash-white');
          setTransitionDurationState(0.3);
          setAnimationInState('zoom-in');
          setAnimationOutState('none');
          setAnimationLoopState('shake');
          break;
        case 'smooth':
          setDefaultImageDurationState(5);
          setAudioVolumeState(0.8);
          setVideoSpeedState(1);
          setFilterPresetState('cold-blue');
          setEffectPresetState('gold-glow');
          setTransitionPresetState('blend');
          setTransitionDurationState(0.8);
          setAnimationInState('fade-in');
          setAnimationOutState('fade-out');
          setAnimationLoopState('breathe');
          break;
        case 'review':
          setDefaultImageDurationState(5);
          setAudioVolumeState(1);
          setVideoSpeedState(1);
          setFilterPresetState('retro-industrial');
          setEffectPresetState('none');
          setTransitionPresetState('slide-left');
          setTransitionDurationState(0.5);
          setAnimationInState('slide-left-in');
          setAnimationOutState('none');
          setAnimationLoopState('none');
          break;
        case 'balanced':
        default:
          setDefaultImageDurationState(5);
          setAudioVolumeState(1);
          setVideoSpeedState(1);
          setFilterPresetState('none');
          setEffectPresetState('none');
          setTransitionPresetState('blend');
          setTransitionDurationState(0.8);
          setAnimationInState('none');
          setAnimationOutState('none');
          setAnimationLoopState('none');
          break;
      }

      addLog(`[AUTO] Áp dụng preset: ${AUTO_PRESET_LABELS[preset] ?? preset}`);
    },
    [addLog],
  );

  useEffect(() => {
    invoke<string | null>('detect_projects')
      .then((path) => {
        if (path) {
          setDraftFolderState(path);
          setProjectInfo(`OK Đã phát hiện CapCut Draft: ${path}`);
        } else {
          setProjectInfo('Chưa tìm thấy thư mục CapCut Projects');
        }
      })
      .catch(() => {
        setProjectInfo('Không thể tự động tìm CapCut Projects');
      });
  }, []);

  useEffect(() => {
    const unlistenLog = listen<BuildLog>('build-log', (event) => {
      setLogs((prev) => [...prev, event.payload.message]);
    });

    const unlistenProgress = listen<BuildProgress>('build-progress', (event) => {
      setProgress({ current: event.payload.current, total: event.payload.total });
    });

    return () => {
      unlistenLog.then((fn) => fn());
      unlistenProgress.then((fn) => fn());
    };
  }, []);

  const autoDetectFromDrop = useCallback(
    async (paths: string[]) => {
      const uniquePaths = Array.from(new Set(paths.filter(Boolean)));
      if (uniquePaths.length === 0) return;

      setStatus({ text: 'Đang tự nhận diện dữ liệu kéo thả...', type: 'working' });

      try {
        const result = await invoke<AutoDetectResult>('auto_detect_inputs', { paths: uniquePaths });

        if (result.media_count === 0 && result.audio_count === 0 && !result.draft_folder) {
          setDropSummary('Chưa tìm thấy media, audio hoặc CapCut Draft trong dữ liệu vừa thả.');
          setStatus({ text: 'Chưa nhận diện được dữ liệu phù hợp', type: 'error' });
          return;
        }

        const summaryParts: string[] = [];

        if (result.media_count > 0) {
          setDetectedMediaFiles(result.media_files);
          setMediaFolderState(result.media_folder ?? `[AUTO] ${result.media_count} media từ nhiều thư mục`);
          summaryParts.push(`${result.media_count} media`);
        }

        if (result.audio_count > 0) {
          setDetectedAudioFiles(result.audio_files);
          setAudioFolderState(result.audio_folder ?? `[AUTO] ${result.audio_count} audio từ nhiều thư mục`);
          summaryParts.push(`${result.audio_count} audio`);
        }

        if (result.draft_folder) {
          setDraftFolderState(result.draft_folder);
          summaryParts.push('CapCut Draft');
        }

        const summary = `Đã quét ${uniquePaths.length} mục và tự nhận diện: ${summaryParts.join(' | ')}`;
        setDropSummary(summary);
        addLog(`[AUTO] ${summary}`);
        setStatus({ text: 'Kéo thả xong, app đã tự nhận diện dữ liệu', type: 'success' });
      } catch (err: any) {
        addLog(`[ERROR] ${err}`);
        setDropSummary('Không thể quét dữ liệu kéo thả.');
        setStatus({ text: 'Lỗi nhận diện dữ liệu kéo thả', type: 'error' });
      }
    },
    [addLog],
  );

  useEffect(() => {
    let unlistenDrop: (() => void) | undefined;

    getCurrentWindow()
      .onDragDropEvent((event) => {
        if (event.payload.type === 'enter' || event.payload.type === 'over') {
          setIsDropActive(true);
          return;
        }

        if (event.payload.type === 'leave') {
          setIsDropActive(false);
          return;
        }

        if (event.payload.type === 'drop') {
          setIsDropActive(false);
          void autoDetectFromDrop(event.payload.paths);
        }
      })
      .then((unlisten) => {
        unlistenDrop = unlisten;
      });

    return () => {
      unlistenDrop?.();
    };
  }, [autoDetectFromDrop]);

  const build = useCallback(async () => {
    if (isBuilding) return;
    if (!mediaFolder && detectedMediaFiles.length === 0) {
      setStatus({ text: 'Chọn thư mục ẢNH / VIDEO!', type: 'error' });
      return;
    }
    if (!draftFolder) {
      setStatus({ text: 'Chọn thư mục CapCut Draft!', type: 'error' });
      return;
    }

    setIsBuilding(true);
    clearLogs();
    setStatus({ text: 'Đang quét file...', type: 'working' });

    try {
      const mediaScan: ScanResult =
        detectedMediaFiles.length > 0
          ? { files: detectedMediaFiles, count: detectedMediaFiles.length }
          : await invoke<ScanResult>('scan_media', { folder: mediaFolder });

      if (mediaScan.count === 0) {
        setStatus({ text: 'Không tìm thấy ảnh hoặc video!', type: 'error' });
        setIsBuilding(false);
        return;
      }

      let audioScan: ScanResult =
        detectedAudioFiles.length > 0
          ? { files: detectedAudioFiles, count: detectedAudioFiles.length }
          : { files: [], count: 0 };

      if (detectedAudioFiles.length === 0 && audioFolder) {
        audioScan = await invoke<ScanResult>('scan_audio', { folder: audioFolder });
      }

      const nImg = mediaScan.files.filter((file) => {
        const ext = file.toLowerCase();
        return (
          !ext.endsWith('.mp4') &&
          !ext.endsWith('.mov') &&
          !ext.endsWith('.avi') &&
          !ext.endsWith('.mkv') &&
          !ext.endsWith('.webm') &&
          !ext.endsWith('.m4v') &&
          !ext.endsWith('.wmv') &&
          !ext.endsWith('.flv')
        );
      }).length;
      const nVid = mediaScan.count - nImg;

      addLog(
        `[BUILD] ${projectName} | ${mediaScan.count} media (${nImg} ảnh + ${nVid} video) | ${audioScan.count} audio`,
      );
      addLog(
        `[ADV] preset ${AUTO_PRESET_LABELS[autoPreset] ?? autoPreset} | ảnh rời ${defaultImageDuration.toFixed(1)}s | video ${videoSpeed.toFixed(2)}x | volume ${Math.round(audioVolume * 100)}% | filter ${filterPreset} | effect ${effectPreset} | chuyển ${transitionPreset}`,
      );
      setStatus({ text: 'Đang tạo project...', type: 'working' });

      const request: BuildRequest = {
        media_files: mediaScan.files,
        audio_files: audioScan.files,
        project_name: projectName || 'Project',
        draft_folder: draftFolder,
        default_image_duration_s: defaultImageDuration,
        audio_volume: audioVolume,
        video_speed: videoSpeed,
        transition_preset: transitionPreset,
        transition_duration_s: transitionDuration,
        filter_preset: filterPreset === 'none' ? '' : filterPreset,
        effect_preset: effectPreset === 'none' ? '' : effectPreset,
        animation_in: animationIn === 'none' ? '' : animationIn,
        animation_out: animationOut === 'none' ? '' : animationOut,
        animation_loop: animationLoop === 'none' ? '' : animationLoop,
        audio_fade_in_s: audioFadeIn,
        audio_fade_out_s: audioFadeOut,
        audio_effect_preset: audioEffectPreset === 'none' ? '' : audioEffectPreset,
        srt_file: srtFile,
        bgm_file: bgmFile,
        bgm_volume: bgmVolume,
      };

      const result = await invoke<BuildResult>('build_project', { request });

      const totalSec = Math.floor(result.total_duration_us / 1_000_000);
      const m = Math.floor(totalSec / 60);
      const s = totalSec % 60;
      addLog(`[DONE] ${m}p ${s}s`);
      setStatus({ text: 'Xong! Tắt CapCut hoàn toàn rồi mở lại.', type: 'success' });
    } catch (err: any) {
      addLog(`[ERROR] ${err}`);
      setStatus({ text: 'Lỗi - xem log', type: 'error' });
    } finally {
      setIsBuilding(false);
    }
  }, [
    mediaFolder,
    audioFolder,
    draftFolder,
    projectName,
    isBuilding,
    clearLogs,
    addLog,
    detectedMediaFiles,
    detectedAudioFiles,
    defaultImageDuration,
    audioVolume,
    videoSpeed,
    filterPreset,
    effectPreset,
    transitionPreset,
    transitionDuration,
    animationIn,
    animationOut,
    animationLoop,
    audioFadeIn,
    audioFadeOut,
    audioEffectPreset,
    srtFile,
    autoPreset,
  ]);

  const repair = useCallback(async () => {
    if (isBuilding) return;
    if (!draftFolder) {
      setStatus({ text: 'Chọn thư mục CapCut Draft trước!', type: 'error' });
      return;
    }

    setIsBuilding(true);
    clearLogs();
    addLog('[REPAIR] Đang sửa lỗi...');
    setStatus({ text: 'Đang repair...', type: 'working' });

    try {
      const count = await invoke<number>('repair_all', { draftFolder });
      setStatus({ text: `Sửa xong! ${count} project. Tắt và mở lại CapCut.`, type: 'success' });
    } catch (err: any) {
      addLog(`[ERROR] ${err}`);
      setStatus({ text: 'Lỗi - xem log', type: 'error' });
    } finally {
      setIsBuilding(false);
    }
  }, [draftFolder, isBuilding, clearLogs, addLog]);

  const batchBuild = useCallback(async () => {
    if (isBuilding) return;
    if (!draftFolder) {
      setStatus({ text: 'Chọn thư mục CapCut Draft trước!', type: 'error' });
      return;
    }

    const selected = await dialogOpen({
      directory: true,
      multiple: true,
      title: 'Chọn các thư mục chứa ảnh/video để tạo batch project',
    });

    if (!selected || (Array.isArray(selected) && selected.length === 0)) return;

    const folders = Array.isArray(selected) ? selected : [selected];

    setIsBuilding(true);
    clearLogs();
    addLog(`[BATCH] Tạo ${folders.length} projects...`);
    setStatus({ text: `Đang batch build ${folders.length} folders...`, type: 'working' });

    try {
      const result = await invoke<BatchBuildResult>('quick_create_project_folders', {
        request: {
          folders,
          draft_folder: draftFolder,
          project_name_prefix: projectName || 'Batch',
          default_image_duration_s: defaultImageDuration,
          audio_volume: audioVolume,
          video_speed: videoSpeed,
          transition_preset: transitionPreset,
          transition_duration_s: transitionDuration,
          filter_preset: filterPreset === 'none' ? '' : filterPreset,
          effect_preset: effectPreset === 'none' ? '' : effectPreset,
          audio_fade_in_s: audioFadeIn,
          audio_fade_out_s: audioFadeOut,
          audio_effect_preset: audioEffectPreset === 'none' ? '' : audioEffectPreset,
        },
      });

      addLog(`[BATCH] ✅ Tạo ${result.created_count} | ⏭ Bỏ qua ${result.skipped_count}`);
      for (const skip of result.skipped) {
        addLog(`  ⏭ ${skip}`);
      }
      setStatus({ text: `Batch xong! ${result.created_count} project. Tắt rồi mở lại CapCut.`, type: 'success' });
    } catch (err: any) {
      addLog(`[ERROR] ${err}`);
      setStatus({ text: 'Lỗi batch build - xem log', type: 'error' });
    } finally {
      setIsBuilding(false);
    }
  }, [
    isBuilding, draftFolder, projectName, clearLogs, addLog,
    defaultImageDuration, audioVolume, videoSpeed,
    transitionPreset, transitionDuration, filterPreset, effectPreset,
    audioFadeIn, audioFadeOut, audioEffectPreset,
  ]);

  return {
    mediaFolder,
    setMediaFolder,
    audioFolder,
    setAudioFolder,
    draftFolder,
    setDraftFolder,
    projectName,
    setProjectName,
    autoPreset,
    applyAutoPreset,
    defaultImageDuration,
    setDefaultImageDuration,
    audioVolume,
    setAudioVolume,
    videoSpeed,
    setVideoSpeed,
    filterPreset,
    setFilterPreset,
    effectPreset,
    setEffectPreset,
    transitionPreset,
    setTransitionPreset,
    transitionDuration,
    setTransitionDuration,
    animationIn,
    setAnimationIn,
    animationOut,
    setAnimationOut,
    animationLoop,
    setAnimationLoop,
    audioFadeIn,
    setAudioFadeIn,
    audioFadeOut,
    setAudioFadeOut,
    audioEffectPreset,
    setAudioEffectPreset,
    srtFile,
    setSrtFile,
    bgmFile,
    setBgmFile,
    bgmVolume,
    setBgmVolume,
    logs,
    progress,
    isBuilding,
    status,
    projectInfo,
    dropSummary,
    isDropActive,
    build,
    batchBuild,
    repair,
    clearLogs,
  };
}

export type ProjectBuilderState = ReturnType<typeof useProjectBuilder>;
