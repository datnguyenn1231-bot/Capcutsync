export interface ApiEndpoint {
  id: string;
  path: string;
  method: 'GET' | 'POST';
  nameVi: string;
  descVi: string;
  defaultBody: Record<string, unknown>;
}

export interface ApiGroup {
  id: string;
  name: string;
  icon: string;
  endpoints: ApiEndpoint[];
}

export const DEFAULT_API_BASE_URL = 'http://localhost:30000/openapi/capcut-mate/v1';

export const API_GROUPS: ApiGroup[] = [
  {
    id: 'draft',
    name: 'Quan ly Draft',
    icon: '📁',
    endpoints: [
      { id: 'create_draft', path: '/v1/create_draft', method: 'POST', nameVi: 'Tao Draft moi', descVi: 'Tao ban nhap moi voi kich thuoc tuy chinh.', defaultBody: { width: 1920, height: 1080 } },
      {
        id: 'quick_create_local',
        path: '/v1/quick_create_local',
        method: 'POST',
        nameVi: 'QuickCreate Local',
        descVi: 'Orchestration local-first tao draft, them media, audio va caption trong 1 request.',
        defaultBody: {
          width: 1080,
          height: 1920,
          media_items: [
            { source: 'C:\\media\\image1.jpg', media_type: 'image', duration_us: null },
            { source: 'C:\\media\\video1.mp4', media_type: 'video', duration_us: 5000000 },
          ],
          duration_per_image_seconds: 3,
          audio_source: 'C:\\media\\music.mp3',
          audio_volume: 1,
          captions: ['Dong 1', 'Dong 2'],
          text_color: '#ffffff',
          font_size: 8,
          alignment: 1,
        },
      },
      {
        id: 'quick_create_project_folders',
        path: '/v1/quick_create_project_folders',
        method: 'POST',
        nameVi: 'Batch Folder to Draft',
        descVi: 'Moi folder la 1 project va tao ra 1 draft.',
        defaultBody: {
          project_paths: ['C:\\Projects\\ProjectA', 'C:\\Projects\\ProjectB'],
          width: 1080,
          height: 1920,
          duration_per_image_seconds: 3,
          recursive: false,
          use_audio_from_folder: true,
          shared_audio_source: '',
          captions: ['Dong 1', 'Dong 2'],
          text_color: '#ffffff',
          font_size: 8,
          alignment: 1,
        },
      },
      { id: 'save_draft', path: '/v1/save_draft', method: 'POST', nameVi: 'Luu Draft', descVi: 'Luu ban nhap hien tai.', defaultBody: { draft_url: '' } },
      { id: 'get_draft', path: '/v1/get_draft', method: 'GET', nameVi: 'Lay Draft', descVi: 'Lay danh sach file theo draft_id.', defaultBody: { draft_id: '' } },
    ],
  },
  {
    id: 'media',
    name: 'Them Media',
    icon: '🎬',
    endpoints: [
      { id: 'add_videos', path: '/v1/add_videos', method: 'POST', nameVi: 'Them Video', descVi: 'Them video vao timeline draft.', defaultBody: { draft_url: '', video_infos: [], scene_timelines: null, alpha: 1, scale_x: 1, scale_y: 1, transform_x: 0, transform_y: 0 } },
      { id: 'add_audios', path: '/v1/add_audios', method: 'POST', nameVi: 'Them Audio', descVi: 'Them audio vao timeline.', defaultBody: { draft_url: '', audio_infos: [] } },
      { id: 'add_images', path: '/v1/add_images', method: 'POST', nameVi: 'Them Anh', descVi: 'Them anh vao timeline.', defaultBody: { draft_url: '', image_infos: [], alpha: 1, scale_x: 1, scale_y: 1, transform_x: 0, transform_y: 0 } },
      { id: 'add_sticker', path: '/v1/add_sticker', method: 'POST', nameVi: 'Them Sticker', descVi: 'Them sticker vao draft.', defaultBody: { draft_url: '', sticker_id: '', start: 0, end: 3000000, scale: 1, transform_x: 0, transform_y: 0 } },
      { id: 'add_captions', path: '/v1/add_captions', method: 'POST', nameVi: 'Them Phu de', descVi: 'Them subtitle vao draft.', defaultBody: { draft_url: '', captions: [], text_color: '#ffffff', font_size: 8, alignment: 1 } },
      { id: 'add_effects', path: '/v1/add_effects', method: 'POST', nameVi: 'Them Effect', descVi: 'Them hieu ung vao timeline.', defaultBody: { draft_url: '', effect_infos: [] } },
      { id: 'add_filters', path: '/v1/add_filters', method: 'POST', nameVi: 'Them Filter', descVi: 'Them bo loc vao timeline.', defaultBody: { draft_url: '', filter_infos: [] } },
      { id: 'add_masks', path: '/v1/add_masks', method: 'POST', nameVi: 'Them Mask', descVi: 'Them mat na vao segment.', defaultBody: { draft_url: '', segment_ids: [], name: 'circle', X: 0, Y: 0, width: 0.5, height: 0.5, feather: 0, rotation: 0, invert: false, roundCorner: 0 } },
      { id: 'add_keyframes', path: '/v1/add_keyframes', method: 'POST', nameVi: 'Them Keyframe', descVi: 'Them keyframe animation vao draft.', defaultBody: { draft_url: '', keyframes: [] } },
      { id: 'add_text_style', path: '/v1/add_text_style', method: 'POST', nameVi: 'Style chu', descVi: 'Tao rich-text style tu keyword.', defaultBody: { text: '', keyword: '', font_size: 8, keyword_color: '#ff0000', keyword_font_size: 10 } },
      { id: 'easy_create_material', path: '/v1/easy_create_material', method: 'POST', nameVi: 'Tao nhanh Material', descVi: 'One-shot tao audio, text, image, video cung luc.', defaultBody: { draft_url: '', audio_url: '', text: '', img_url: '', video_url: '', text_color: '#ffffff', font_size: 8, text_transform_y: -0.8 } },
    ],
  },
  {
    id: 'lookup',
    name: 'Tra cuu Tai nguyen',
    icon: '🔍',
    endpoints: [
      { id: 'get_text_animations', path: '/v1/get_text_animations', method: 'POST', nameVi: 'Animation chu', descVi: 'Lay danh sach animation cho text.', defaultBody: { mode: 'all', type: 'in' } },
      { id: 'get_image_animations', path: '/v1/get_image_animations', method: 'POST', nameVi: 'Animation anh', descVi: 'Lay danh sach animation cho anh.', defaultBody: { mode: 'all', type: 'in' } },
      { id: 'get_filters', path: '/v1/get_filters', method: 'POST', nameVi: 'Danh sach Filter', descVi: 'Lay danh sach bo loc mau.', defaultBody: { mode: 'all' } },
      { id: 'get_effects', path: '/v1/get_effects', method: 'POST', nameVi: 'Danh sach Effect', descVi: 'Lay danh sach hieu ung.', defaultBody: { mode: 'all' } },
      { id: 'get_text_effects', path: '/v1/get_text_effects', method: 'POST', nameVi: 'Hoa van chu', descVi: 'Lay danh sach kieu hoa van chu.', defaultBody: { mode: 'all' } },
      { id: 'search_sticker', path: '/v1/search_sticker', method: 'POST', nameVi: 'Tim Sticker', descVi: 'Tim kiem sticker theo tu khoa.', defaultBody: { keyword: '' } },
    ],
  },
  {
    id: 'timeline',
    name: 'Timeline va Infos',
    icon: '⏱',
    endpoints: [
      { id: 'timelines', path: '/v1/timelines', method: 'POST', nameVi: 'Tao Timeline', descVi: 'Tinh timeline tu duration va so luong segment.', defaultBody: { duration: 5000000, num: 5, start: 0, type: 'average' } },
      { id: 'audio_timelines', path: '/v1/audio_timelines', method: 'POST', nameVi: 'Timeline tu Audio', descVi: 'Tinh timeline tu danh sach audio.', defaultBody: { links: [] } },
      { id: 'audio_infos', path: '/v1/audio_infos', method: 'POST', nameVi: 'Sinh Audio Info', descVi: 'Sinh audio_info tu url va timeline.', defaultBody: { mp3_urls: [], timelines: [], volume: 1 } },
      { id: 'imgs_infos', path: '/v1/imgs_infos', method: 'POST', nameVi: 'Sinh Image Info', descVi: 'Sinh image_info object.', defaultBody: { imgs: [], timelines: [], height: 1080, width: 1920 } },
      { id: 'caption_infos', path: '/v1/caption_infos', method: 'POST', nameVi: 'Sinh Caption Info', descVi: 'Sinh caption_info object.', defaultBody: { texts: [], timelines: [], font_size: 8 } },
      { id: 'effect_infos', path: '/v1/effect_infos', method: 'POST', nameVi: 'Sinh Effect Info', descVi: 'Sinh effect_info object.', defaultBody: { effects: [], timelines: [] } },
      { id: 'filter_infos', path: '/v1/filter_infos', method: 'POST', nameVi: 'Sinh Filter Info', descVi: 'Sinh filter_info object.', defaultBody: { filters: [], timelines: [], intensities: [] } },
      { id: 'keyframes_infos', path: '/v1/keyframes_infos', method: 'POST', nameVi: 'Sinh Keyframe Info', descVi: 'Sinh keyframe_info.', defaultBody: { ctype: '', offsets: [], values: [], segment_infos: [], height: 1080, width: 1920 } },
      { id: 'video_infos', path: '/v1/video_infos', method: 'POST', nameVi: 'Sinh Video Info', descVi: 'Sinh video_info object.', defaultBody: { video_urls: [], timelines: [], height: 1080, width: 1920, volume: 1 } },
      { id: 'get_audio_duration', path: '/v1/get_audio_duration', method: 'POST', nameVi: 'Lay thoi luong Audio', descVi: 'Lay duration microseconds tu file mp3.', defaultBody: { mp3_url: '' } },
    ],
  },
  {
    id: 'render',
    name: 'Render va Xuat Video',
    icon: '🎥',
    endpoints: [
      { id: 'gen_video', path: '/v1/gen_video', method: 'POST', nameVi: 'Xuat Video', descVi: 'Kick hoat render video tu draft.', defaultBody: { draft_url: '', apiKey: '' } },
      { id: 'gen_video_status', path: '/v1/gen_video_status', method: 'POST', nameVi: 'Trang thai Render', descVi: 'Kiem tra trang thai render video hien tai.', defaultBody: { draft_url: '' } },
      { id: 'gen_video_active_count', path: '/v1/gen_video_active_count', method: 'GET', nameVi: 'So task dang Render', descVi: 'Dem so task render dang chay.', defaultBody: {} },
    ],
  },
  {
    id: 'utility',
    name: 'Tien ich',
    icon: '🔧',
    endpoints: [
      { id: 'get_url', path: '/v1/get_url', method: 'POST', nameVi: 'Trich xuat URL', descVi: 'Extract URL tu output string.', defaultBody: { output: '' } },
      { id: 'str_list_to_objs', path: '/v1/str_list_to_objs', method: 'POST', nameVi: 'String List to Objects', descVi: 'Chuyen danh sach chuoi thanh object.', defaultBody: { infos: '' } },
      { id: 'str_to_list', path: '/v1/str_to_list', method: 'POST', nameVi: 'String to List', descVi: 'Chuyen chuoi thanh danh sach.', defaultBody: { obj: '' } },
      { id: 'objs_to_str_list', path: '/v1/objs_to_str_list', method: 'POST', nameVi: 'Objects to String List', descVi: 'Chuyen danh sach object thanh chuoi.', defaultBody: { outputs: [] } },
    ],
  },
];

export function findEndpoint(endpointId: string) {
  for (const group of API_GROUPS) {
    const endpoint = group.endpoints.find((item) => item.id === endpointId);
    if (endpoint) {
      return { ...endpoint, groupName: group.name, groupIcon: group.icon };
    }
  }
  return null;
}

export function getTotalEndpoints() {
  return API_GROUPS.reduce((sum, group) => sum + group.endpoints.length, 0);
}
