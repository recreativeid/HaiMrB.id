package db

import (
	"encoding/json"
	"fmt"
	"log"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"sync"
	"time"

	"golang.org/x/crypto/bcrypt"

	"mediafourtribuannews/backend/internal/models"
)

// PersistedUser wraps models.User and persists the bcrypt password hash safely on disk.
type PersistedUser struct {
	models.User
	PasswordHash string `json:"password_hash"`
}

type DatabaseData struct {
	NextIDs       map[string]int64         `json:"next_ids"`
	Users         []PersistedUser          `json:"users"`
	Categories    []models.Category        `json:"categories"`
	Articles      []models.Article         `json:"articles"`
	Videos        []models.Video           `json:"videos"`
	Comments      []models.Comment         `json:"comments"`
	EditorialTeam []models.EditorialMember `json:"editorial_team"`
	Ads           []models.Ad              `json:"ads"`
	Settings      map[string]string        `json:"settings"`
}

type Store struct {
	Mu       sync.RWMutex
	Driver   string
	FilePath string
	Data     DatabaseData
}

func Connect() (*Store, error) {
	filePath := os.Getenv("DB_FILE")
	if filePath == "" {
		filePath = "./data/mftn-db.json"
	}
	if err := os.MkdirAll(filepath.Dir(filePath), 0o755); err != nil {
		return nil, fmt.Errorf("mkdir data dir: %w", err)
	}

	s := &Store{
		Driver:   "embedded-json",
		FilePath: filePath,
		Data: DatabaseData{
			NextIDs:  map[string]int64{},
			Settings: map[string]string{},
		},
	}

	if raw, err := os.ReadFile(filePath); err == nil && len(raw) > 0 {
		if err := json.Unmarshal(raw, &s.Data); err != nil {
			return nil, fmt.Errorf("parse db file: %w", err)
		}
		if s.Data.NextIDs == nil {
			s.Data.NextIDs = map[string]int64{}
		}
		if s.Data.Settings == nil {
			s.Data.Settings = map[string]string{}
		}
	}

	if err := s.seedIfEmpty(); err != nil {
		return nil, err
	}
	return s, nil
}

func (s *Store) Close() error {
	return nil
}

// NextID returns a monotonically increasing ID for a collection (caller must hold write lock).
func (s *Store) NextID(table string) int64 {
	s.Data.NextIDs[table]++
	return s.Data.NextIDs[table]
}

// SaveLocked writes the current database state atomically (caller must hold write lock).
func (s *Store) SaveLocked() error {
	raw, err := json.MarshalIndent(s.Data, "", "  ")
	if err != nil {
		return err
	}
	tmp := s.FilePath + ".tmp"
	if err := os.WriteFile(tmp, raw, 0o644); err != nil {
		return err
	}
	return os.Rename(tmp, s.FilePath)
}

type seedArticle struct {
	Title        string   `json:"title"`
	Slug         string   `json:"slug"`
	Excerpt      string   `json:"excerpt"`
	Content      string   `json:"content"`
	Image        string   `json:"image"`
	Caption      string   `json:"caption"`
	Category     string   `json:"category"`
	CategorySlug string   `json:"categorySlug"`
	Author       string   `json:"author"`
	Views        string   `json:"views"`
	ReadTime     string   `json:"readTime"`
	IsHero       bool     `json:"isHero"`
	Tags         []string `json:"tags"`
}

func parseViews(v string) int64 {
	clean := strings.ReplaceAll(strings.TrimSpace(v), ".", "")
	clean = strings.ReplaceAll(clean, ",", "")
	n, _ := strconv.ParseInt(clean, 10, 64)
	if n == 0 {
		return 150
	}
	return n
}

