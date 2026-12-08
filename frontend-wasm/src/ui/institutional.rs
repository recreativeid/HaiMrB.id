use crate::store::{app_url, esc, resolve_asset, AppState};

pub fn render_institutional(state: &AppState, active_tab: &str) -> String {
    let tabs = [
        ("profil", "Profil & Legalitas", "/profil"),
        ("redaksi", "Susunan Redaksi", "/redaksi"),
        ("kode-etik", "Kode Etik", "/kode-etik"),
        ("pedoman", "Pedoman Media Siber", "/pedoman-media-siber"),
        ("privacy", "Kebijakan Privasi", "/privacy-policy"),
        ("disclaimer", "Disclaimer", "/disclaimer"),
        ("dewan-pers", "Dewan PERS", "/dewan-pers"),
    ];

    let mut tab_strip = String::new();
    for (id, label, path) in tabs {
        tab_strip.push_str(&format!(
            r#"<a class="tab-pill {act}" data-nav="{p}" href="{href}">{lbl}</a>"#,
            act = if id == active_tab { "active" } else { "" },
            p = path,
            href = esc(&app_url(path)),
            lbl = label,
        ));
    }

    let body = match active_tab {
        "redaksi" => render_redaksi_tab(state),
        "kode-etik" => render_kode_etik_tab(),
        "pedoman" => render_pedoman_tab(),
        "privacy" => render_privacy_tab(),
        "disclaimer" => render_disclaimer_tab(),
        "dewan-pers" => render_dewan_pers_tab(),
        _ => render_profil_tab(state),
    };

    format!(
        r#"
<div class="container main-wrap">
  <div class="tab-strip">{tab_strip}</div>
  {body}
</div>"#,
        tab_strip = tab_strip,
        body = body,
    )
}

fn render_profil_tab(state: &AppState) -> String {
    let s = &state.db.settings;
    let bumper = state.official_bumper_video();
    format!(
        r#"
<div class="page-banner">
  <div style="font-size:11px;font-weight:900;color:#f5b700;text-transform:uppercase;">Profil Perusahaan Pers</div>
  <h1>HAI Mr B.id — MEDIA MULTIPLATFORM HAI MR B NEWS</h1>
  <p style="margin:0;font-size:13px;color:#dbeafe;">Dikelola oleh {company}</p>
</div>

<div class="desk-card" style="padding:22px;margin-bottom:20px;">
  <div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(300px,1fr));gap:24px;align-items:start;">
    <div>
      <div style="display:flex;align-items:center;gap:14px;margin-bottom:14px;">
        <img src="{logo}" alt="Logo Resmi HAI MR B News" style="height:76px;width:76px;border-radius:50%;border:2px solid #0b3c9d;" />
        <div>
          <h2 style="margin:0;color:#082567;font-size:20px;">HAI Mr B.id (HAI MR B News)</h2>
          <div style="color:#d9141d;font-size:12px;font-weight:800;">{tagline}</div>
        </div>
      </div>
      <p style="font-size:13px;color:#334155;line-height:1.7;">
        Media Multiplatform <strong>HAI MR B News (HAI Mr B.id)</strong> dikelola oleh <strong>{company}</strong>.
        Menghadirkan jurnalisme cepat, akurat, berimbang, serta terintegrasi di kanal web, YouTube, Instagram, Facebook, TikTok, dan X.
      </p>
      <div style="display:grid;grid-template-columns:1fr 1fr;gap:10px;margin-top:14px;">
        <div style="background:#edf3ff;padding:10px;border-radius:5px;font-size:12px;">
          <span style="font-size:10px;color:#64748b;display:block;font-weight:800;">NOMOR AHU</span>
          <strong>{ahu}</strong>
        </div>
        <div style="background:#edf3ff;padding:10px;border-radius:5px;font-size:12px;">
          <span style="font-size:10px;color:#64748b;display:block;font-weight:800;">NPWP PERUSAHAAN</span>
          <strong>{npwp}</strong>
        </div>
        <div style="background:#fff1f2;padding:10px;border-radius:5px;font-size:12px;">
          <span style="font-size:10px;color:#64748b;display:block;font-weight:800;">NIB</span>
          <strong>{nib}</strong>
        </div>
        <div style="background:#fff1f2;padding:10px;border-radius:5px;font-size:12px;">
          <span style="font-size:10px;color:#64748b;display:block;font-weight:800;">KBLI</span>
          <strong>{kbli}</strong>
        </div>
      </div>
    </div>

    <div class="tv-monitor">
      <div class="desk-card-head red-head"><span>📺 Video Bumper Logo Official</span></div>
      <video src="{bumper_src}" poster="{logo}" controls playsinline></video>
      <div class="tv-bar">
        <span>Identitas Siaran Multiplatform HAI MR B News</span>
      </div>
    </div>
  </div>
</div>

<div id="kontak" class="desk-card" style="background:linear-gradient(120deg,#04153b,#0b3c9d);color:#fff;padding:22px;border-bottom:4px solid #d9141d;">
  <h2 style="margin:0 0 12px;color:#f5b700;font-size:18px;">Alamat Redaksi, Hotline WA, Marketing &amp; Iklan</h2>
  <div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(220px,1fr));gap:14px;font-size:12.5px;">
    <div style="background:rgba(255,255,255,0.1);padding:14px;border-radius:5px;">
      <strong>📍 Alamat Redaksi</strong>
      <p style="margin:6px 0 0;color:#dbeafe;">{addr}</p>
    </div>
    <div style="background:rgba(255,255,255,0.1);padding:14px;border-radius:5px;">
      <strong>📞 Hotline / WhatsApp</strong>
      <p style="margin:6px 0 0;">
        <a href="https://wa.me/628138839049" target="_blank" style="color:#f5b700;display:block;">WA 1: 08138839049</a>
        <a href="https://wa.me/628981256242" target="_blank" style="color:#f5b700;display:block;">WA 2: 08981256242</a>
      </p>
    </div>
    <div style="background:rgba(255,255,255,0.1);padding:14px;border-radius:5px;">
      <strong>✉️ Email &amp; Divisi Usaha</strong>
      <p style="margin:6px 0 0;color:#dbeafe;">
        Email: {email}<br/>
        Marketing: Sanita/Endel &bull; Sirkulasi: Pepen &bull; Iklan: Tarsidi
      </p>
    </div>
  </div>
