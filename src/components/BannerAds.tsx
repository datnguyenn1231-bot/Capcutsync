import { openUrl } from '@tauri-apps/plugin-opener';

const TOOLS = [
  {
    icon: '🚀',
    name: 'AiOLauncher',
    desc: 'Dịch sub, review film, xử lý nhanh trên web.',
    cta: 'Mở tool',
    href: 'https://aiolauncher.netlify.app/',
  },
  {
    icon: '🎨',
    name: 'Prompt Studio',
    desc: 'Tạo prompt đồng bộ nhân vật, thao tác trực quan.',
    cta: 'Mở tool',
    href: 'https://buihuubac.github.io/prompt-studio/',
  },
  {
    icon: '🔥',
    name: 'Minimax',
    desc: 'Dịch vụ clone, liên hệ và hỗ trợ triển khai.',
    cta: 'Liên hệ',
    href: 'https://zalo.me/0343866931',
  },
];

export function BannerAds() {
  const openLink = async (url: string) => {
    try {
      await openUrl(url);
    } catch (e) {
      console.error(e);
    }
  };

  return (
    <section className="banner-section compact-links">
      <div className="banner-panel-head">
        <span className="banner-label compact">Công cụ liên quan</span>
        <button className="banner-contact-link" onClick={() => openLink('https://zalo.me/0343866931')}>
          💬 Zalo 0343.866.931
        </button>
      </div>

      <div className="promo-card-list">
        {TOOLS.map((tool) => (
          <button key={tool.name} className="promo-card" onClick={() => openLink(tool.href)} title={tool.href}>
            <div className="promo-card-top">
              <span className="promo-card-icon">{tool.icon}</span>
              <div className="promo-card-copy">
                <span className="promo-card-name">{tool.name}</span>
                <span className="promo-card-desc">{tool.desc}</span>
              </div>
            </div>
            <span className="promo-card-cta">{tool.cta}</span>
          </button>
        ))}
      </div>
    </section>
  );
}
