<script setup>
import { ref, computed, watch, onMounted } from 'vue'
import { useRoute } from 'vue-router'
import { api, resolveImg } from '../api/client'
import { portalState } from '../composables/usePortal'
import NewsCard from '../components/NewsCard.vue'
import AdBanner from '../components/AdBanner.vue'
import { ChevronLeft, ChevronRight, Flame, Clock, Play, Camera, Zap } from 'lucide-vue-next'

const route = useRoute()
const articles = ref([])
const videos = ref([])
const loading = ref(true)
const page = ref(1)
const totalPages = ref(1)
const total = ref(0)
const sortBy = ref('latest')

const slug = computed(() => String(route.params.slug || 'berita-baru'))

const isVideoChannel = computed(() => slug.value === 'berita-video' || slug.value === 'video')
const isPhotoChannel = computed(() => slug.value === 'berita-foto' || slug.value === 'foto')
const isPopularChannel = computed(() => slug.value === 'berita-populer' || slug.value === 'terpopuler')

const currentCategory = computed(() => {
  if (slug.value === 'breaking-news') {
    return {
      name: 'Breaking News',
      description: 'Laporan cepat dan peristiwa mendesak paling aktual dari redaksi HAI Mr B.id (PT. Haji Abdullah Iman Cirebon).',
    }
  }
  if (isPopularChannel.value) {
    return {
      name: 'Berita Populer',
      description: 'Deretan berita paling banyak dibaca dan menjadi sorotan publik di portal HAI Mr B.id.',
    }
  }
  if (slug.value === 'berita-baru' || slug.value === 'terbaru') {
    return {
      name: 'Berita Baru',
      description: 'Arsip kronologis berita terbaru, aktual, dan terverifikasi yang baru diterbitkan redaksi HAI MR B News.',
    }
  }
  if (isPhotoChannel.value) {
    return {
      name: 'Berita Foto',
      description: 'Galeri visual jurnalisme foto peristiwa daerah dan nasional HAI MR B News.',
    }
  }
  if (isVideoChannel.value) {
    return {
      name: 'Berita Video',
      description: 'Tayangan Video Bumper Official serta liputan berita video multiplatform HAI MR B News.',
    }
  }
  return (
    portalState.categories.find((c) => c.slug === slug.value) || {
      name: slug.value.charAt(0).toUpperCase() + slug.value.slice(1).replace(/-/g, ' '),
      description: `Kumpulan liputan dan laporan terkini kanal ${slug.value} — HAI Mr B.id.`,
    }
  )
})

async function fetchArticles() {
  loading.value = true
  try {
    const params = new URLSearchParams({
      page: String(page.value),
      limit: '12',
    })
    if (isPopularChannel.value) {
      params.set('sort', 'popular')
    } else if (slug.value === 'breaking-news') {
      params.set('breaking', 'true')
      if (sortBy.value === 'popular') params.set('sort', 'popular')
    } else if (slug.value !== 'berita-baru' && slug.value !== 'terbaru') {
      params.set('category', slug.value)
      if (sortBy.value === 'popular') params.set('sort', 'popular')
    } else if (sortBy.value === 'popular') {
      params.set('sort', 'popular')
    }

    const requests = [api.get(`/articles?${params.toString()}`)]
    if (isVideoChannel.value) {
      requests.push(api.get('/videos'))
    }
    const [res, vidRes] = await Promise.all(requests)
    articles.value = res.data || []
    total.value = res.total || articles.value.length
    totalPages.value = Math.max(1, res.totalPages || 1)
    if (vidRes?.data) {
      videos.value = vidRes.data
    }
  } finally {
    loading.value = false
  }
}

watch([slug, sortBy], () => {
  page.value = 1
  fetchArticles()
})

watch(page, () => {
  fetchArticles()
  window.scrollTo({ top: 0, behavior: 'smooth' })
})

onMounted(fetchArticles)
</script>

