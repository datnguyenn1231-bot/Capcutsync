export interface TransitionOption {
  value: string;
  label: string;
  hint: string;
  defaultDuration: number;
}

export const transitionOptions: TransitionOption[] = [
  {
    value: 'none',
    label: 'Không chuyển cảnh',
    hint: 'Giữ nguyên các clip nối liền nhau.',
    defaultDuration: 0,
  },
  {
    value: 'blend',
    label: 'Hòa trộn',
    hint: 'Chuyển nhẹ, hợp với ảnh và slideshow.',
    defaultDuration: 1,
  },
  {
    value: 'slide-left',
    label: 'Trượt trái',
    hint: 'Dịch khung hình sang trái để nối cảnh.',
    defaultDuration: 0.5,
  },
  {
    value: 'blur',
    label: 'Mờ mềm',
    hint: 'Làm mờ giữa hai cảnh, dễ dùng trong video cảm xúc.',
    defaultDuration: 0.5,
  },
  {
    value: 'flash-white',
    label: 'Flash trắng',
    hint: 'Nhanh và mạnh, hợp clip beat nhanh.',
    defaultDuration: 0.4,
  },
  {
    value: 'glitch',
    label: 'Nhiễu sóng',
    hint: 'Phong cách glitch, hợp montage và hook.',
    defaultDuration: 1,
  },
];
