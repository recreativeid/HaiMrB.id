<script setup>
import { ref, computed } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import {
  portalState,
  clearBookmarks,
  toggleBookmark,
} from '../composables/usePortal'
import { resolveImg, timeAgoID } from '../api/client'
import AdBanner from '../components/AdBanner.vue'
import {
  Search,
  Menu,
  X,
  Bookmark,
  Home,
  LayoutGrid,
  Info,
  Phone,
  Mail,
  MapPin,
  ChevronRight,
  ChevronDown,
  Trash2,
  Play,
  Flame,
  Calendar,
  Zap,
  Camera,
  Video,
  ListTree,
  Newspaper,
  Sparkles,
  ExternalLink,
} from 'lucide-vue-next'

const route = useRoute()
const router = useRouter()
const searchInput = ref('')

function scrollToTop() {
  window.scrollTo({ top: 0, behavior: 'smooth' })
}

const todayID = computed(() =>
  new Intl.DateTimeFormat('id-ID', {
    weekday: 'long',
    day: 'numeric',
    month: 'long',
    year: 'numeric',
  }).format(new Date())
)

// Tier 1 Primary Navigation (Detik-style Royal Blue bar)
const tier1Categories = [
  { slug: 'daerah', name: 'Daerah' },
  { slug: 'nasional', name: 'Nasional' },
  { slug: 'pemerintahan', name: 'Pemerintahan' },
  { slug: 'politik', name: 'Politik' },
  { slug: 'hukum', name: 'Hukum' },
  { slug: 'ekonomi', name: 'Ekonomi' },
  { slug: 'pendidikan', name: 'Pendidikan' },
  { slug: 'kesehatan', name: 'Kesehatan' },
  { slug: 'teknologi', name: 'Teknologi' },
  { slug: 'olahraga', name: 'Olahraga' },
  { slug: 'opini', name: 'Opini' },
]

// Tier 2 Special Features + Thematic Rubrics (Red-bordered sub-rail)
const tier2SpecialFeatures = [
  { to: '/kategori/breaking-news', slug: 'breaking-news', name: 'Breaking News', hot: true },
  { to: '/kategori/berita-baru', slug: 'berita-baru', name: 'Berita Baru' },
  { to: '/kategori/berita-populer', slug: 'berita-populer', name: 'Berita Populer', gold: true },
  { to: '/kategori/berita-foto', slug: 'berita-foto', name: 'Berita Foto' },
  { to: '/kategori/berita-video', slug: 'berita-video', name: 'Berita Video' },
  { to: '/indeks', slug: 'indeks', name: 'Indeks Berita', isIndex: true },
]

const tier2Rubrics = [
  { slug: 'seni', name: 'Seni' },
  { slug: 'budaya', name: 'Budaya' },
  { slug: 'pariwisata', name: 'Pariwisata' },
  { slug: 'sejarah', name: 'Sejarah' },
  { slug: 'kuliner', name: 'Kuliner' },
  { slug: 'kerajinan', name: 'Kerajinan' },
  { slug: 'pertanian', name: 'Pertanian' },
  { slug: 'lingkungan-hidup', name: 'Ling. Hidup' },
  { slug: 'perempuan', name: 'Perempuan' },
  { slug: 'anak-muda', name: 'Anak Muda' },
  { slug: 'sosial', name: 'Sosial' },
]

// Complete 30-feature grouped directory for Mega Menu & Mobile Drawer
const megaGroups = [
  {
    title: 'Kanal Utama & Kebangsaan',
    color: 'text-[#0A2463]',
    items: [
      { label: 'Beranda', to: '/' },
      { label: 'Daerah', to: '/kategori/daerah' },
      { label: 'Nasional', to: '/kategori/nasional' },
      { label: 'Pemerintahan', to: '/kategori/pemerintahan' },
      { label: 'Politik', to: '/kategori/politik' },
      { label: 'Hukum', to: '/kategori/hukum' },
      { label: 'Ekonomi', to: '/kategori/ekonomi' },
      { label: 'Profil', to: '/profil' },
      { label: 'Opini', to: '/kategori/opini' },
    ],
  },
  {
    title: 'Seni, Budaya & Kearifan Lokal',
    color: 'text-[#D91E28]',
    items: [
      { label: 'Seni', to: '/kategori/seni' },
      { label: 'Budaya', to: '/kategori/budaya' },
      { label: 'Pariwisata', to: '/kategori/pariwisata' },
      { label: 'Sejarah', to: '/kategori/sejarah' },
      { label: 'Kuliner', to: '/kategori/kuliner' },
      { label: 'Kerajinan', to: '/kategori/kerajinan' },
      { label: 'Pertanian', to: '/kategori/pertanian' },
      { label: 'Ling. Hidup', to: '/kategori/lingkungan-hidup' },
    ],
  },
  {
    title: 'Masyarakat, Inovasi & Olahraga',
    color: 'text-[#1446A0]',
    items: [
      { label: 'Pendidikan', to: '/kategori/pendidikan' },
      { label: 'Kesehatan', to: '/kategori/kesehatan' },
      { label: 'Perempuan', to: '/kategori/perempuan' },
      { label: 'Anak Muda', to: '/kategori/anak-muda' },
      { label: 'Teknologi', to: '/kategori/teknologi' },
      { label: 'Sosial', to: '/kategori/sosial' },
      { label: 'Olahraga', to: '/kategori/olahraga' },
      { label: 'Profil Tokoh', to: '/kategori/profil' },
    ],
  },
  {
    title: 'Fitur Khusus & Multimedia',
    color: 'text-[#B0121B]',
    items: [
      { label: 'Indeks Berita', to: '/indeks' },
      { label: 'Breaking News', to: '/kategori/breaking-news' },
      { label: 'Berita Baru', to: '/kategori/berita-baru' },
      { label: 'Berita Populer', to: '/kategori/berita-populer' },
      { label: 'Berita Foto', to: '/kategori/berita-foto' },
      { label: 'Berita Video', to: '/kategori/berita-video' },
      { label: 'Susunan Redaksi', to: '/redaksi' },
    ],
  },
]