</div>"#,
        company = esc(&s.company_name),
        logo = esc(&resolve_asset("/images/logo-haimrb.jpg")),
        tagline = esc(&s.site_tagline),
        ahu = esc(&s.company_ahu),
        npwp = esc(&s.company_npwp),
        nib = esc(&s.company_nib),
        kbli = esc(&s.company_kbli),
        bumper_src = esc(&resolve_asset(&bumper.video_url)),
        addr = esc(&s.office_address),
        email = esc(&s.redaksi_email),
    )
}

fn render_redaksi_tab(state: &AppState) -> String {
    let mut cards = String::new();
    for m in state.sorted_editorial() {
        cards.push_str(&format!(
            r#"
<div class="redaksi-card">
  <span style="font-size:10px;font-weight:900;text-transform:uppercase;color:#d9141d;">{div}</span>
  <h3 style="margin:3px 0;font-size:14.5px;color:#082567;">{name}</h3>
  <div style="font-size:12px;font-weight:800;color:#0f172a;">{pos}</div>
  <div style="font-size:11.5px;color:#64748b;margin-top:4px;">{desc}</div>
</div>"#,
            div = esc(&m.division),
            name = esc(&m.name),
            pos = esc(if m.position.is_empty() { &m.role } else { &m.position }),
            desc = esc(&m.description),
        ));
    }

    format!(
        r#"
<div class="page-banner">
  <div style="font-size:11px;font-weight:900;color:#f5b700;text-transform:uppercase;">Dewan Redaksi &amp; Biro Daerah</div>
  <h1>SUSUNAN REDAKSI HAI MR B NEWS</h1>
  <p style="margin:0;font-size:13px;color:#dbeafe;">{company} &bull; AHU-003311.AH.01.31.2022 &bull; KBLI 63122 &amp; 58130</p>
</div>

<div class="desk-card" style="padding:20px;margin-bottom:20px;">
  <div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(280px,1fr));gap:16px;margin-bottom:20px;">
    <div style="background:#edf3ff;padding:16px;border-radius:6px;border-left:4px solid #0b3c9d;font-size:13px;line-height:1.7;">
      <div><strong style="color:#d9141d;">Pemimpin Perusahaan / Redaksi:</strong><br/><strong style="font-size:16px;color:#082567;">MOH RIFAI</strong></div>
      <div style="margin-top:8px;"><strong style="color:#d9141d;">Penasehat Hukum:</strong><br/>Dr. H. Harmono, SH, MH</div>
      <div style="margin-top:8px;"><strong style="color:#d9141d;">Redaktur Pelaksana:</strong><br/>Mohammad Abdillah Farhan</div>
      <div style="margin-top:8px;"><strong style="color:#d9141d;">Redaktur:</strong><br/>Ana Sumianah, Naufal Rifan Analisa, Mohammad Alfian Darmawan</div>
    </div>
    <div style="background:#fff1f2;padding:16px;border-radius:6px;border-left:4px solid #d9141d;font-size:12.5px;line-height:1.7;">
      <strong style="color:#d9141d;text-transform:uppercase;display:block;margin-bottom:6px;">Wartawan / Reporter Biro Daerah</strong>
      <div><strong>CIREBON:</strong> Mohammad Abdul Mukti, Maesaroh</div>
      <div><strong>JAKARTA:</strong> Sunariyadi</div>
      <div><strong>BEKASI:</strong> Mohammad Wahidin, Reza, Arya</div>
      <div><strong>SUBANG:</strong> Mohammad Jumadi, Faizal, Sammy</div>
      <div><strong>BANDUNG:</strong> Andriyani</div>
      <div><strong>CIAMIS:</strong> Nurmawan, Wina</div>
      <div style="margin-top:10px;padding-top:8px;border-top:1px solid #fecdd3;">
        <strong>MARKETING:</strong> Sanita/Endel &bull; <strong>SIRKULASI:</strong> Pepen &bull; <strong>IKLAN:</strong> Tarsidi
      </div>
    </div>
  </div>
  <div class="redaksi-grid">{cards}</div>
</div>"#,
        company = esc(&state.db.settings.company_name),
        cards = cards,
    )
}