<template>
  <div class="max-w-7xl mx-auto px-3 sm:px-6 lg:px-8 py-5 sm:py-7 space-y-6">
    <!-- Category Header Banner (Merah + Biru Detik Style) -->
    <div class="rounded-2xl bg-gradient-to-r from-[#0A2463] via-[#1446A0] to-[#0A2463] text-white p-5 sm:p-7 shadow-md border-l-4 border-[#D91E28]">
      <div class="flex flex-col sm:flex-row sm:items-end justify-between gap-4">
        <div class="space-y-1.5">
          <div class="text-[11px] font-bold uppercase tracking-widest text-[#F5B700] inline-flex items-center gap-1.5">
            <Zap v-if="slug === 'breaking-news'" class="w-3.5 h-3.5 text-[#F5B700]" />
            <Camera v-else-if="isPhotoChannel" class="w-3.5 h-3.5 text-[#F5B700]" />
            <Play v-else-if="isVideoChannel" class="w-3.5 h-3.5 text-[#F5B700]" />
            <span>Kanal HAI Mr B.id &bull; {{ total }} Berita</span>
          </div>
          <h1 class="font-editorial text-2xl sm:text-3xl font-bold">{{ currentCategory.name }}</h1>
          <p class="text-xs sm:text-sm text-blue-100/85 max-w-2xl">{{ currentCategory.description }}</p>
        </div>

        <div v-if="!isPopularChannel" class="flex items-center gap-2 shrink-0">
          <button
            type="button"
            @click="sortBy = 'latest'"
            class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-xl text-xs font-bold transition-colors cursor-pointer"
            :class="sortBy === 'latest' ? 'bg-[#D91E28] text-white' : 'bg-white/10 text-blue-100 hover:bg-white/20'"
          >
            <Clock class="w-3.5 h-3.5" /> Terbaru
          </button>
          <button
            type="button"
            @click="sortBy = 'popular'"
            class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-xl text-xs font-bold transition-colors cursor-pointer"
            :class="sortBy === 'popular' ? 'bg-[#F5B700] text-slate-950' : 'bg-white/10 text-blue-100 hover:bg-white/20'"
          >
            <Flame class="w-3.5 h-3.5" /> Terpopuler
          </button>
        </div>
      </div>
    </div>

    <!-- Special Video Player Grid for Berita Video -->
    <section v-if="isVideoChannel && videos.length" class="space-y-4">
      <div class="flex items-center gap-2">
        <span class="w-1.5 h-6 rounded-full bg-[#D91E28]"></span>
        <h2 class="text-base sm:text-lg font-black uppercase tracking-tight text-[#0A2463]">
          Tayangan Multiplatform &amp; Video Bumper Official
        </h2>
      </div>
      <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
        <button
          v-for="vid in videos"
          :key="vid.id"
          type="button"
          @click="portalState.videoModal = vid"
          class="group bg-white rounded-2xl border border-slate-200 overflow-hidden shadow-xs hover:shadow-md text-left flex flex-col cursor-pointer"
        >
          <div class="relative aspect-video bg-slate-950 overflow-hidden">
            <img
              :src="vid.youtube_id ? `https://img.youtube.com/vi/${vid.youtube_id}/hqdefault.jpg` : resolveImg(vid.thumbnail || '/images/logo-haimrb.jpg')"
              :alt="vid.title"
              class="w-full h-full object-cover group-hover:scale-105 transition-transform duration-500"
            />
            <div class="absolute inset-0 bg-black/30 flex items-center justify-center">
              <div class="w-11 h-11 rounded-full bg-[#D91E28] text-white flex items-center justify-center shadow-lg group-hover:scale-110 transition-transform">
                <Play class="w-5 h-5 fill-current ml-0.5" />
              </div>
            </div>
            <span class="absolute top-2 left-2 px-2 py-0.5 rounded bg-[#0A2463] text-[#F5B700] text-[9.5px] font-black uppercase">
              {{ vid.is_official_bumper ? 'Official Bumper' : (vid.category_name || 'Video') }}
            </span>
          </div>
          <div class="p-3.5 space-y-1 flex-1">
            <h3 class="text-xs sm:text-sm font-extrabold text-slate-900 group-hover:text-[#D91E28] line-clamp-2 leading-snug">
              {{ vid.title }}
            </h3>
            <p class="text-[11px] text-slate-500 line-clamp-2">{{ vid.caption }}</p>
          </div>
        </button>
      </div>
    </section>

    <!-- Skeleton -->
    <div v-if="loading" class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-4">
      <div v-for="i in 6" :key="i" class="h-64 rounded-2xl bg-slate-200 animate-pulse"></div>
    </div>

    <!-- Articles Grid -->
    <div v-else-if="articles.length" class="space-y-4">
      <div v-if="isPhotoChannel" class="flex items-center justify-between text-xs text-slate-500">
        <span>Klik foto berita untuk membaca laporan lengkap atau buka galeri layar penuh.</span>
      </div>
      <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-4 sm:gap-5">
        <NewsCard v-for="art in articles" :key="art.id" :article="art" variant="grid" />
      </div>
    </div>

    <div v-else-if="!isVideoChannel || !videos.length" class="bg-white rounded-2xl border border-slate-200 p-10 text-center space-y-2">
      <p class="font-bold text-slate-800">Belum ada berita di rubrik ini</p>
      <router-link to="/" class="inline-block text-xs font-bold text-[#D91E28] hover:underline">
        &larr; Kembali ke Beranda
      </router-link>
    </div>

    <!-- Pagination -->
    <div v-if="totalPages > 1" class="flex items-center justify-center gap-2 pt-2">
      <button
        type="button"
        :disabled="page <= 1"
        @click="page--"
        class="px-3.5 py-2 rounded-xl bg-white border border-slate-200 text-xs font-bold text-slate-700 disabled:opacity-40 hover:border-[#0A2463] inline-flex items-center gap-1"
      >
        <ChevronLeft class="w-4 h-4" /> Sebelumnya
      </button>
      <span class="px-4 py-2 rounded-xl bg-[#0A2463] text-white text-xs font-bold">
        Halaman {{ page }} / {{ totalPages }}
      </span>
      <button
        type="button"
        :disabled="page >= totalPages"
        @click="page++"
        class="px-3.5 py-2 rounded-xl bg-white border border-slate-200 text-xs font-bold text-slate-700 disabled:opacity-40 hover:border-[#0A2463] inline-flex items-center gap-1"
      >
        Selanjutnya <ChevronRight class="w-4 h-4" />
      </button>
    </div>

    <!-- Ad Slot -->
    <AdBanner :ads="portalState.ads" position="home_bottom" class="mt-6" />
  </div>
</template>