const socialLinks = computed(() => [
  { name: 'YouTube', short: 'YT', url: portalState.settings.youtube_url || 'https://www.youtube.com/@haimrbid', bg: 'bg-[#D91E28] hover:bg-red-700' },
  { name: 'Instagram', short: 'IG', url: portalState.settings.instagram_url || 'https://www.instagram.com/haimrbid', bg: 'bg-pink-600 hover:bg-pink-700' },
  { name: 'Facebook', short: 'FB', url: portalState.settings.facebook_url || 'https://www.facebook.com/haimrbid', bg: 'bg-[#1446A0] hover:bg-blue-800' },
  { name: 'TikTok', short: 'TT', url: portalState.settings.tiktok_url || 'https://www.tiktok.com/@haimrbid', bg: 'bg-slate-800 hover:bg-slate-900' },
  { name: 'X', short: 'X', url: portalState.settings.twitter_url || 'https://x.com/haimrbid', bg: 'bg-slate-900 hover:bg-black' },
])

function openOfficialBumper() {
  portalState.drawerOpen = false
  portalState.megaMenuOpen = false
  portalState.videoModal = {
    id: 0,
    title: 'Video Bumper Logo Official — Media Multiplatform HAI MR B News (HAI Mr B.id)',
    video_url: portalState.settings.bumper_video_url || '/videos/bumper-official.mp4',
    thumbnail: '/images/logo-haimrb.jpg',
    caption: 'Bumper Resmi Media Multiplatform HAI MR B News — Dikelola oleh PT. Haji Abdullah Iman Cirebon (PT HAI Cirebon).',
    is_official_bumper: true,
  }
}

function submitSearch() {
  const q = searchInput.value.trim()
  portalState.searchOpen = false
  if (q) {
    router.push({ name: 'search', query: { q } })
  } else {
    router.push({ name: 'search' })
  }
}

function navigateTo(to) {
  portalState.drawerOpen = false
  portalState.megaMenuOpen = false
  router.push(to)
}

function openQuickTag(tag) {
  portalState.searchOpen = false
  searchInput.value = tag
  router.push({ name: 'search', query: { q: tag } })
}

const defaultFooterButtons = [
  { label: 'Beranda', url: '/' },
  { label: 'Profil', url: '/profil' },
  { label: 'Redaksi', url: '/redaksi' },
  { label: 'Indeks Berita', url: '/indeks' },
  { label: 'Pedoman Media Siber', url: '/pedoman-media-siber' },
  { label: 'Kode Etik', url: '/kode-etik' },
  { label: 'Kebijakan Privasi', url: '/privacy-policy' },
  { label: 'Disclaimer', url: '/disclaimer' },
  { label: 'Kontak & Iklan', url: '/profil#kontak' },
]

const footerNavItems = computed(() => {
  const raw = portalState.settings.footer_nav_links
  if (!raw) return defaultFooterButtons
  if (Array.isArray(raw)) return raw
  try {
    const parsed = JSON.parse(raw)
    if (Array.isArray(parsed) && parsed.length) return parsed
  } catch (e) {
    if (typeof raw === 'string' && raw.includes('|')) {
      return raw.split(',').map((item) => {
        const parts = item.split('|').map((s) => s.trim())
        return { label: parts[0] || 'Menu', url: parts[1] || '/' }
      }).filter((x) => x.label)
    }
  }
  return defaultFooterButtons
})
</script>

