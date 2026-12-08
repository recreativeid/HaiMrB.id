<script setup>
import { ref, computed, onMounted, onUnmounted } from 'vue'
import { api, resolveImg, timeAgoID, formatNumber } from '../api/client'
import { portalState } from '../composables/usePortal'
import NewsCard from '../components/NewsCard.vue'
import AdBanner from '../components/AdBanner.vue'
import {
  Zap,
  Flame,
  ChevronLeft,
  ChevronRight,
  ArrowRight,
  Play,
  Camera,
  BookOpen,
  Eye,
  Clock,
  Sparkles,
  Users,
  Phone,
  Palette,
  Landmark,
  Sprout,
  Maximize2,
} from 'lucide-vue-next'

const loading = ref(true)
const latestArticles = ref([])
const popularArticles = ref([])
const breakingArticles = ref([])
const videos = ref([])
const ads = ref([])

const activeFilter = ref('all')
const heroIndex = ref(0)
let heroTimer = null
let touchStartX = 0

const heroSlides = computed(() => {
  const featured = latestArticles.value.filter((a) => a.is_featured || a.is_headline)
  const base = featured.length >= 3 ? featured : latestArticles.value
  return base.slice(0, 5)
})

const currentHero = computed(() => heroSlides.value[heroIndex.value] || latestArticles.value[0] || null)

const tickerArticles = computed(() => {
  if (breakingArticles.value.length) return breakingArticles.value
  const br = latestArticles.value.filter((a) => a.is_breaking)
  return br.length ? br : popularArticles.value
})

const filteredLatest = computed(() => {
  if (activeFilter.value === 'all') return latestArticles.value.slice(0, 10)
  return latestArticles.value
    .filter((a) => a.category_slug === activeFilter.value)
    .slice(0, 8)
})

const quickTabs = [
  { slug: 'all', label: 'Semua' },
  { slug: 'daerah', label: 'Daerah' },
  { slug: 'nasional', label: 'Nasional' },
  { slug: 'pemerintahan', label: 'Pemerintahan' },
  { slug: 'seni', label: 'Seni' },
  { slug: 'budaya', label: 'Budaya' },
  { slug: 'pariwisata', label: 'Pariwisata' },
  { slug: 'kuliner', label: 'Kuliner' },
  { slug: 'ekonomi', label: 'Ekonomi' },
  { slug: 'politik', label: 'Politik' },
  { slug: 'hukum', label: 'Hukum' },
  { slug: 'pertanian', label: 'Pertanian' },
  { slug: 'teknologi', label: 'Teknologi' },
  { slug: 'olahraga', label: 'Olahraga' },
]

// Thematic Multi-Rubric Showcases
const cultureBlock = computed(() => {
  const slugs = ['seni', 'budaya', 'sejarah', 'pariwisata', 'kuliner', 'kerajinan']
  return latestArticles.value.filter((a) => slugs.includes(a.category_slug)).slice(0, 4)
})

const governanceBlock = computed(() => {
  const slugs = ['daerah', 'nasional', 'pemerintahan', 'politik', 'hukum', 'ekonomi']
  return latestArticles.value.filter((a) => slugs.includes(a.category_slug)).slice(0, 4)
})

const societyBlock = computed(() => {
  const slugs = ['pendidikan', 'kesehatan', 'pertanian', 'lingkungan-hidup', 'perempuan', 'anak-muda', 'teknologi', 'sosial', 'olahraga']
  return latestArticles.value.filter((a) => slugs.includes(a.category_slug)).slice(0, 4)
})

const opinionAndProfile = computed(() => {
  const list = latestArticles.value.filter((a) => a.category_slug === 'opini' || a.category_slug === 'profil')
  return list.length ? list.slice(0, 3) : latestArticles.value.slice(0, 3)
})

const photoArticles = computed(() => {
  const list = latestArticles.value.filter((a) => a.category_slug === 'berita-foto' || a.category_slug === 'foto')
  return list.length ? list.slice(0, 3) : latestArticles.value.slice(4, 7)
})

const bumperVideo = computed(() =>
  videos.value.find((v) => v.is_official_bumper || v.video_url) || {
    id: 1,
    title: 'Video Bumper Official — Media Multiplatform HAI MR B News (HAI Mr B.id)',
    video_url: portalState.settings.bumper_video_url || '/videos/bumper-official.mp4',
    thumbnail: '/images/logo-haimrb.jpg',
    caption: 'Identitas resmi Media Multiplatform HAI MR B News — PT. Haji Abdullah Iman Cirebon.',
    is_official_bumper: true,
  }
)

const youtubeVideos = computed(() => videos.value.filter((v) => v.youtube_id))

function openVideo(vid) {
  portalState.videoModal = vid
}

function nextSlide() {
  if (!heroSlides.value.length) return
  heroIndex.value = (heroIndex.value + 1) % heroSlides.value.length
}