fn render_kode_etik_tab() -> String {
    let pasal = [
        ("Pasal 1", "Wartawan Indonesia bersikap independen, menghasilkan berita yang akurat, berimbang, dan tidak beritikad buruk."),
        ("Pasal 2", "Wartawan Indonesia menempuh cara-cara yang profesional dalam melaksanakan tugas jurnalistik."),
        ("Pasal 3", "Wartawan Indonesia selalu menguji informasi, memberitakan secara berimbang, tidak mencampurkan fakta dan opini yang menghakimi, serta menerapkan asas praduga tak bersalah."),
        ("Pasal 4", "Wartawan Indonesia tidak membuat berita bohong, fitnah, sadis, dan cabul."),
        ("Pasal 5", "Wartawan Indonesia tidak menyebutkan dan menyiarkan identitas korban kejahatan asusila dan tidak menyebutkan identitas anak yang menjadi pelaku kejahatan."),
        ("Pasal 6", "Wartawan Indonesia tidak menyalahgunakan profesi dan tidak menerima suap."),
        ("Pasal 7", "Wartawan Indonesia memiliki hak tolak, menghargai ketentuan embargo, informasi latar belakang, dan off the record."),
        ("Pasal 8", "Wartawan Indonesia tidak menulis atau menyiarkan berita berdasarkan prasangka atau diskriminasi SARA."),
        ("Pasal 9", "Wartawan Indonesia menghormati hak narasumber tentang kehidupan pribadinya, kecuali untuk kepentingan publik."),
        ("Pasal 10", "Wartawan Indonesia segera mencabut, meralat, dan memperbaiki berita yang keliru disertai permintaan maaf."),
        ("Pasal 11", "Wartawan Indonesia melayani hak jawab dan hak koreksi secara proporsional."),
    ];
    let mut items = String::new();
    for (p, d) in pasal {
        items.push_str(&format!(
            r#"<div style="padding:12px;border:1px solid #d8e0ee;border-left:4px solid #0b3c9d;border-radius:4px;margin-bottom:10px;background:#f8fafc;"><strong style="color:#082567;">{}</strong><p style="margin:4px 0 0;font-size:13px;color:#334155;">{}</p></div>"#,
            p, d
        ));
    }
    format!(r#"<div class="page-banner"><h1>KODE ETIK JURNALISTIK (KEJ)</h1><p style="margin:0;">Pedoman Etika Profesi Wartawan HAI Mr B.id</p></div><div class="desk-card" style="padding:20px;">{}</div>"#, items)
}

fn render_pedoman_tab() -> String {
    let butir = [
        ("1. Ruang Lingkup Media Siber", "Media Siber adalah segala bentuk media yang menggunakan wahana internet dan melaksanakan kegiatan jurnalistik sesuai UU Pers."),
        ("2. Verifikasi & Keberimbangan", "Setiap berita wajib melalui proses verifikasi dan memenuhi prinsip akurasi serta keberimbangan."),
        ("3. Isi Buatan Pengguna (Komentar)", "Komentar pembaca wajib memenuhi ketentuan hukum dan dimoderasi secara berkala oleh redaksi."),
        ("4. Ralat, Koreksi & Hak Jawab", "Mengacu pada UU Pers, KEJ, dan Pedoman Hak Jawab Dewan Pers melalui email haimrbid@gmail.com."),
        ("5. Pencabutan Berita", "Berita yang telah terbit hanya dapat dicabut sesuai rekomendasi Dewan Pers atau alasan hukum yang sah."),
        ("6. Iklan & Advertorial", "Media siber membedakan secara tegas antara produk berita jurnalistik dan konten iklan / advertorial berbayar."),
    ];
    let mut items = String::new();
    for (t, d) in butir {
        items.push_str(&format!(
            r#"<div style="padding:12px;border:1px solid #d8e0ee;border-left:4px solid #d9141d;border-radius:4px;margin-bottom:10px;background:#fff;"><strong style="color:#d9141d;">{}</strong><p style="margin:4px 0 0;font-size:13px;color:#334155;">{}</p></div>"#,
            t, d
        ));
    }
    format!(r#"<div class="page-banner"><h1>PEDOMAN PEMBERITAAN MEDIA SIBER</h1><p style="margin:0;">Peraturan Dewan Pers No. 1/Peraturan-DP/III/2012</p></div><div class="desk-card" style="padding:20px;">{}</div>"#, items)
}

fn render_privacy_tab() -> String {
    r#"
<div class="page-banner"><h1>KEBIJAKAN PRIVASI (PRIVACY POLICY)</h1><p style="margin:0;">Perlindungan Data Pembaca &amp; Narasumber HAI Mr B.id</p></div>
<div class="desk-card" style="padding:20px;font-size:13.5px;line-height:1.7;color:#334155;">
  <p><strong>1. Pengumpulan Data:</strong> PT. Haji Abdullah Iman Cirebon hanya menyimpan informasi yang diberikan secara sukarela seperti komentar pembaca atau korespondensi ke email redaksi <strong>haimrbid@gmail.com</strong>.</p>
  <p><strong>2. Penyimpanan Lokal Browser:</strong> Portal menggunakan penyimpanan browser untuk mengingat berita tersimpan (bookmarks) serta preferensi baca pengguna.</p>
  <p><strong>3. Perlindungan Narasumber:</strong> Sesuai UU Pers No. 40 Tahun 1999, identitas narasumber rahasia dilindungi secara mutlak berdasarkan Hak Tolak Wartawan.</p>
</div>"#.to_string()
}

fn render_disclaimer_tab() -> String {
    r#"
<div class="page-banner"><h1>DISCLAIMER &amp; LEGALITAS RESMI</h1><p style="margin:0;">PT. Haji Abdullah Iman Cirebon (PT HAI Cirebon)</p></div>
<div class="desk-card" style="padding:20px;font-size:13.5px;line-height:1.7;color:#334155;">
  <p><strong>1. Badan Hukum Penerbit:</strong> Media Multiplatform HAI MR B News (HAI Mr B.id) diterbitkan oleh PT. Haji Abdullah Iman Cirebon (AHU-003311.AH.01.31.2022, NPWP 65.141.632-455.000, NIB 2204220018356, KBLI 63122 &amp; 58130).</p>
  <p><strong>2. Identitas Resmi Wartawan:</strong> Seluruh wartawan HAI MR B News dibekali KTA dan Surat Tugas resmi serta namanya tercantum pada halaman Susunan Redaksi situs ini.</p>
  <p><strong>3. Larangan Gratifikasi:</strong> Wartawan dilarang meminta atau menerima imbalan dalam bentuk apapun dari narasumber. Aduan dapat dilaporkan melalui Hotline 08138839049 / 08981256242.</p>
</div>"#.to_string()
}

fn render_dewan_pers_tab() -> String {
    r#"
<div class="page-banner"><h1>DEWAN PERS &amp; HUKUM PERS</h1><p style="margin:0;">Komitmen Kepatuhan UU No. 40 Tahun 1999 tentang Pers</p></div>
<div class="desk-card" style="padding:20px;font-size:13.5px;line-height:1.7;color:#334155;">
  <p>Portal berita <strong>HAI Mr B.id</strong> beroperasi sepenuhnya berlandaskan Undang-Undang Nomor 40 Tahun 1999 tentang Pers. Segala bentuk keberatan atau sengketa pemberitaan diselesaikan melalui mekanisme Hak Jawab, Hak Koreksi, atau mediasi Dewan Pers.</p>
</div>"#.to_string()
}