func (s *Store) seedIfEmpty() error {
	s.Mu.Lock()
	defer s.Mu.Unlock()

	dirty := false
	now := time.Now()

	if len(s.Data.Users) == 0 {
		adminPass, _ := bcrypt.GenerateFromPassword([]byte("admin123"), bcrypt.DefaultCost)
		editorPass, _ := bcrypt.GenerateFromPassword([]byte("editor123"), bcrypt.DefaultCost)
		s.Data.Users = []PersistedUser{
			{
				User: models.User{
					ID: 1, Name: "MOH RIFAI", Email: "haimrbid@gmail.com",
					Role: "Administrator", Status: "active", Avatar: "/images/logo-haimrb.jpg",
					Bio: "Pemimpin Perusahaan / Pemimpin Redaksi HAI Mr B.id (PT. Haji Abdullah Iman Cirebon).",
					CreatedAt: now, UpdatedAt: now,
				},
				PasswordHash: string(adminPass),
			},
			{
				User: models.User{
					ID: 2, Name: "Mohammad Abdillah Farhan", Email: "redaksi@haimrb.id",
					Role: "Editor", Status: "active", Avatar: "/images/logo-haimrb.jpg",
					Bio: "Redaktur Pelaksana Media Multiplatform HAI MR B News.",
					CreatedAt: now, UpdatedAt: now,
				},
				PasswordHash: string(editorPass),
			},
			{
				User: models.User{
					ID: 3, Name: "Mohammad Abdul Mukti", Email: "reporter@haimrb.id",
					Role: "Reporter", Status: "active", Avatar: "/images/logo-haimrb.jpg",
					Bio: "Wartawan / Reporter Biro Cirebon HAI MR B News.",
					CreatedAt: now, UpdatedAt: now,
				},
				PasswordHash: string(editorPass),
			},
		}
		s.Data.NextIDs["users"] = 3
		dirty = true
		log.Println("Seeded default users (haimrbid@gmail.com / admin123)")
	}

	if len(s.Data.Categories) == 0 {
		cats := [][3]string{
			{"Daerah", "daerah", "Kabar peristiwa Cirebon Raya, Jawa Barat, dan daerah se-Nusantara"},
			{"Nasional", "nasional", "Berita peristiwa nasional, kenegaraan, dan isu strategis tanah air"},
			{"Seni", "seni", "Liputan seni tradisional, seni rupa, musik, tari, dan panggung kreatif"},
			{"Budaya", "budaya", "Pelestarian adat istiadat, tradisi keraton, dan kearifan lokal Nusantara"},
			{"Pariwisata", "pariwisata", "Destinasi wisata unggulan, desa wisata, dan pesona Nusantara"},
			{"Sejarah", "sejarah", "Jejak sejarah bangsa, cagar budaya, dan literasi peradaban"},
			{"Kuliner", "kuliner", "Ragam kuliner khas Cirebon, jajanan tradisional, dan gastronomis Nusantara"},
			{"Kerajinan", "kerajinan", "Karya kriya, batik, rotan, ukir, dan industri kreatif lokal"},
			{"Pendidikan", "pendidikan", "Dunia sekolah, pesantren, kampus, beasiswa, dan literasi pendidikan"},
			{"Kesehatan", "kesehatan", "Informasi layanan kesehatan, gizi masyarakat, dan gaya hidup sehat"},
			{"Ekonomi", "ekonomi", "Ekonomi daerah & nasional, UMKM, perdagangan, investasi, dan pasar"},
			{"Politik", "politik", "Dinamika politik lokal dan nasional, parlemen, demokrasi, dan kebijakan"},
			{"Hukum", "hukum", "Penegakan hukum, peradilan, regulasi, dan advokasi keadilan masyarakat"},
			{"Pemerintahan", "pemerintahan", "Kebijakan pemerintah pusat, pemprov, pemkab/pemkot, dan pelayanan publik"},
			{"Pertanian", "pertanian", "Ketahanan pangan, lumbung padi, agribisnis, serta kesejahteraan petani & nelayan"},
			{"Ling. Hidup", "lingkungan-hidup", "Kelestarian lingkungan hidup, ekologi, penghijauan, dan mitigasi iklim"},
			{"Perempuan", "perempuan", "Inspirasi perempuan berdaya, keluarga, kesetaraan, dan pemberdayaan ibu"},
			{"Anak Muda", "anak-muda", "Kreativitas generasi muda, komunitas, startup, dan prestasi milenial/Gen-Z"},
			{"Teknologi", "teknologi", "Inovasi digital, kecerdasan buatan, sains terapan, dan transformasi siber"},
			{"Sosial", "sosial", "Kemanusiaan, gotong royong, kemasyarakatan, dan kesejahteraan sosial"},
			{"Profil", "profil", "Profil tokoh inspiratif, pimpinan publik, lembaga, dan figur daerah"},
			{"Opini", "opini", "Gagasan, kolom analisis, tajuk redaksi, dan suara pakar"},
			{"Olahraga", "olahraga", "Kompetisi olahraga daerah, nasional, sepak bola, dan prestasi atlet"},
			{"Berita Foto", "berita-foto", "Galeri jurnalisme foto dan potret visual peristiwa terkini"},
			{"Berita Video", "berita-video", "Liputan audio-visual dan tayangan multiplatform HAI MR B News"},
		}
		for i, c := range cats {
			s.Data.Categories = append(s.Data.Categories, models.Category{
				ID: int64(i + 1), Name: c[0], Slug: c[1], Description: c[2], CreatedAt: now,
			})
		}
		s.Data.NextIDs["categories"] = int64(len(cats))
		dirty = true
	}

	if len(s.Data.Articles) == 0 {
		catBySlug := map[string]models.Category{}
		for _, c := range s.Data.Categories {
			catBySlug[c.Slug] = c
		}
		defCat := s.Data.Categories[0]

		if seedBytes, err := os.ReadFile("./seed/articles.json"); err == nil {
			var items []seedArticle
			if err := json.Unmarshal(seedBytes, &items); err == nil {
				seenSlugs := map[string]bool{}
				for idx, item := range items {
					if seenSlugs[item.Slug] {
						continue
					}
					seenSlugs[item.Slug] = true
					c, ok := catBySlug[strings.ToLower(item.CategorySlug)]
					if !ok {
						c = defCat
					}
					pubAt := now.Add(-time.Duration(idx*3) * time.Hour)
					author := s.Data.Users[idx%len(s.Data.Users)]
					editorID := int64(1)
					rt := item.ReadTime
					if rt == "" {
						rt = "3 menit baca"
					}
					id := s.NextID("articles")
					s.Data.Articles = append(s.Data.Articles, models.Article{
						ID:           id,
						CategoryID:   c.ID,
						CategoryName: c.Name,
						CategorySlug: c.Slug,
						AuthorID:     author.ID,
						AuthorName:   author.Name,
						AuthorAvatar: author.Avatar,
						EditorID:     &editorID,
						EditorName:   "Admin Redaksi",
						Title:        item.Title,
						Slug:         item.Slug,
						Excerpt:      item.Excerpt,
						Content:      item.Content,
						Thumbnail:    item.Image,
						Caption:      item.Caption,
						Tags:         strings.Join(item.Tags, ", "),
						Status:       "published",
						Views:        parseViews(item.Views),
						IsFeatured:   item.IsHero || idx < 5,
						ReadTime:     rt,
						PublishedAt:  pubAt,
						UpdatedAt:    pubAt,
					})
				}
				dirty = true
				log.Printf("Seeded %d articles", len(s.Data.Articles))
			}
		}
	}

	if len(s.Data.Videos) == 0 {
		s.Data.Videos = []models.Video{
			{ID: 1, Title: "Liputan Khusus Daerah: Pesona Seni Budaya Gegesik & Kreativitas Cirebon", YoutubeURL: "https://www.youtube.com/watch?v=ScMzIvxBSi4", YoutubeID: "ScMzIvxBSi4", Caption: "Laporan tim liputan multimedia HAI MR B News mengenai geliat seni tradisi dan ekonomi kreatif di Kabupaten Cirebon.", IsActive: true, CreatedAt: now},
			{ID: 2, Title: "Jejak Budaya & Pelestarian Kearifan Lokal Jawa Barat", YoutubeURL: "https://www.youtube.com/watch?v=kXYiU_JCYtU", YoutubeID: "kXYiU_JCYtU", Caption: "Dokumentasi wawancara bersama pelaku seni dan tokoh masyarakat tentang pentingnya regenerasi budaya lokal.", IsActive: true, CreatedAt: now},
			{ID: 3, Title: "Potret Ekonomi Kreatif & Kebangkitan UMKM Digital Pantura", YoutubeURL: "https://www.youtube.com/watch?v=aqz-KE-bpKQ", YoutubeID: "aqz-KE-bpKQ", Caption: "Kisah pelaku usaha kecil dan menengah di Cirebon, Bekasi, dan Subang yang sukses menembus pasar digital.", IsActive: true, CreatedAt: now},
		}
		s.Data.NextIDs["videos"] = 3
		dirty = true
	}

	if len(s.Data.Comments) == 0 && len(s.Data.Articles) > 0 {
		first := s.Data.Articles[0]
		s.Data.Comments = []models.Comment{
			{ID: 1, ArticleID: first.ID, Name: "Budi Santoso", Email: "budi@example.com", Comment: "Liputan yang sangat informatif. Semoga HAI Mr B.id terus konsisten menyajikan berita aktual dan berbudaya.", Status: "approved", CreatedAt: now.Add(-2 * time.Hour)},
		}
		s.Data.NextIDs["comments"] = 1
		dirty = true
	}

	if len(s.Data.EditorialTeam) == 0 {
		s.Data.EditorialTeam = []models.EditorialMember{
			{ID: 1, Name: "MOH RIFAI", Position: "Pemimpin Perusahaan / Pemimpin Redaksi", Division: "Pimpinan Perusahaan & Redaksi", Description: "PT. Haji Abdullah Iman Cirebon (PT HAI Cirebon)", Email: "haimrbid@gmail.com", Phone: "08138839049", SortOrder: 1, Status: "active", CreatedAt: now},
			{ID: 2, Name: "Dr. H. Harmono, SH, MH", Position: "Penasehat Hukum", Division: "Penasehat Hukum", Description: "Konsultan Hukum Pers & Advokasi Redaksi HAI MR B News", Email: "haimrbid@gmail.com", SortOrder: 2, Status: "active", CreatedAt: now},
			{ID: 3, Name: "Mohammad Abdillah Farhan", Position: "Redaktur Pelaksana", Division: "Redaktur Pelaksana", Description: "Koordinator Meja Redaksi Multiplatform HAI Mr B.id", Email: "haimrbid@gmail.com", SortOrder: 3, Status: "active", CreatedAt: now},
			{ID: 4, Name: "Ana Sumianah", Position: "Redaktur", Division: "Dewan Redaktur", Description: "Penyunting Naskah & Rubrikasi Berita", SortOrder: 4, Status: "active", CreatedAt: now},
			{ID: 5, Name: "Naufal Rifan Analisa", Position: "Redaktur", Division: "Dewan Redaktur", Description: "Penyunting Berita Nasional, Politik & Daerah", SortOrder: 5, Status: "active", CreatedAt: now},
			{ID: 6, Name: "Mohammad Alfian Darmawan", Position: "Redaktur", Division: "Dewan Redaktur", Description: "Penyunting Berita Ekonomi, Multimedia & Sosial", SortOrder: 6, Status: "active", CreatedAt: now},
		}
		s.Data.NextIDs["editorial_team"] = 6
		dirty = true
	}

	if len(s.Data.Ads) == 0 {
		s.Data.Ads = []models.Ad{
			{ID: 1, Title: "Ruang Iklan & Advertorial Resmi HAI Mr B.id — PT HAI Cirebon", Type: "banner", Position: "home_middle", TargetDevice: "all", TargetPage: "home", Image: "/uploads/berita/ekonomi/pertumbuhan-umkm-digital.jpg", TargetURL: "/profil#kontak", Description: "Pasang iklan & advertorial melalui Tim Marketing (Sanita/Endel) & Iklan (Tarsidi).", IsActive: true, SortOrder: 1, CreatedAt: now},
			{ID: 2, Title: "Layanan Liputan & Publikasi Instansi — HAI Mr B.id", Type: "banner", Position: "sidebar", TargetDevice: "all", TargetPage: "article", Image: "/uploads/berita/nasional/kantor-pusat-bsi-landmark-aceh.jpg", TargetURL: "/profil#kontak", Description: "Hubungi tim iklan & kerja sama redaksi PT. Haji Abdullah Iman Cirebon.", IsActive: true, SortOrder: 2, CreatedAt: now},
		}
		s.Data.NextIDs["ads"] = 2
		dirty = true
	}

	if len(s.Data.Settings) == 0 {
		s.Data.Settings = map[string]string{
			"site_title":       "HAI Mr B.id",
			"site_subtitle":    "MEDIA MULTIPLATFORM",
			"site_tagline":     "Aktual • Terpercaya • Berbudaya • Multiplatform",
			"site_description": "HAI Mr B.id (Media Multiplatform HAI MR B News) dikelola oleh PT. Haji Abdullah Iman Cirebon (PT HAI Cirebon).",
			"company_name":     "PT. Haji Abdullah Iman Cirebon (PT HAI Cirebon)",
			"hotline_phone":    "0813-8839-049 / 0898-1256-242",
			"whatsapp_number":  "628138839049",
			"redaksi_email":    "haimrbid@gmail.com",
			"office_address":   "Jl. Blok V RT.003 RW.012 Desa Gegesik Kidul, Kecamatan Gegesik, Kabupaten Cirebon 45164",
			"facebook_url":     "https://www.facebook.com/haimrbid",
			"instagram_url":    "https://www.instagram.com/haimrbid",
			"twitter_url":      "https://x.com/haimrbid",
			"youtube_url":      "https://www.youtube.com/@haimrbid",
			"tiktok_url":       "https://www.tiktok.com/@haimrbid",
		}
		dirty = true
	}

	if dirty {
		return s.SaveLocked()
	}
	return nil
}