function prevSlide() {
  if (!heroSlides.value.length) return
  heroIndex.value = (heroIndex.value - 1 + heroSlides.value.length) % heroSlides.value.length
}

function onTouchStart(e) {
  touchStartX = e.changedTouches[0].clientX
}
function onTouchEnd(e) {
  const delta = e.changedTouches[0].clientX - touchStartX
  if (Math.abs(delta) > 40) {
    if (delta < 0) nextSlide()
    else prevSlide()
  }
}

async function loadHome() {
  loading.value = true
  try {
    const [latestRes, popRes, brRes, vidRes, adRes] = await Promise.all([
      api.get('/articles?limit=40'),
      api.get('/articles?sort=popular&limit=6'),
      api.get('/articles?breaking=true&limit=8'),
      api.get('/videos'),
      api.get('/ads'),
    ])
    latestArticles.value = latestRes.data || []
    popularArticles.value = popRes.data || []
    breakingArticles.value = brRes.data || []
    videos.value = vidRes.data || []
    ads.value = adRes.data || []
  } catch (e) {
    console.error('Home load error:', e)
  } finally {
    loading.value = false
  }
}

onMounted(() => {
  loadHome()
  heroTimer = setInterval(nextSlide, 5500)
})

onUnmounted(() => {
  if (heroTimer) clearInterval(heroTimer)
})
</script>

