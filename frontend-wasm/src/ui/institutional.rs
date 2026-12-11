use crate::store::{app_url, esc, AppState};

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
    let mut channels = String::new();
    for (label, path) in [
        ("Beranda", "/"), ("Daerah", "/kategori/daerah"), ("Nasional", "/kategori/nasional"),
        ("Seni", "/kategori/seni"), ("Budaya", "/kategori/budaya"), ("Pariwisata", "/kategori/pariwisata"),
        ("Sejarah", "/kategori/sejarah"), ("Kuliner", "/kategori/kuliner"), ("Kerajinan", "/kategori/kerajinan"),
        ("Pendidikan", "/kategori/pendidikan"), ("Kesehatan", "/kategori/kesehatan"), ("Ekonomi", "/kategori/ekonomi"),
        ("Politik", "/kategori/politik"), ("Hukum", "/kategori/hukum"), ("Pemerintahan", "/kategori/pemerintahan"),
        ("Pertanian", "/kategori/pertanian"), ("Ling. Hidup", "/kategori/lingkungan-hidup"), ("Perempuan", "/kategori/perempuan"),
        ("Anak Muda", "/kategori/anak-muda"), ("Teknologi", "/kategori/teknologi"), ("Sosial", "/kategori/sosial"),
        ("Profil", "/profil"), ("Opini", "/kategori/opini"), ("Olahraga", "/kategori/olahraga"), ("Indeks Berita", "/indeks"),
        ("Breaking News", "/kategori/breaking-news"), ("Berita Baru", "/kategori/berita-baru"),
        ("Berita Populer", "/kategori/berita-populer"), ("Berita Foto", "/kategori/berita-foto"), ("Berita Video", "/kategori/berita-video"),
    ] {
        channels.push_str(&format!(r#"<a data-nav="{path}" href="{href}">{label} <span>→</span></a>"#, href = esc(&app_url(path))));
    }
    format!(r#"
<div class="page-banner"><div class="eyebrow">Profil Perusahaan Pers</div><h1>HAI Mr B.id</h1><p>Media Multiplatform HAI MR B News · {company}</p></div>
{video}
<section class="desk-card company-profile"><div class="section-head"><h2 class="section-title"><span class="bar"></span>Profil &amp; Legalitas</h2></div>
<div class="company-profile-grid"><div><p>Media Multiplatform <strong>HAI MR B News</strong> dikelola oleh <strong>{company}</strong>. Portal berita HAI Mr B.id menghadirkan informasi daerah dan nasional, seni, budaya, pariwisata, serta kehidupan masyarakat melalui jurnalisme yang berimbang dan bertanggung jawab.</p><dl class="company-summary"><div><dt>Pemimpin Perusahaan / Redaksi</dt><dd>{leader}</dd></div><div><dt>Jenis Website</dt><dd>Portal Berita</dd></div><div><dt>Nama Website / Domain</dt><dd>HAI Mr B.id / haimrb.id</dd></div></dl></div>
<dl class="company-legal"><div><dt>Nomor AHU</dt><dd>{ahu}</dd></div><div><dt>NPWP</dt><dd>{npwp}</dd></div><div><dt>NIB</dt><dd>{nib}</dd></div><div><dt>KBLI</dt><dd>{kbli}</dd></div></dl></div>
<div class="company-social"><h3>Media Sosial</h3><p>Jaringan media multiplatform HAI MR B News.</p>{socials}</div></section>
<section id="kontak" class="desk-card company-contacts"><div class="section-head"><h2 class="section-title"><span class="bar"></span>Alamat &amp; Kontak Redaksi</h2></div><div class="company-contact-grid"><div><h3>Alamat Redaksi</h3><p>{address}</p></div><div><h3>Hotline / WhatsApp</h3><div class="company-contact-links">{contacts}</div><a class="company-email" href="mailto:{email}">{email}</a></div><div><h3>Divisi Usaha</h3><dl><div><dt>Marketing</dt><dd>Sarnita</dd></div><div><dt>Sirkulasi</dt><dd>Pepen</dd></div><div><dt>Iklan</dt><dd>Tarsidi</dd></div></dl></div></div></section>
<section class="desk-card company-channels"><div class="section-head"><h2 class="section-title"><span class="bar"></span>30 Kanal &amp; Fitur Portal</h2></div><nav aria-label="Seluruh kanal berita">{channels}</nav></section>"#,
        company = esc(&s.company_name), leader = esc(&s.leader_name), ahu = esc(&s.company_ahu), npwp = esc(&s.company_npwp),
        nib = esc(&s.company_nib), kbli = esc(&s.company_kbli), address = esc(&s.office_address), email = esc(&s.redaksi_email),
        video = crate::ui::profile::render_profile_video(state), contacts = crate::ui::profile::contact_links(state), socials = crate::ui::profile::social_channels(state))
}

fn render_redaksi_tab(state: &AppState) -> String {
    let mut cards = String::new();
    for m in state.sorted_editorial() {
        cards.push_str(&format!(
            r#"
<div class="redaksi-card">
  <span style="font-size:10px;font-weight:900;text-transform:uppercase;color:#c8102e;">{div}</span>
  <h3 style="margin:3px 0;font-size:14.5px;color:#0f172a;">{name}</h3>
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
  <div style="font-size:11px;font-weight:900;color:#e2e8f0;text-transform:uppercase;">Dewan Redaksi &amp; Biro Daerah</div>
  <h1>SUSUNAN REDAKSI HAI MR B NEWS</h1>
  <p style="margin:0;font-size:13px;color:#dbeafe;">{company} &bull; {ahu} &bull; KBLI {kbli}</p>
</div>

<div class="desk-card" style="padding:20px;margin-bottom:20px;">
  <div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,300px),1fr));gap:16px;margin-bottom:20px;">
    <div style="background:#fff1f2;padding:16px;border-radius:6px;border-left:4px solid #c8102e;font-size:13px;line-height:1.7;">
      <div><strong style="color:#c8102e;">Pemimpin Perusahaan / Redaksi:</strong><br/><strong style="font-size:16px;color:#0f172a;">Moh Rifai</strong></div>
      <div style="margin-top:8px;"><strong style="color:#c8102e;">Penasehat Hukum:</strong><br/>Dr. H. Harmono, SH, MH</div>
      <div style="margin-top:8px;"><strong style="color:#c8102e;">Redaktur Pelaksana:</strong><br/>Mohammad Abdillah Farhan</div>
      <div style="margin-top:8px;"><strong style="color:#c8102e;">Redaktur:</strong><br/>Ana Sumianah, Naufal Rifan Analis, Mohammad Alfian Darmawan</div>
    </div>
    <div style="background:#fff1f2;padding:16px;border-radius:6px;border-left:4px solid #c8102e;font-size:12.5px;line-height:1.7;">
      <strong style="color:#c8102e;text-transform:uppercase;display:block;margin-bottom:6px;">Wartawan / Reporter Biro Daerah</strong>
      <div><strong>CIREBON:</strong> Mohammad Abdul Mukti, Maesaroh</div>
      <div><strong>JAKARTA:</strong> Sunariyadi</div>
      <div><strong>BEKASI:</strong> Mohammad Wahidin, Reza, Arya, Selva</div>
      <div><strong>SUBANG:</strong> Mohammad Jumadi, Faizal, Sammy</div>
      <div><strong>BANDUNG:</strong> Andriyani, Nining</div>
      <div><strong>CIAMIS:</strong> Nurmawan, Wina</div>
      <div style="margin-top:10px;padding-top:8px;border-top:1px solid #fecdd3;">
        <strong>MARKETING:</strong> Sarnita &bull; <strong>SIRKULASI:</strong> Pepen &bull; <strong>IKLAN:</strong> Tarsidi
      </div>
    </div>
  </div>
  <div class="redaksi-grid">{cards}</div>
</div>"#,
        company = esc(&state.db.settings.company_name),
        ahu = esc(&state.db.settings.company_ahu), kbli = esc(&state.db.settings.company_kbli),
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
            r#"<div style="padding:12px;border:1px solid #e2e8f0;border-left:4px solid #c8102e;border-radius:4px;margin-bottom:10px;background:#f8fafc;"><strong style="color:#0f172a;">{}</strong><p style="margin:4px 0 0;font-size:13px;color:#334155;">{}</p></div>"#,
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
            r#"<div style="padding:12px;border:1px solid #e2e8f0;border-left:4px solid #c8102e;border-radius:4px;margin-bottom:10px;background:#fff;"><strong style="color:#c8102e;">{}</strong><p style="margin:4px 0 0;font-size:13px;color:#334155;">{}</p></div>"#,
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
  <p><strong>3. Larangan Gratifikasi:</strong> Wartawan dilarang meminta atau menerima imbalan dalam bentuk apapun dari narasumber. Aduan dapat dilaporkan melalui Hotline 08138839049 / 08981256242 / 08891256242.</p>
</div>"#.to_string()
}

fn render_dewan_pers_tab() -> String {
    r#"
<div class="page-banner"><h1>DEWAN PERS &amp; HUKUM PERS</h1><p style="margin:0;">Komitmen Kepatuhan UU No. 40 Tahun 1999 tentang Pers</p></div>
<div class="desk-card" style="padding:20px;font-size:13.5px;line-height:1.7;color:#334155;">
  <p>Portal berita <strong>HAI Mr B.id</strong> beroperasi sepenuhnya berlandaskan Undang-Undang Nomor 40 Tahun 1999 tentang Pers. Segala bentuk keberatan atau sengketa pemberitaan diselesaikan melalui mekanisme Hak Jawab, Hak Koreksi, atau mediasi Dewan Pers.</p>
</div>"#.to_string()
}