<template>
  <div class="min-h-screen flex flex-col bg-[#F4F6FA] pb-16 lg:pb-0">
    <!-- ==================== DETIK-STYLE MERAH + BIRU HEADER ==================== -->
    <header class="sticky top-0 z-40 shadow-md">
      <!-- 1. Top Navy Blue Utility Strip -->
      <div class="bg-[#071946] text-white/90 text-[11px] border-b border-blue-900/70">
        <div class="max-w-7xl mx-auto px-3 sm:px-6 lg:px-8 h-8 flex items-center justify-between gap-3">
          <div class="flex items-center gap-2 min-w-0">
            <Calendar class="w-3.5 h-3.5 text-[#F5B700] shrink-0" />
            <span class="truncate font-medium">{{ todayID }}</span>
            <span class="hidden sm:inline text-white/25">|</span>
            <span class="hidden sm:inline px-1.5 py-0.5 rounded bg-[#D91E28] text-white text-[9.5px] font-black tracking-wider">
              CIREBON &bull; NASIONAL
            </span>
            <span class="hidden lg:inline text-[#F5B700] font-semibold truncate">
              {{ portalState.settings.site_tagline }}
            </span>
          </div>

          <div class="flex items-center gap-2 sm:gap-3 shrink-0 text-[11px]">
            <router-link to="/profil" class="hover:text-[#F5B700] transition-colors font-semibold">
              Profil
            </router-link>
            <span class="text-white/25">|</span>
            <router-link to="/redaksi" class="hover:text-[#F5B700] transition-colors font-semibold">
              Redaksi
            </router-link>
            <span class="text-white/25 hidden sm:inline">|</span>
            <router-link to="/indeks" class="hidden sm:inline hover:text-[#F5B700] transition-colors font-semibold">
              Indeks
            </router-link>
            <span class="text-white/25 hidden md:inline">|</span>
            <router-link to="/profil#kontak" class="hidden md:inline hover:text-[#F5B700] transition-colors font-semibold">
              Kontak
            </router-link>

            <!-- Social Pills (YouTube, IG, FB, TikTok, X) -->
            <div class="hidden lg:flex items-center gap-1 pl-2 border-l border-white/15">
              <a
                v-for="soc in socialLinks"
                :key="soc.name"
                :href="soc.url"
                target="_blank"
                rel="noopener noreferrer"
                :title="soc.name"
                class="w-5 h-5 rounded-md text-[9px] font-black text-white flex items-center justify-center transition-transform hover:scale-110"
                :class="soc.bg"
              >
                {{ soc.short }}
              </a>
            </div>
          </div>
        </div>
      </div>

      <!-- 2. Detik-Style White Masthead (Logo + Search + Bumper + Menu) -->
      <div class="bg-white border-b border-slate-200">
        <div class="max-w-7xl mx-auto px-3 sm:px-6 lg:px-8 h-16 sm:h-[74px] flex items-center justify-between gap-3">
          <!-- Brand Logo + HAI Mr B.id Wordmark -->
          <router-link to="/" class="flex items-center gap-2.5 shrink-0 group" aria-label="HAI Mr B.id Beranda">
            <img
              :src="resolveImg('/images/logo-haimrb.jpg')"
              alt="Logo Resmi HAI MR B News"
              class="h-12 sm:h-14 w-auto object-contain mix-blend-multiply group-hover:scale-[1.03] transition-transform"
            />
            <div class="leading-none">
              <div class="flex items-center gap-1.5">
                <span class="text-lg sm:text-2xl font-black tracking-tight text-[#0A2463]">HAI Mr B</span><span class="text-lg sm:text-2xl font-black tracking-tight text-[#D91E28]">.id</span>
                <span class="hidden sm:inline-block px-1.5 py-0.5 rounded bg-[#D91E28] text-white text-[9px] font-black uppercase tracking-wider">
                  NEWS
                </span>
              </div>
              <div class="text-[9px] sm:text-[10px] font-extrabold uppercase tracking-widest text-slate-500 mt-0.5">
                Media Multiplatform &bull; PT HAI Cirebon
              </div>
            </div>
          </router-link>

          <!-- Desktop Detik-Style Search Pill -->
          <form
            @submit.prevent="submitSearch"
            class="hidden lg:flex items-center flex-1 max-w-md mx-4 relative"
          >
            <input
              v-model="searchInput"
              type="text"
              placeholder="Cari berita daerah, nasional, seni, budaya, ekonomi..."
              class="w-full pl-4 pr-11 py-2.5 text-xs bg-slate-100 hover:bg-slate-50 focus:bg-white rounded-full border border-slate-200 focus:border-[#0A2463] focus:outline-none transition-all"
            />
            <button
              type="submit"
              class="absolute right-1.5 w-8 h-8 rounded-full bg-[#D91E28] hover:bg-[#0A2463] text-white flex items-center justify-center transition-colors cursor-pointer"
              aria-label="Cari berita"
            >
              <Search class="w-4 h-4" />
            </button>
          </form>

          <!-- Right Action Controls -->
          <div class="flex items-center gap-1.5 sm:gap-2">
            <!-- Video Bumper Official Button -->
            <button
              type="button"
              @click="openOfficialBumper"
              class="hidden sm:inline-flex items-center gap-1.5 px-3 py-2 rounded-xl bg-gradient-to-r from-[#D91E28] to-[#B0121B] hover:from-[#0A2463] hover:to-[#1446A0] text-white text-[11px] font-extrabold shadow-xs transition-all cursor-pointer"
              title="Putar Video Bumper Logo Official HAI MR B News"
            >
              <Play class="w-3.5 h-3.5 fill-current text-[#F5B700]" />
              <span>Bumper Official</span>
            </button>

            <!-- Mobile Search Trigger -->
            <button
              type="button"
              @click="portalState.searchOpen = true"
              class="lg:hidden w-9 h-9 rounded-xl bg-slate-100 hover:bg-slate-200 text-slate-700 flex items-center justify-center transition-colors"
              aria-label="Cari Berita"
            >
              <Search class="w-4 h-4" />
            </button>

            <!-- Bookmarks Button -->
            <button
              type="button"
              @click="portalState.bookmarksOpen = true"
              class="relative w-9 h-9 sm:w-10 sm:h-10 rounded-xl bg-slate-100 hover:bg-blue-50 text-slate-700 hover:text-[#0A2463] flex items-center justify-center transition-colors cursor-pointer"
              aria-label="Berita Tersimpan"
              title="Berita Tersimpan"
            >
              <Bookmark class="w-4 h-4 sm:w-5 sm:h-5" />
              <span
                v-if="portalState.bookmarks.length"
                class="absolute -top-1 -right-1 min-w-[18px] h-[18px] px-1 rounded-full bg-[#D91E28] text-white text-[10px] font-black flex items-center justify-center shadow-xs"
              >
                {{ portalState.bookmarks.length }}
              </span>
            </button>

            <!-- Desktop Mega Menu Toggle -->
            <button
              type="button"
              @click="portalState.megaMenuOpen = !portalState.megaMenuOpen"
              class="hidden lg:inline-flex items-center gap-1.5 px-3.5 h-10 rounded-xl bg-[#0A2463] hover:bg-[#D91E28] text-white text-xs font-extrabold transition-colors shadow-xs cursor-pointer"
            >
              <LayoutGrid class="w-4 h-4 text-[#F5B700]" />
              <span>Semua Kanal</span>
              <ChevronDown class="w-3.5 h-3.5 transition-transform" :class="{ 'rotate-180': portalState.megaMenuOpen }" />
            </button>

            <!-- Mobile Drawer Toggle -->
            <button
              type="button"
              @click="portalState.drawerOpen = true"
              class="lg:hidden w-9 h-9 rounded-xl bg-[#0A2463] hover:bg-[#D91E28] text-white flex items-center justify-center transition-colors shadow-xs"
              aria-label="Buka Menu Rubrik"
            >
              <Menu class="w-5 h-5" />
            </button>
          </div>
        </div>
      </div>

      <!-- 3. TIER 1: Detik-Style Royal Blue Primary Navbar -->
      <div class="bg-gradient-to-r from-[#0A2463] via-[#1446A0] to-[#0A2463] text-white">
        <div class="max-w-7xl mx-auto px-3 sm:px-6 lg:px-8">
          <nav class="flex items-center gap-1 overflow-x-auto no-scrollbar py-2 text-[11.5px] font-extrabold uppercase tracking-wide">
            <router-link
              to="/"
              class="px-3 py-1.5 rounded-lg whitespace-nowrap transition-all shrink-0"
              :class="route.name === 'home' ? 'bg-[#D91E28] text-white shadow-xs' : 'text-blue-100 hover:bg-white/15 hover:text-white'"
            >
              Beranda
            </router-link>
            <router-link
              v-for="cat in tier1Categories"
              :key="cat.slug"
              :to="`/kategori/${cat.slug}`"
              class="px-2.5 py-1.5 rounded-lg whitespace-nowrap transition-all shrink-0"
              :class="route.params.slug === cat.slug ? 'bg-[#D91E28] text-white shadow-xs' : 'text-blue-100 hover:bg-white/15 hover:text-white'"
            >
              {{ cat.name }}
            </router-link>
            <router-link
              to="/profil"
              class="px-2.5 py-1.5 rounded-lg whitespace-nowrap transition-all shrink-0"
              :class="route.path === '/profil' || route.path === '/tentang' ? 'bg-[#D91E28] text-white shadow-xs' : 'text-[#F5B700] hover:bg-white/15'"
            >
              Profil
            </router-link>
          </nav>
        </div>
      </div>

      <!-- 4. TIER 2: Red-Bordered Sub-Channel & Special Feature Strip (Breaking, Baru, Populer, Foto, Video, Indeks, Seni-Sosial) -->
      <div class="bg-white border-b-2 border-[#D91E28]">
        <div class="max-w-7xl mx-auto px-3 sm:px-6 lg:px-8">
          <nav class="flex items-center gap-1.5 overflow-x-auto no-scrollbar py-1.5 text-[11px] font-bold">
            <!-- Special Detik Features -->
            <router-link
              v-for="feat in tier2SpecialFeatures"
              :key="feat.slug"
              :to="feat.to"
              class="inline-flex items-center gap-1 px-2.5 py-1 rounded-md whitespace-nowrap transition-all shrink-0"
              :class="[
                (route.params.slug === feat.slug || (feat.isIndex && route.path === '/indeks'))
                  ? 'bg-[#D91E28] text-white shadow-2xs'
                  : feat.hot
                  ? 'bg-red-50 text-[#D91E28] hover:bg-[#D91E28] hover:text-white border border-red-200'
                  : feat.gold
                  ? 'bg-amber-50 text-amber-800 hover:bg-[#F5B700] hover:text-slate-950 border border-amber-200'
                  : 'bg-blue-50 text-[#0A2463] hover:bg-[#0A2463] hover:text-white border border-blue-200/80'
              ]"
            >
              <span v-if="feat.hot" class="w-1.5 h-1.5 rounded-full bg-current animate-ping"></span>
              <Flame v-else-if="feat.gold" class="w-3 h-3" />
              <Camera v-else-if="feat.slug === 'berita-foto'" class="w-3 h-3" />
              <Video v-else-if="feat.slug === 'berita-video'" class="w-3 h-3" />
              <ListTree v-else-if="feat.isIndex" class="w-3 h-3" />
              <Zap v-else class="w-3 h-3" />
              <span>{{ feat.name }}</span>
            </router-link>

            <span class="h-4 w-px bg-slate-200 shrink-0 mx-0.5"></span>

            <!-- Remaining Thematic Rubrics -->
            <router-link
              v-for="rub in tier2Rubrics"
              :key="rub.slug"
              :to="`/kategori/${rub.slug}`"
              class="px-2.5 py-1 rounded-md whitespace-nowrap transition-colors shrink-0"
              :class="route.params.slug === rub.slug
                ? 'bg-[#0A2463] text-white'
                : 'text-slate-700 hover:bg-slate-100 hover:text-[#D91E28]'"
            >
              {{ rub.name }}
            </router-link>
          </nav>
        </div>
      </div>

      <!-- 5. DESKTOP MEGA MENU DROPDOWN (ALL 30 ITEMS) -->
      <div
        v-if="portalState.megaMenuOpen"
        class="hidden lg:block absolute inset-x-0 top-full bg-white border-b-4 border-[#0A2463] shadow-2xl z-50"
      >
        <div class="max-w-7xl mx-auto px-6 lg:px-8 py-6">
          <div class="flex items-center justify-between pb-4 mb-4 border-b border-slate-100">
            <div class="flex items-center gap-2.5">
              <span class="w-2 h-6 rounded-full bg-[#D91E28]"></span>
              <div>
                <h3 class="text-sm font-black uppercase tracking-wider text-[#0A2463]">
                  Direktori Lengkap Kanal & Fitur HAI Mr B.id
                </h3>
                <p class="text-[11px] text-slate-500">PT. Haji Abdullah Iman Cirebon — Media Multiplatform HAI MR B News</p>
              </div>
            </div>
            <div class="flex items-center gap-2">
              <button
                type="button"
                @click="openOfficialBumper"
                class="inline-flex items-center gap-1.5 px-3.5 py-1.5 rounded-lg bg-[#D91E28] text-white text-xs font-bold cursor-pointer"
              >
                <Play class="w-3.5 h-3.5 fill-current" /> Putar Video Bumper Official
              </button>
              <button
                type="button"
                @click="portalState.megaMenuOpen = false"
                class="p-1.5 rounded-lg bg-slate-100 hover:bg-slate-200 text-slate-600 cursor-pointer"
              >
                <X class="w-4 h-4" />
              </button>
            </div>
          </div>

          <div class="grid grid-cols-4 gap-6">
            <div v-for="grp in megaGroups" :key="grp.title" class="space-y-2.5">
              <h4 class="text-xs font-black uppercase tracking-wider pb-1.5 border-b border-slate-100" :class="grp.color">
                {{ grp.title }}
              </h4>
              <div class="grid grid-cols-1 gap-1">
                <button
                  v-for="item in grp.items"
                  :key="item.to + item.label"
                  type="button"
                  @click="navigateTo(item.to)"
                  class="flex items-center justify-between px-2.5 py-1.5 rounded-lg text-xs font-bold text-slate-700 hover:bg-[#0A2463] hover:text-white transition-colors text-left cursor-pointer"
                >
                  <span>{{ item.label }}</span>
                  <ChevronRight class="w-3.5 h-3.5 opacity-50" />
                </button>
              </div>
            </div>
          </div>
        </div>
      </div>
    </header>

    <!-- Floating Desktop Skyscraper Ads (Sisi Kiri & Kanan) -->
    <AdBanner :ads="portalState.ads" position="sidebar_left" />
    <AdBanner :ads="portalState.ads" position="sidebar_right" />

    <!-- Top Header Leaderboard Ad (Sisi Atas Portal) -->
    <div class="max-w-7xl mx-auto px-3 sm:px-6 lg:px-8 pt-3 sm:pt-4 w-full">
      <AdBanner :ads="portalState.ads" position="top_header" />
    </div>

    <!-- ==================== PAGE CONTENT ==================== -->
    <main class="flex-1 w-full">
      <router-view />
    </main>

    <!-- Sticky Bottom Floating Banner (Sisi Bawah Melayang) -->
    <AdBanner :ads="portalState.ads" position="sticky_bottom" />

    <!-- ==================== FOOTER RESMI PT HAI CIREBON ==================== -->
    <footer class="bg-[#071946] text-slate-300 mt-12 border-t-4 border-[#D91E28]">
      <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-10">
        <div class="grid grid-cols-1 md:grid-cols-12 gap-8 pb-8 border-b border-blue-900/70">
          <!-- Brand & Legalitas Column -->
          <div class="md:col-span-5 space-y-4">
            <div class="inline-flex items-center gap-3 bg-white rounded-2xl px-4 py-2.5 shadow-md">
              <img
                :src="resolveImg('/images/logo-haimrb.jpg')"
                alt="HAI MR B News"
                class="h-12 w-auto object-contain mix-blend-multiply"
              />
              <div class="leading-tight">
                <div class="text-base font-black text-[#0A2463]">HAI Mr B<span class="text-[#D91E28]">.id</span></div>
                <div class="text-[10px] font-extrabold uppercase tracking-wider text-slate-500">HAI MR B News Multiplatform</div>
              </div>
            </div>

            <p class="text-xs sm:text-sm text-blue-100/85 leading-relaxed max-w-md">
              {{ portalState.settings.site_description }}
            </p>

            <!-- Legalitas PT HAI Cirebon -->
            <div class="rounded-2xl bg-white/5 border border-white/10 p-3.5 text-[11px] space-y-1 text-blue-100/90">
              <div class="font-black text-[#F5B700] uppercase tracking-wider">
                {{ portalState.settings.company_name }}
              </div>
              <div class="grid grid-cols-1 sm:grid-cols-2 gap-x-3 gap-y-0.5 font-mono text-[10.5px]">
                <span>AHU: {{ portalState.settings.company_ahu }}</span>
                <span>NPWP: {{ portalState.settings.company_npwp }}</span>
                <span>NIB: {{ portalState.settings.company_nib }}</span>
                <span>KBLI: {{ portalState.settings.company_kbli }}</span>
              </div>
            </div>

            <!-- 5 Official Social Media Buttons -->
            <div class="flex flex-wrap items-center gap-2 pt-1">
              <a
                v-for="soc in socialLinks"
                :key="soc.name"
                :href="soc.url"
                target="_blank"
                rel="noopener noreferrer"
                class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-[11px] font-extrabold text-white transition-all shadow-xs"
                :class="soc.bg"
              >
                <span>{{ soc.name }}</span>
                <ExternalLink class="w-3 h-3 opacity-75" />
              </a>
            </div>
          </div>

          <!-- Rubrik Links (All main rubrics) -->
          <div class="md:col-span-3">
            <h4 class="text-xs font-extrabold uppercase tracking-widest text-[#F5B700] mb-3">
              Kanal Berita & Fitur
            </h4>
            <div class="grid grid-cols-2 gap-y-2 gap-x-3 text-xs">
              <router-link to="/kategori/daerah" class="hover:text-white transition-colors">Daerah</router-link>
              <router-link to="/kategori/nasional" class="hover:text-white transition-colors">Nasional</router-link>
              <router-link to="/kategori/seni" class="hover:text-white transition-colors">Seni</router-link>
              <router-link to="/kategori/budaya" class="hover:text-white transition-colors">Budaya</router-link>
              <router-link to="/kategori/pariwisata" class="hover:text-white transition-colors">Pariwisata</router-link>
              <router-link to="/kategori/sejarah" class="hover:text-white transition-colors">Sejarah</router-link>
              <router-link to="/kategori/kuliner" class="hover:text-white transition-colors">Kuliner</router-link>
              <router-link to="/kategori/kerajinan" class="hover:text-white transition-colors">Kerajinan</router-link>
              <router-link to="/kategori/ekonomi" class="hover:text-white transition-colors">Ekonomi</router-link>
              <router-link to="/kategori/politik" class="hover:text-white transition-colors">Politik</router-link>
              <router-link to="/kategori/hukum" class="hover:text-white transition-colors">Hukum</router-link>
              <router-link to="/kategori/pemerintahan" class="hover:text-white transition-colors">Pemerintahan</router-link>
              <router-link to="/kategori/pertanian" class="hover:text-white transition-colors">Pertanian</router-link>
              <router-link to="/kategori/lingkungan-hidup" class="hover:text-white transition-colors">Ling. Hidup</router-link>
              <router-link to="/kategori/perempuan" class="hover:text-white transition-colors">Perempuan</router-link>
              <router-link to="/kategori/anak-muda" class="hover:text-white transition-colors">Anak Muda</router-link>
              <router-link to="/kategori/berita-foto" class="hover:text-white transition-colors">Berita Foto</router-link>
              <router-link to="/kategori/berita-video" class="hover:text-white transition-colors">Berita Video</router-link>
            </div>
          </div>

          <!-- Contact & Redaksi -->
          <div class="md:col-span-4 space-y-3 text-xs">
            <h4 class="text-xs font-extrabold uppercase tracking-widest text-[#F5B700]">
              Alamat Redaksi & Kontak Resmi
            </h4>
            <div class="flex items-start gap-2.5 text-blue-100/85">
              <MapPin class="w-4 h-4 text-[#D91E28] shrink-0 mt-0.5" />
              <span>{{ portalState.settings.office_address }}</span>
            </div>
            <div class="flex items-start gap-2.5 text-blue-100/85">
              <Phone class="w-4 h-4 text-[#F5B700] shrink-0 mt-0.5" />
              <div class="space-y-0.5">
                <a
                  :href="`https://wa.me/${portalState.settings.whatsapp_number || '628138839049'}`"
                  target="_blank"
                  rel="noopener noreferrer"
                  class="hover:text-white font-semibold block"
                >
                  WhatsApp 1: 08138839049
                </a>
                <a
                  :href="`https://wa.me/${portalState.settings.whatsapp_number_2 || '628981256242'}`"
                  target="_blank"
                  rel="noopener noreferrer"
                  class="hover:text-white font-semibold block"
                >
                  WhatsApp 2: 08981256242
                </a>
              </div>
            </div>
            <div class="flex items-center gap-2.5 text-blue-100/85">
              <Mail class="w-4 h-4 text-sky-400 shrink-0" />
              <a :href="`mailto:${portalState.settings.redaksi_email}`" class="hover:text-white font-semibold">
                {{ portalState.settings.redaksi_email }}
              </a>
            </div>
            <div class="pt-2 flex flex-wrap gap-2.5 text-[11px] font-semibold">
              <router-link to="/profil" class="hover:text-[#F5B700]">Profil Perusahaan</router-link>
              <span class="text-blue-700">&bull;</span>
              <router-link to="/redaksi" class="hover:text-[#F5B700]">Susunan Redaksi</router-link>
              <span class="text-blue-700">&bull;</span>
              <router-link to="/kode-etik" class="hover:text-[#F5B700]">Kode Etik</router-link>
              <span class="text-blue-700">&bull;</span>
              <router-link to="/indeks" class="hover:text-[#F5B700]">Indeks Berita</router-link>
            </div>
          </div>
        </div>

        <!-- ==================== STRIP FOOTER RESMI ==================== -->
        <div class="mt-8 pt-8 border-t border-blue-900/80 text-center space-y-4">
          <div class="flex justify-center">
            <div class="inline-flex flex-col sm:flex-row items-center gap-3 bg-gradient-to-r from-[#D91E28] via-[#B0121B] to-[#0A2463] text-white px-6 py-3 rounded-2xl border border-amber-400/40 shadow-lg text-center max-w-3xl">
              <div class="text-center sm:text-left leading-tight">
                <div class="text-[10px] font-extrabold text-[#F5B700] uppercase tracking-widest">
                  {{ portalState.settings.footer_banner_subtitle || 'Media Multiplatform Resmi — PT HAI Cirebon' }}
                </div>
                <div class="text-sm sm:text-base font-black tracking-wider text-white">
                  {{ portalState.settings.footer_banner_title || 'HAI MR B NEWS (HAI Mr B.id)' }}
                </div>
              </div>
              <div class="hidden sm:block h-6 w-px bg-white/25"></div>
              <div class="text-[11px] font-semibold text-amber-100 text-center sm:text-left">
                {{ portalState.settings.footer_banner_tagline }}
              </div>
            </div>
          </div>

          <div class="text-xs text-slate-300 font-medium pt-1">
            Hotline / WhatsApp: <span class="text-white font-bold">{{ portalState.settings.hotline_phone }}</span>
            <span class="text-slate-500 mx-2">&bull;</span>
            Email Redaksi: <span class="text-white font-bold">{{ portalState.settings.redaksi_email }}</span>
          </div>

          <nav class="flex flex-wrap items-center justify-center gap-x-3 gap-y-2 text-xs font-bold text-slate-300 pt-1 tracking-wide" aria-label="Menu Institusional Redaksi">
            <template v-for="(btn, idx) in footerNavItems" :key="idx">
              <span v-if="idx > 0" class="text-slate-500 font-normal">|</span>
              <router-link
                v-if="btn.url && btn.url.startsWith('/')"
                :to="btn.url"
                class="hover:text-[#F5B700] transition-colors"
              >
                {{ btn.label }}
              </router-link>
              <a
                v-else-if="btn.url"
                :href="btn.url"
                target="_blank"
                rel="noopener"
                class="hover:text-[#F5B700] transition-colors"
              >
                {{ btn.label }}
              </a>
              <span v-else class="text-slate-300">{{ btn.label }}</span>
            </template>
          </nav>

          <div class="pt-4 flex flex-col sm:flex-row items-center justify-between gap-2 max-w-4xl mx-auto px-4 text-[11px] text-slate-400">
            <div>
              {{ portalState.settings.footer_copyright_prefix || 'Hak Cipta © 2026' }}
              <a
                :href="portalState.settings.footer_copyright_url || 'https://haimrb.id/'"
                class="text-slate-200 hover:text-white font-semibold"
              >
                {{ portalState.settings.footer_copyright || 'HAI Mr B.id — PT. Haji Abdullah Iman Cirebon' }}
              </a>
            </div>

            <button
              type="button"
              @click="scrollToTop"
              class="text-slate-400 hover:text-[#F5B700] transition-colors underline cursor-pointer"
            >
              Kembali ke Atas &uarr;
            </button>
          </div>
        </div>
      </div>
    </footer>

    <!-- ==================== MOBILE BOTTOM APP NAV ==================== -->
    <nav
      class="lg:hidden fixed bottom-0 inset-x-0 z-40 bg-white/95 backdrop-blur-md border-t border-slate-200 shadow-[0_-4px_20px_rgba(10,36,99,0.08)] safe-pb"
      aria-label="Navigasi Mobile"
    >
      <div class="grid grid-cols-5 h-16 max-w-lg mx-auto">
        <router-link
          to="/"
          class="flex flex-col items-center justify-center gap-1 text-[10px] font-bold transition-colors"
          :class="route.name === 'home' ? 'text-[#D91E28]' : 'text-slate-500'"
        >
          <Home class="w-5 h-5" />
          <span>Beranda</span>
        </router-link>

        <button
          type="button"
          @click="portalState.drawerOpen = true"
          class="flex flex-col items-center justify-center gap-1 text-[10px] font-bold text-slate-500 hover:text-[#0A2463]"
        >
          <LayoutGrid class="w-5 h-5" />
          <span>Kanal</span>
        </button>

        <button
          type="button"
          @click="portalState.searchOpen = true"
          class="flex flex-col items-center justify-center gap-1 text-[10px] font-bold text-slate-500 hover:text-[#0A2463]"
        >
          <div class="w-10 h-10 -mt-5 rounded-full bg-gradient-to-tr from-[#D91E28] to-[#0A2463] text-white flex items-center justify-center shadow-lg ring-4 ring-white">
            <Search class="w-5 h-5" />
          </div>
          <span class="-mt-0.5 text-[#0A2463]">Cari</span>
        </button>

        <router-link
          to="/indeks"
          class="flex flex-col items-center justify-center gap-1 text-[10px] font-bold transition-colors"
          :class="route.path === '/indeks' ? 'text-[#D91E28]' : 'text-slate-500 hover:text-[#0A2463]'"
        >
          <Newspaper class="w-5 h-5" />
          <span>Indeks</span>
        </router-link>

        <router-link
          to="/redaksi"
          class="flex flex-col items-center justify-center gap-1 text-[10px] font-bold transition-colors"
          :class="route.path === '/redaksi' || route.path === '/profil' ? 'text-[#D91E28]' : 'text-slate-500 hover:text-[#0A2463]'"
        >
          <Info class="w-5 h-5" />
          <span>Redaksi</span>
        </router-link>
      </div>
    </nav>

    <!-- ==================== SLIDE-OVER RUBRIK DRAWER (ALL 30 FEATURES) ==================== -->
    <div v-if="portalState.drawerOpen" class="fixed inset-0 z-50 flex">
      <div class="fixed inset-0 bg-slate-950/70 backdrop-blur-xs" @click="portalState.drawerOpen = false"></div>
      <div class="relative w-[88%] max-w-sm bg-white h-full z-10 flex flex-col shadow-2xl">
        <div class="p-4 border-b border-slate-200 flex items-center justify-between bg-gradient-to-r from-[#0A2463] to-[#1446A0] text-white">
          <div class="flex items-center gap-2.5">
            <div class="bg-white rounded-xl p-1">
              <img :src="resolveImg('/images/logo-haimrb.jpg')" alt="HAI Mr B.id" class="h-9 w-auto object-contain mix-blend-multiply" />
            </div>
            <div>
              <div class="text-sm font-black">HAI Mr B<span class="text-[#F5B700]">.id</span></div>
              <div class="text-[9.5px] text-blue-100 uppercase tracking-wider">PT HAI Cirebon</div>
            </div>
          </div>
          <button
            type="button"
            @click="portalState.drawerOpen = false"
            class="w-9 h-9 rounded-xl bg-white/10 hover:bg-[#D91E28] flex items-center justify-center text-white"
          >
            <X class="w-5 h-5" />
          </button>
        </div>

        <div class="flex-1 overflow-y-auto p-4 space-y-5">
          <!-- Bumper Quick Button -->
          <button
            type="button"
            @click="openOfficialBumper"
            class="w-full py-2.5 px-3 rounded-xl bg-gradient-to-r from-[#D91E28] to-[#0A2463] text-white text-xs font-extrabold flex items-center justify-center gap-2 shadow-sm"
          >
            <Play class="w-4 h-4 fill-current text-[#F5B700]" />
            <span>Putar Video Bumper Logo Official</span>
          </button>

          <div v-for="grp in megaGroups" :key="grp.title">
            <p class="text-[10px] font-extrabold uppercase tracking-widest text-slate-400 px-1 mb-2">
              {{ grp.title }}
            </p>
            <div class="grid grid-cols-2 gap-1.5">
              <button
                v-for="item in grp.items"
                :key="item.to + item.label"
                type="button"
                @click="navigateTo(item.to)"
                class="flex items-center justify-between px-3 py-2 rounded-xl bg-slate-50 hover:bg-[#0A2463] hover:text-white text-slate-800 text-xs font-bold transition-colors text-left"
              >
                <span class="truncate">{{ item.label }}</span>
                <ChevronRight class="w-3.5 h-3.5 opacity-60 shrink-0" />
              </button>
            </div>
          </div>
        </div>

        <div class="p-4 border-t border-slate-200 bg-slate-50 space-y-2">
          <a
            :href="`https://wa.me/${portalState.settings.whatsapp_number || '628138839049'}`"
            target="_blank"
            rel="noopener noreferrer"
            class="w-full py-2.5 rounded-xl bg-[#0A2463] hover:bg-[#D91E28] text-white text-xs font-extrabold flex items-center justify-center gap-2 transition-colors"
          >
            <Phone class="w-4 h-4 text-[#F5B700]" />
            <span>Hotline WA: 08138839049</span>
          </a>
        </div>
      </div>
    </div>

    <!-- ==================== SEARCH MODAL ==================== -->
    <div
      v-if="portalState.searchOpen"
      class="fixed inset-0 z-50 flex items-start sm:items-center justify-center p-4 pt-16 sm:pt-4"
    >
      <div class="fixed inset-0 bg-slate-950/70 backdrop-blur-xs" @click="portalState.searchOpen = false"></div>
      <div class="relative bg-white rounded-2xl w-full max-w-lg p-5 shadow-2xl z-10 border border-slate-200">
        <div class="flex items-center justify-between pb-3 mb-4 border-b border-slate-100">
          <h3 class="text-sm font-extrabold uppercase tracking-wider text-[#0A2463] flex items-center gap-2">
            <Search class="w-4 h-4 text-[#D91E28]" />
            Pencarian Berita HAI Mr B.id
          </h3>
          <button
            type="button"
            @click="portalState.searchOpen = false"
            class="p-1.5 rounded-lg hover:bg-slate-100 text-slate-500"
          >
            <X class="w-5 h-5" />
          </button>
        </div>

        <form @submit.prevent="submitSearch" class="space-y-4">
          <div class="relative">
            <input
              v-model="searchInput"
              type="text"
              autofocus
              placeholder="Ketik judul, topik, tokoh, atau daerah..."
              class="w-full pl-4 pr-12 py-3.5 rounded-xl bg-slate-50 border border-slate-200 focus:border-[#0A2463] focus:bg-white text-sm focus:outline-none"
            />
            <button
              type="submit"
              class="absolute right-2 top-1/2 -translate-y-1/2 px-3 py-1.5 rounded-lg bg-[#D91E28] text-white text-xs font-bold"
            >
              Cari
            </button>
          </div>

          <div class="flex flex-wrap items-center gap-1.5 text-xs">
            <span class="font-bold text-slate-500 mr-1">Topik Hangat:</span>
            <button
              v-for="tag in ['Cirebon', 'Gegesik', 'Daerah', 'Nasional', 'Seni', 'Budaya', 'Ekonomi', 'UMKM']"
              :key="tag"
              type="button"
              @click="openQuickTag(tag)"
              class="px-3 py-1 rounded-full bg-slate-100 hover:bg-[#0A2463] hover:text-white text-slate-700 font-semibold transition-colors"
            >
              #{{ tag }}
            </button>
          </div>
        </form>
      </div>
    </div>

    <!-- ==================== BOOKMARKS DRAWER ==================== -->
    <div v-if="portalState.bookmarksOpen" class="fixed inset-0 z-50 flex justify-end">
      <div class="fixed inset-0 bg-slate-950/70 backdrop-blur-xs" @click="portalState.bookmarksOpen = false"></div>
      <div class="relative w-full max-w-md bg-[#F4F6FA] h-full z-10 flex flex-col shadow-2xl">
        <div class="p-4 bg-[#0A2463] text-white flex items-center justify-between border-b-2 border-[#D91E28]">
          <div class="flex items-center gap-2">
            <Bookmark class="w-5 h-5 text-[#F5B700]" />
            <h3 class="text-sm font-extrabold uppercase tracking-wider">Berita Tersimpan</h3>
          </div>
          <button
            type="button"
            @click="portalState.bookmarksOpen = false"
            class="p-1.5 rounded-lg hover:bg-white/10"
          >
            <X class="w-5 h-5" />
          </button>
        </div>

        <div class="flex-1 overflow-y-auto p-4 space-y-3">
          <div v-if="!portalState.bookmarks.length" class="text-center py-14 text-slate-400">
            <Bookmark class="w-12 h-12 mx-auto mb-3 opacity-30" />
            <p class="font-bold text-sm text-slate-600">Belum Ada Berita Tersimpan</p>
            <p class="text-xs mt-1">Ketuk ikon bookmark pada kartu berita untuk menyimpannya di sini.</p>
          </div>

          <div
            v-for="item in portalState.bookmarks"
            :key="item.slug"
            class="bg-white rounded-xl p-3 border border-slate-200 flex gap-3 items-center shadow-2xs"
          >
            <router-link
              :to="`/berita/${item.slug}`"
              @click="portalState.bookmarksOpen = false"
              class="w-20 h-16 rounded-lg overflow-hidden shrink-0 bg-slate-100"
            >
              <img :src="resolveImg(item.thumbnail)" :alt="item.title" class="w-full h-full object-cover" />
            </router-link>
            <div class="flex-1 min-w-0">
              <span class="text-[10px] font-extrabold text-[#D91E28] uppercase">{{ item.category_name }}</span>
              <router-link
                :to="`/berita/${item.slug}`"
                @click="portalState.bookmarksOpen = false"
                class="block text-xs font-bold text-slate-900 hover:text-[#0A2463] line-clamp-2 leading-snug"
              >
                {{ item.title }}
              </router-link>
              <span class="text-[10px] text-slate-400">{{ timeAgoID(item.published_at) }}</span>
            </div>
            <button
              type="button"
              @click="toggleBookmark(item)"
              class="p-2 text-slate-400 hover:text-[#D91E28]"
              aria-label="Hapus simpanan"
            >
              <Trash2 class="w-4 h-4" />
            </button>
          </div>
        </div>

        <div class="p-4 bg-white border-t border-slate-200 flex items-center justify-between">
          <button
            v-if="portalState.bookmarks.length"
            type="button"
            @click="clearBookmarks"
            class="text-xs font-bold text-[#D91E28] hover:underline"
          >
            Hapus Semua
          </button>
          <span v-else></span>
          <button
            type="button"
            @click="portalState.bookmarksOpen = false"
            class="px-4 py-2 rounded-xl bg-[#0A2463] text-white text-xs font-bold"
          >
            Tutup
          </button>
        </div>
      </div>
    </div>

    <!-- ==================== VIDEO PLAYER MODAL (MP4 BUMPER & YOUTUBE) ==================== -->
    <div
      v-if="portalState.videoModal"
      class="fixed inset-0 z-50 flex items-center justify-center p-3 sm:p-6"
    >
      <div class="fixed inset-0 bg-slate-950/85 backdrop-blur-xs" @click="portalState.videoModal = null"></div>
      <div class="relative bg-[#071946] border border-blue-800 rounded-2xl w-full max-w-3xl overflow-hidden text-white shadow-2xl z-10">
        <button
          type="button"
          @click="portalState.videoModal = null"
          class="absolute top-3 right-3 z-20 w-9 h-9 rounded-full bg-black/60 hover:bg-[#D91E28] text-white flex items-center justify-center cursor-pointer"
        >
          <X class="w-5 h-5" />
        </button>
        <div class="aspect-video bg-black w-full">
          <video
            v-if="portalState.videoModal.video_url"
            :src="resolveImg(portalState.videoModal.video_url)"
            :poster="resolveImg(portalState.videoModal.thumbnail || '/images/logo-haimrb.jpg')"
            controls
            autoplay
            playsinline
            class="w-full h-full object-contain bg-black"
          ></video>
          <iframe
            v-else
            :src="`https://www.youtube.com/embed/${portalState.videoModal.youtube_id}?autoplay=1`"
            class="w-full h-full"
            frameborder="0"
            allow="autoplay; encrypted-media; picture-in-picture"
            allowfullscreen
          ></iframe>
        </div>
        <div class="p-5 space-y-2">
          <div class="inline-flex items-center gap-1.5 bg-[#D91E28] text-white text-[10px] font-black uppercase px-2.5 py-0.5 rounded">
            <Sparkles v-if="portalState.videoModal.is_official_bumper" class="w-3 h-3 text-[#F5B700]" />
            <Play v-else class="w-3 h-3 fill-current" />
            <span>{{ portalState.videoModal.is_official_bumper ? 'VIDEO BUMPER OFFICIAL • HAI MR B NEWS' : 'HAI MR B VIDEO • MULTIPLATFORM' }}</span>
          </div>
          <h3 class="text-base sm:text-lg font-extrabold leading-snug">{{ portalState.videoModal.title }}</h3>
          <p class="text-xs sm:text-sm text-blue-100/80 leading-relaxed">{{ portalState.videoModal.caption }}</p>
        </div>
      </div>
    </div>

    <!-- ==================== PHOTO LIGHTBOX MODAL ==================== -->
    <div
      v-if="portalState.photoModal"
      class="fixed inset-0 z-50 flex items-center justify-center p-3 sm:p-6"
    >
      <div class="fixed inset-0 bg-slate-950/90 backdrop-blur-xs" @click="portalState.photoModal = null"></div>
      <div class="relative bg-slate-900 border border-slate-700 rounded-2xl w-full max-w-3xl overflow-hidden text-white shadow-2xl z-10">
        <button
          type="button"
          @click="portalState.photoModal = null"
          class="absolute top-3 right-3 z-20 w-9 h-9 rounded-full bg-black/70 hover:bg-[#D91E28] text-white flex items-center justify-center cursor-pointer"
        >
          <X class="w-5 h-5" />
        </button>
        <div class="bg-black flex items-center justify-center max-h-[60vh] overflow-hidden">
          <img
            :src="resolveImg(portalState.photoModal.thumbnail)"
            :alt="portalState.photoModal.title"
            class="max-h-[60vh] w-auto object-contain"
          />
        </div>
        <div class="p-5 space-y-2">
          <span class="inline-block bg-[#F5B700] text-slate-950 text-[10px] font-black uppercase px-2.5 py-0.5 rounded">
            Berita Foto HAI Mr B.id
          </span>
          <h3 class="text-base sm:text-lg font-extrabold leading-snug">{{ portalState.photoModal.title }}</h3>
          <p class="text-xs sm:text-sm text-slate-300">{{ portalState.photoModal.caption || portalState.photoModal.excerpt }}</p>
          <router-link
            :to="`/berita/${portalState.photoModal.slug}`"
            @click="portalState.photoModal = null"
            class="inline-flex items-center gap-1 text-xs font-bold text-[#F5B700] hover:underline pt-1"
          >
            Baca Liputan Lengkap &rarr;
          </router-link>
        </div>
      </div>
    </div>
  </div>
</template>