<template>
  <div class="max-w-7xl mx-auto px-3 sm:px-6 lg:px-8 py-4 sm:py-6 space-y-6 sm:space-y-8">
    <!-- ==================== 1. BREAKING NEWS TICKER (9.26) ==================== -->
    <div class="bg-white border border-slate-200 rounded-2xl p-1.5 sm:p-2 flex items-center gap-2.5 shadow-2xs overflow-hidden">
      <router-link
        to="/kategori/breaking-news"
        class="flex items-center gap-1.5 bg-[#D91E28] hover:bg-[#0A2463] text-white text-[10px] sm:text-[11px] font-black uppercase px-2.5 sm:px-3.5 py-1.5 rounded-xl shrink-0 transition-colors"
      >
        <span class="relative flex h-2 w-2">
          <span class="animate-ping absolute inline-flex h-full w-full rounded-full bg-[#F5B700] opacity-75"></span>
          <span class="relative inline-flex rounded-full h-2 w-2 bg-[#F5B700]"></span>
        </span>
        <Zap class="w-3.5 h-3.5 fill-current hidden sm:inline" />
        <span>BREAKING NEWS</span>
      </router-link>

      <div class="flex-1 overflow-hidden relative">
        <div v-if="tickerArticles.length" class="animate-marquee items-center gap-8 text-xs sm:text-[13px] font-semibold text-slate-800">
          <template v-for="copy in 2" :key="copy">
            <router-link
              v-for="art in tickerArticles"
              :key="`${copy}-${art.id}`"
              :to="`/berita/${art.slug}`"
              class="inline-flex items-center gap-2 hover:text-[#D91E28] transition-colors whitespace-nowrap"
            >
              <span class="px-1.5 py-0.5 rounded bg-blue-50 text-[#0A2463] text-[10px] font-extrabold uppercase">{{ art.category_name }}</span>
              <span>{{ art.title }}</span>
            </router-link>
          </template>
        </div>
        <div v-else class="text-xs text-slate-600 py-1 font-semibold flex items-center gap-2">
          <span class="w-2 h-2 rounded-full bg-[#D91E28] animate-pulse"></span>
          <span>HAI Mr B.id — Media Multiplatform HAI MR B News • PT. Haji Abdullah Iman Cirebon.</span>
        </div>
      </div>

      <router-link
        to="/kategori/breaking-news"
        class="hidden md:inline-flex items-center gap-1 text-[11px] font-extrabold text-[#0A2463] hover:text-[#D91E28] pr-2 shrink-0"
      >
        <span>Semua</span>
        <ArrowRight class="w-3 h-3" />
      </router-link>
    </div>

    <!-- LOADING SKELETON -->
    <div v-if="loading" class="grid grid-cols-1 lg:grid-cols-12 gap-5">
      <div class="lg:col-span-8 h-80 sm:h-[420px] rounded-2xl bg-slate-200 animate-pulse"></div>
      <div class="lg:col-span-4 h-80 sm:h-[420px] rounded-2xl bg-slate-200 animate-pulse"></div>
    </div>

    <template v-else>
      <!-- ==================== EMPTY STATE KONTEN BERITA ==================== -->
      <section v-if="!latestArticles.length" class="bg-white rounded-3xl border border-slate-200 p-8 sm:p-12 text-center shadow-xs">
        <div class="max-w-xl mx-auto space-y-4">
          <img :src="resolveImg('/images/logo-haimrb.jpg')" alt="HAI Mr B.id" class="h-20 w-auto mx-auto object-contain" />
          <h2 class="text-xl sm:text-2xl font-black text-[#0A2463]">
            Selamat Datang di Portal Berita HAI Mr B.id
          </h2>
          <p class="text-sm text-slate-600 leading-relaxed">
            Portal berita Media Multiplatform HAI MR B News (PT. Haji Abdullah Iman Cirebon) siap digunakan. Redaksi dapat mulai menulis berita melalui Panel Admin.
          </p>
          <div class="pt-2 flex flex-wrap items-center justify-center gap-3">
            <router-link
              to="/admin/berita"
              class="inline-flex items-center gap-2 px-6 py-3 rounded-xl bg-[#0A2463] hover:bg-[#D91E28] text-white text-xs font-extrabold transition-all shadow-md"
            >
              <span>+ Mulai Tulis Berita</span>
            </router-link>
            <router-link
              to="/profil"
              class="inline-flex items-center gap-2 px-6 py-3 rounded-xl bg-slate-100 hover:bg-slate-200 text-slate-700 text-xs font-bold transition-all"
            >
              <span>Profil PT HAI Cirebon</span>
            </router-link>
          </div>
        </div>
      </section>

      <!-- ==================== 2. DETIK-STYLE HEADLINE CLUSTER + BUMPER & POPULER ==================== -->
      <section class="grid grid-cols-1 lg:grid-cols-12 gap-5 items-start">
        <!-- LEFT 8 COLS: MAIN HEADLINE + 4-CARD SUB-HEADLINE STRIP -->
        <div v-if="heroSlides.length" class="lg:col-span-8 space-y-4">
          <!-- Mobile Swipeable Hero -->
          <div v-if="currentHero" class="lg:hidden" @touchstart="onTouchStart" @touchend="onTouchEnd">
            <div class="relative rounded-2xl overflow-hidden bg-slate-950 h-[290px] sm:h-[360px] shadow-md">
              <router-link :to="`/berita/${currentHero.slug}`" class="block w-full h-full">
                <img
                  :src="resolveImg(currentHero.thumbnail)"
                  :alt="currentHero.title"
                  class="w-full h-full object-cover transition-all duration-500"
                />
              </router-link>
              <div class="absolute inset-0 bg-gradient-to-t from-[#071946] via-[#071946]/45 to-transparent pointer-events-none"></div>

              <div class="absolute top-3 inset-x-3 flex items-center justify-between z-10">
                <span class="bg-[#D91E28] text-white text-[10px] font-black uppercase tracking-wider px-2.5 py-1 rounded-lg shadow-xs">
                  HEADLINE &bull; {{ currentHero.category_name }}
                </span>
                <span class="bg-black/55 backdrop-blur-xs text-white text-[10px] font-bold px-2.5 py-1 rounded-full">
                  {{ heroIndex + 1 }} / {{ heroSlides.length }}
                </span>
              </div>

              <button
                type="button"
                @click="prevSlide"
                aria-label="Berita Sebelumnya"
                class="absolute left-2.5 top-1/2 -translate-y-1/2 w-8 h-8 rounded-full bg-black/45 hover:bg-[#D91E28] text-white flex items-center justify-center backdrop-blur-xs z-20"
              >
                <ChevronLeft class="w-4 h-4" />
              </button>
              <button
                type="button"
                @click="nextSlide"
                aria-label="Berita Selanjutnya"
                class="absolute right-2.5 top-1/2 -translate-y-1/2 w-8 h-8 rounded-full bg-black/45 hover:bg-[#D91E28] text-white flex items-center justify-center backdrop-blur-xs z-20"
              >
                <ChevronRight class="w-4 h-4" />
              </button>

              <div class="absolute bottom-0 inset-x-0 p-4 z-10">
                <router-link :to="`/berita/${currentHero.slug}`">
                  <h1 class="font-editorial text-lg sm:text-2xl font-bold text-white leading-snug line-clamp-2 drop-shadow">
                    {{ currentHero.title }}
                  </h1>
                </router-link>
                <div class="flex items-center justify-between mt-2.5">
                  <div class="flex items-center gap-2 text-[11px] text-blue-100/90">
                    <Clock class="w-3 h-3 text-[#F5B700]" />
                    <span>{{ timeAgoID(currentHero.published_at) }}</span>
                    <span>&bull;</span>
                    <span>{{ currentHero.read_time }}</span>
                  </div>
                  <div class="flex items-center gap-1.5">
                    <button
                      v-for="(s, idx) in heroSlides"
                      :key="s.id"
                      type="button"
                      @click="heroIndex = idx"
                      :aria-label="`Slide ${idx + 1}`"
                      class="h-1.5 rounded-full transition-all"
                      :class="idx === heroIndex ? 'w-5 bg-[#F5B700]' : 'w-1.5 bg-white/40'"
                    ></button>
                  </div>
                </div>
              </div>
            </div>
          </div>

          <!-- Desktop Main Headline Box -->
          <article
            v-if="heroSlides[0]"
            class="hidden lg:block relative rounded-2xl overflow-hidden bg-slate-950 h-[390px] group shadow-md border border-slate-200/80"
          >
            <router-link :to="`/berita/${heroSlides[0].slug}`" class="block w-full h-full">
              <img
                :src="resolveImg(heroSlides[0].thumbnail)"
                :alt="heroSlides[0].title"
                class="w-full h-full object-cover group-hover:scale-105 transition-transform duration-700"
              />
            </router-link>
            <div class="absolute inset-0 bg-gradient-to-t from-[#071946] via-[#071946]/50 to-transparent pointer-events-none"></div>
            <div class="absolute top-4 left-4 flex items-center gap-2">
              <span class="inline-flex items-center gap-1.5 bg-[#D91E28] text-white text-[11px] font-black uppercase tracking-wider px-3 py-1 rounded-lg shadow">
                HEADLINE UTAMA &bull; {{ heroSlides[0].category_name }}
              </span>
            </div>
            <div class="absolute bottom-0 inset-x-0 p-6">
              <router-link :to="`/berita/${heroSlides[0].slug}`">
                <h1 class="font-editorial text-2xl xl:text-[30px] font-bold text-white leading-tight group-hover:text-[#F5B700] transition-colors line-clamp-3">
                  {{ heroSlides[0].title }}
                </h1>
              </router-link>
              <p class="text-xs xl:text-sm text-blue-100/90 line-clamp-2 mt-2 leading-relaxed">
                {{ heroSlides[0].excerpt }}
              </p>
              <div class="flex items-center gap-3 text-xs text-blue-200 mt-3">
                <span class="font-bold text-[#F5B700]">{{ heroSlides[0].author_name }}</span>
                <span>&bull;</span>
                <span>{{ timeAgoID(heroSlides[0].published_at) }}</span>
                <span>&bull;</span>
                <span class="inline-flex items-center gap-1"><Eye class="w-3.5 h-3.5" /> {{ formatNumber(heroSlides[0].views) }}</span>
              </div>
            </div>
          </article>

          <!-- Detik-Style 4-Card Sub-Headline Strip -->
          <div class="grid grid-cols-2 sm:grid-cols-4 gap-3">
            <article
              v-for="sub in heroSlides.slice(1, 5)"
              :key="sub.id"
              class="bg-white rounded-xl border border-slate-200/90 overflow-hidden shadow-2xs hover:shadow-md hover:border-[#0A2463]/40 transition-all group flex flex-col"
            >
              <router-link :to="`/berita/${sub.slug}`" class="relative aspect-[16/10] bg-slate-100 overflow-hidden block">
                <img
                  :src="resolveImg(sub.thumbnail)"
                  :alt="sub.title"
                  class="w-full h-full object-cover group-hover:scale-105 transition-transform duration-500"
                />
                <span class="absolute bottom-1.5 left-1.5 bg-[#0A2463]/90 text-[#F5B700] text-[9px] font-black uppercase px-1.5 py-0.5 rounded">
                  {{ sub.category_name }}
                </span>
              </router-link>
              <div class="p-2.5 flex-1 flex flex-col justify-between">
                <router-link :to="`/berita/${sub.slug}`">
                  <h2 class="text-xs font-extrabold text-slate-900 group-hover:text-[#D91E28] leading-snug line-clamp-3 transition-colors">
                    {{ sub.title }}
                  </h2>
                </router-link>
                <div class="text-[10px] text-slate-400 mt-1.5">{{ timeAgoID(sub.published_at) }}</div>
              </div>
            </article>
          </div>
        </div>

        <!-- RIGHT 4 COLS: OFFICIAL VIDEO BUMPER + BERITA POPULER (9.28) -->
        <aside class="lg:col-span-4 space-y-5">
          <!-- Official Video Bumper Card -->
          <div class="bg-white rounded-2xl border-2 border-[#0A2463] overflow-hidden shadow-sm">
            <div class="bg-gradient-to-r from-[#D91E28] to-[#0A2463] px-3.5 py-2 flex items-center justify-between text-white">
              <div class="flex items-center gap-1.5 text-[11px] font-black uppercase tracking-wider">
                <Sparkles class="w-3.5 h-3.5 text-[#F5B700]" />
                <span>Video Bumper Official</span>
              </div>
              <button
                type="button"
                @click="openVideo(bumperVideo)"
                class="inline-flex items-center gap-1 text-[10px] font-bold bg-white/15 hover:bg-white/25 px-2 py-0.5 rounded-md cursor-pointer"
              >
                <Maximize2 class="w-3 h-3" />
                <span>Layar Penuh</span>
              </button>
            </div>
            <div class="relative bg-black aspect-video">
              <video
                :src="resolveImg(bumperVideo.video_url || '/videos/bumper-official.mp4')"
                :poster="resolveImg('/images/logo-haimrb.jpg')"
                autoplay
                muted
                loop
                playsinline
                controls
                class="w-full h-full object-cover"
              ></video>
            </div>
            <div class="px-3.5 py-2.5 bg-slate-50 border-t border-slate-100 flex items-center justify-between gap-2">
              <div class="min-w-0">
                <div class="text-xs font-extrabold text-[#0A2463] truncate">HAI MR B News Multiplatform</div>
                <div class="text-[10px] text-slate-500 truncate">PT. Haji Abdullah Iman Cirebon</div>
              </div>
              <button
                type="button"
                @click="openVideo(bumperVideo)"
                class="shrink-0 inline-flex items-center gap-1 px-2.5 py-1 rounded-lg bg-[#D91E28] hover:bg-[#0A2463] text-white text-[10px] font-extrabold transition-colors cursor-pointer"
              >
                <Play class="w-3 h-3 fill-current" /> Putar
              </button>
            </div>
          </div>

          <!-- Berita Populer Box (9.28) -->
          <div v-if="popularArticles.length" class="bg-white rounded-2xl border border-slate-200/90 p-4 shadow-xs">
            <div class="flex items-center justify-between pb-3 mb-3 border-b-2 border-[#D91E28]">
              <div class="flex items-center gap-2">
                <span class="w-7 h-7 rounded-lg bg-[#D91E28] text-white flex items-center justify-center">
                  <Flame class="w-4 h-4" />
                </span>
                <h2 class="text-sm font-black uppercase tracking-tight text-[#0A2463]">Berita Populer</h2>
              </div>
              <router-link to="/kategori/berita-populer" class="text-[11px] font-bold text-[#D91E28] hover:underline">
                Semua &rarr;
              </router-link>
            </div>
            <div>
              <NewsCard
                v-for="(art, idx) in popularArticles.slice(0, 5)"
                :key="art.id"
                :article="art"
                variant="compact"
                :rank="idx + 1"
              />
            </div>
          </div>
        </aside>
      </section>

      <!-- ==================== 3. BERITA BARU (9.27) + SIDEBAR PROFIL & OPINI ==================== -->
      <section v-if="latestArticles.length" class="grid grid-cols-1 lg:grid-cols-12 gap-6 items-start">
        <!-- Main Feed (8 Cols) -->
        <div class="lg:col-span-8 space-y-4">
          <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3 pb-2 border-b border-slate-200">
            <div class="flex items-center gap-2.5">
              <span class="w-1.5 h-6 rounded-full detik-accent-bar"></span>
              <h2 class="text-base sm:text-lg font-black uppercase tracking-tight text-[#0A2463]">
                Berita Baru
              </h2>
            </div>

            <div class="flex items-center gap-2 text-xs">
              <router-link to="/indeks" class="font-bold text-[#0A2463] hover:text-[#D91E28] transition-colors">
                Indeks Berita &rarr;
              </router-link>
            </div>
          </div>

          <!-- Swipeable Rubric Filter Chips -->
          <div class="flex items-center gap-1.5 overflow-x-auto no-scrollbar pb-1">
            <button
              v-for="tab in quickTabs"
              :key="tab.slug"
              type="button"
              @click="activeFilter = tab.slug"
              class="px-3 py-1.5 rounded-full text-xs font-bold whitespace-nowrap transition-all shrink-0 border cursor-pointer"
              :class="activeFilter === tab.slug
                ? 'bg-[#D91E28] text-white border-[#D91E28] shadow-xs'
                : 'bg-white text-slate-600 border-slate-200 hover:border-[#0A2463] hover:text-[#0A2463]'"
            >
              {{ tab.label }}
            </button>
          </div>

          <div v-if="filteredLatest.length" class="grid grid-cols-1 gap-3.5">
            <NewsCard
              v-for="art in filteredLatest"
              :key="art.id"
              :article="art"
              variant="horizontal"
            />
          </div>
          <div v-else class="bg-white rounded-2xl p-8 text-center text-sm text-slate-500 border border-slate-200">
            Belum ada berita pada kategori ini.
          </div>

          <div class="flex flex-wrap items-center justify-center gap-3 pt-2">
            <router-link
              :to="activeFilter === 'all' ? '/kategori/berita-baru' : `/kategori/${activeFilter}`"
              class="inline-flex items-center gap-2 px-6 py-2.5 rounded-full bg-[#0A2463] hover:bg-[#D91E28] text-white text-xs font-extrabold transition-all shadow-xs"
            >
              <span>Lihat Semua {{ activeFilter === 'all' ? 'Berita Baru' : activeFilter.toUpperCase() }}</span>
              <ArrowRight class="w-3.5 h-3.5" />
            </router-link>
            <router-link
              to="/indeks"
              class="inline-flex items-center gap-2 px-5 py-2.5 rounded-full bg-white hover:bg-slate-100 text-[#0A2463] border border-slate-300 text-xs font-extrabold transition-all"
            >
              <span>Buka Indeks Berita</span>
            </router-link>
          </div>
        </div>

        <!-- Sidebar Right (4 Cols): Opini & Profil + Boks Redaksi PT HAI Cirebon + Ad -->
        <aside class="lg:col-span-4 space-y-5">
          <!-- Opini & Profil Box (9.22 & 9.23) -->
          <div class="bg-white rounded-2xl border border-slate-200/90 p-4 shadow-xs space-y-3">
            <div class="flex items-center justify-between pb-2.5 border-b-2 border-[#0A2463]">
              <div class="flex items-center gap-2">
                <BookOpen class="w-4 h-4 text-[#D91E28]" />
                <h3 class="text-sm font-black uppercase tracking-tight text-[#0A2463]">Profil &amp; Opini</h3>
              </div>
              <router-link to="/kategori/opini" class="text-[11px] font-bold text-[#D91E28] hover:underline">
                Indeks Opini &rarr;
              </router-link>
            </div>
            <div class="space-y-3">
              <router-link
                v-for="item in opinionAndProfile"
                :key="item.id"
                :to="`/berita/${item.slug}`"
                class="block p-3 rounded-xl bg-slate-50 hover:bg-blue-50/70 border border-slate-100 hover:border-[#0A2463]/30 transition-all group"
              >
                <span class="text-[10px] font-black uppercase tracking-wider text-[#D91E28]">{{ item.category_name }}</span>
                <h4 class="text-xs font-extrabold text-slate-900 group-hover:text-[#0A2463] leading-snug line-clamp-2 mt-0.5">
                  {{ item.title }}
                </h4>
                <div class="text-[10px] text-slate-500 mt-1">{{ item.author_name }} &bull; {{ timeAgoID(item.published_at) }}</div>
              </router-link>
            </div>
          </div>

          <!-- Boks Redaksi & Kontak Cepat PT HAI Cirebon -->
          <div class="rounded-2xl bg-gradient-to-br from-[#0A2463] to-[#1446A0] text-white p-5 shadow-sm space-y-3 border-b-4 border-[#D91E28]">
            <div class="flex items-center gap-3">
              <div class="bg-white rounded-xl p-1.5 shrink-0">
                <img :src="resolveImg('/images/logo-haimrb.jpg')" alt="HAI Mr B.id" class="h-10 w-auto object-contain mix-blend-multiply" />
              </div>
              <div>
                <div class="text-[10px] font-black uppercase tracking-widest text-[#F5B700]">Penerbit Resmi</div>
                <div class="text-xs font-extrabold text-white">PT. Haji Abdullah Iman Cirebon</div>
              </div>
            </div>
            <div class="text-[11px] text-blue-100 space-y-1 pt-1 border-t border-white/15">
              <div>Pemimpin Redaksi: <strong class="text-white">MOH RIFAI</strong></div>
              <div>Redaktur Pelaksana: <strong class="text-white">Mohammad Abdillah Farhan</strong></div>
              <div>Hotline WA: <strong class="text-[#F5B700]">0813-8839-049 / 0898-1256-242</strong></div>
            </div>
            <div class="grid grid-cols-2 gap-2 pt-1">
              <router-link
                to="/redaksi"
                class="py-2 px-3 rounded-xl bg-white/15 hover:bg-white/25 text-white text-[11px] font-extrabold text-center inline-flex items-center justify-center gap-1 transition-colors"
              >
                <Users class="w-3.5 h-3.5 text-[#F5B700]" /> Redaksi
              </router-link>
              <a
                href="https://wa.me/628138839049"
                target="_blank"
                rel="noopener noreferrer"
                class="py-2 px-3 rounded-xl bg-[#D91E28] hover:bg-red-700 text-white text-[11px] font-extrabold text-center inline-flex items-center justify-center gap-1 transition-colors"
              >
                <Phone class="w-3.5 h-3.5" /> Hubungi WA
              </a>
            </div>
          </div>

          <AdBanner :ads="ads" position="sidebar" />
        </aside>
      </section>

      <!-- ==================== 4. AD SLOT: HOME MIDDLE ==================== -->
      <AdBanner :ads="ads" position="home_middle" />

      <!-- ==================== 5. MULTIMEDIA HUB: BERITA VIDEO (9.30) & BERITA FOTO (9.29) ==================== -->
      <section class="rounded-3xl bg-gradient-to-br from-[#071946] via-[#0A2463] to-[#1446A0] text-white p-5 sm:p-7 shadow-lg border-t-4 border-[#D91E28]">
        <div class="flex items-center justify-between mb-5">
          <div>
            <span class="text-[10px] font-black uppercase tracking-widest text-[#F5B700]">
              Multiplatform Studio &bull; HAI MR B News
            </span>
            <h2 class="text-lg sm:text-xl font-black tracking-tight text-white">
              Berita Video &amp; Berita Foto Pilihan
            </h2>
          </div>
          <div class="flex items-center gap-3">
            <router-link to="/kategori/berita-foto" class="hidden sm:inline-flex items-center gap-1 text-xs font-bold text-blue-100 hover:text-[#F5B700]">
              Berita Foto <ArrowRight class="w-3.5 h-3.5" />
            </router-link>
            <router-link to="/kategori/berita-video" class="hidden sm:inline-flex items-center gap-1 text-xs font-bold text-[#F5B700] hover:underline">
              Berita Video <ArrowRight class="w-3.5 h-3.5" />
            </router-link>
          </div>
        </div>

        <div class="grid grid-cols-1 lg:grid-cols-12 gap-5">
          <!-- BERITA VIDEO SHOWCASE (7 Cols) -->
          <div class="lg:col-span-7 space-y-3">
            <div class="flex items-center justify-between">
              <div class="flex items-center gap-2 text-xs font-extrabold uppercase tracking-wider text-[#F5B700]">
                <Play class="w-4 h-4 fill-current text-[#D91E28]" />
                <span>Berita Video</span>
              </div>
              <router-link to="/kategori/berita-video" class="text-[11px] font-bold text-blue-200 hover:text-white">
                Semua Video &rarr;
              </router-link>
            </div>

            <div class="grid grid-cols-1 sm:grid-cols-2 gap-3.5">
              <!-- Official Bumper Card -->
              <div
                @click="openVideo(bumperVideo)"
                class="group cursor-pointer rounded-2xl overflow-hidden bg-slate-950 border border-white/15 flex flex-col"
              >
                <div class="relative aspect-video bg-white flex items-center justify-center overflow-hidden">
                  <img
                    :src="resolveImg(bumperVideo.thumbnail || '/images/logo-haimrb.jpg')"
                    :alt="bumperVideo.title"
                    class="w-full h-full object-contain p-2 group-hover:scale-105 transition-transform duration-500"
                  />
                  <div class="absolute inset-0 bg-black/25 flex items-center justify-center">
                    <div class="w-12 h-12 rounded-full bg-[#D91E28] group-hover:scale-110 text-white flex items-center justify-center shadow-xl transition-transform">
                      <Play class="w-5 h-5 fill-current ml-0.5" />
                    </div>
                  </div>
                  <span class="absolute top-2 left-2 px-2 py-0.5 rounded bg-[#0A2463] text-[#F5B700] text-[9.5px] font-black uppercase">
                    Official Bumper
                  </span>
                </div>
                <div class="p-3.5 flex-1">
                  <h3 class="text-xs sm:text-sm font-bold text-white leading-snug line-clamp-2 group-hover:text-[#F5B700]">
                    {{ bumperVideo.title }}
                  </h3>
                  <p class="text-[11px] text-blue-200/80 line-clamp-2 mt-1">{{ bumperVideo.caption }}</p>
                </div>
              </div>

              <!-- Sub Videos Grid -->
              <div class="grid grid-cols-1 gap-2.5">
                <button
                  v-for="vid in youtubeVideos.slice(0, 3)"
                  :key="vid.id"
                  type="button"
                  @click="openVideo(vid)"
                  class="group text-left bg-white/10 hover:bg-white/15 border border-white/10 rounded-xl p-2.5 flex items-center gap-3 transition-colors cursor-pointer"
                >
                  <div class="relative w-24 aspect-video rounded-lg overflow-hidden bg-black shrink-0">
                    <img
                      :src="`https://img.youtube.com/vi/${vid.youtube_id}/mqdefault.jpg`"
                      :alt="vid.title"
                      class="w-full h-full object-cover opacity-90 group-hover:scale-105 transition-transform"
                    />
                    <div class="absolute inset-0 flex items-center justify-center">
                      <span class="w-7 h-7 rounded-full bg-[#D91E28]/90 text-white flex items-center justify-center">
                        <Play class="w-3.5 h-3.5 fill-current ml-0.5" />
                      </span>
                    </div>
                  </div>
                  <div class="min-w-0">
                    <span class="text-[9.5px] font-extrabold uppercase text-[#F5B700]">{{ vid.category_name }}</span>
                    <p class="text-xs font-bold text-white line-clamp-2 leading-snug">{{ vid.title }}</p>
                  </div>
                </button>
              </div>
            </div>
          </div>

          <!-- BERITA FOTO SHOWCASE (5 Cols) -->
          <div class="lg:col-span-5 space-y-3">
            <div class="flex items-center justify-between">
              <div class="flex items-center gap-2 text-xs font-extrabold uppercase tracking-wider text-[#F5B700]">
                <Camera class="w-4 h-4" />
                <span>Berita Foto</span>
              </div>
              <router-link to="/kategori/berita-foto" class="text-[11px] font-bold text-blue-200 hover:text-white">
                Semua Foto &rarr;
              </router-link>
            </div>
            <div class="grid grid-cols-1 sm:grid-cols-3 lg:grid-cols-2 gap-3">
              <button
                v-for="(ph, idx) in photoArticles"
                :key="ph.id"
                type="button"
                @click="portalState.photoModal = ph"
                class="group relative rounded-2xl overflow-hidden aspect-[16/11] bg-slate-900 border border-white/15 text-left cursor-pointer"
                :class="idx === 0 ? 'lg:col-span-2 lg:aspect-[16/8]' : ''"
              >
                <img
                  :src="resolveImg(ph.thumbnail)"
                  :alt="ph.title"
                  class="w-full h-full object-cover group-hover:scale-105 transition-transform duration-500"
                />
                <div class="absolute inset-0 bg-gradient-to-t from-black/90 via-black/30 to-transparent"></div>
                <div class="absolute top-2 right-2 w-7 h-7 rounded-lg bg-black/50 text-[#F5B700] flex items-center justify-center backdrop-blur-xs">
                  <Camera class="w-3.5 h-3.5" />
                </div>
                <div class="absolute bottom-0 inset-x-0 p-3">
                  <span class="text-[9.5px] font-black uppercase text-[#F5B700]">{{ ph.category_name }}</span>
                  <p class="text-xs font-bold text-white line-clamp-2 leading-snug">{{ ph.title }}</p>
                </div>
              </button>
            </div>
          </div>
        </div>
      </section>

      <!-- ==================== 6. SOROTAN RUBRIK KHAS NUSANTARA (ALL CATEGORIES) ==================== -->
      <!-- Block A: Daerah, Nasional, Pemerintahan, Politik, Hukum & Ekonomi -->
      <section v-if="governanceBlock.length" class="space-y-4">
        <div class="flex items-center justify-between border-b border-slate-200 pb-2">
          <div class="flex items-center gap-2.5">
            <span class="w-1.5 h-6 rounded-full detik-accent-bar"></span>
            <Landmark class="w-4 h-4 text-[#0A2463]" />
            <h2 class="text-base sm:text-lg font-black uppercase tracking-tight text-[#0A2463]">
              Daerah, Nasional, Hukum &amp; Ekonomi
            </h2>
          </div>
          <router-link to="/kategori/daerah" class="text-xs font-bold text-[#D91E28] hover:underline">
            Kanal Daerah &rarr;
          </router-link>
        </div>
        <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
          <NewsCard v-for="art in governanceBlock" :key="art.id" :article="art" variant="grid" />
        </div>
      </section>

      <!-- Block B: Seni, Budaya, Pariwisata, Sejarah, Kuliner & Kerajinan -->
      <section v-if="cultureBlock.length" class="space-y-4">
        <div class="flex items-center justify-between border-b border-slate-200 pb-2">
          <div class="flex items-center gap-2.5">
            <span class="w-1.5 h-6 rounded-full detik-accent-bar"></span>
            <Palette class="w-4 h-4 text-[#D91E28]" />
            <h2 class="text-base sm:text-lg font-black uppercase tracking-tight text-[#0A2463]">
              Seni, Budaya, Pariwisata, Sejarah, Kuliner &amp; Kerajinan
            </h2>
          </div>
          <router-link to="/kategori/budaya" class="text-xs font-bold text-[#D91E28] hover:underline">
            Kanal Budaya &rarr;
          </router-link>
        </div>
        <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
          <NewsCard v-for="art in cultureBlock" :key="art.id" :article="art" variant="grid" />
        </div>
      </section>

      <!-- Block C: Pendidikan, Kesehatan, Pertanian, Ling. Hidup, Perempuan, Anak Muda, Teknologi, Sosial & Olahraga -->
      <section v-if="societyBlock.length" class="space-y-4">
        <div class="flex items-center justify-between border-b border-slate-200 pb-2">
          <div class="flex items-center gap-2.5">
            <span class="w-1.5 h-6 rounded-full detik-accent-bar"></span>
            <Sprout class="w-4 h-4 text-emerald-600" />
            <h2 class="text-base sm:text-lg font-black uppercase tracking-tight text-[#0A2463]">
              Pendidikan, Pertanian, Teknologi, Sosial &amp; Olahraga
            </h2>
          </div>
          <router-link to="/indeks" class="text-xs font-bold text-[#D91E28] hover:underline">
            Indeks Lengkap &rarr;
          </router-link>
        </div>
        <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
          <NewsCard v-for="art in societyBlock" :key="art.id" :article="art" variant="grid" />
        </div>
      </section>

      <!-- ==================== 7. AD SLOT: HOME BOTTOM ==================== -->
      <AdBanner :ads="ads" position="home_bottom" class="mt-4" />
    </template>
  </div>
</template>
