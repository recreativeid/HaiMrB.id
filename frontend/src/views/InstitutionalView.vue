<script setup>
import { ref, computed, watch, onMounted } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { api, resolveImg } from '../api/client'
import { portalState } from '../composables/usePortal'
import { defaultPages } from '../data/pagesData.js'
import {
  Shield,
  ShieldCheck,
  Users,
  FileCheck,
  Lock,
  AlertTriangle,
  Scale,
  Phone,
  Mail,
  MapPin,
  CheckCircle2,
  Share2,
  Printer,
  ChevronRight,
  Award,
  BookOpen,
  Building2,
  Play,
} from 'lucide-vue-next'

const route = useRoute()
const router = useRouter()

const props = defineProps({
  defaultTab: {
    type: String,
    default: 'profil',
  },
})

const activeTab = ref(props.defaultTab || 'profil')
const team = ref([])
const pagesData = ref([...defaultPages])

const tabs = [
  { id: 'profil', label: 'Profil & Legalitas', icon: BookOpen, routePath: '/profil' },
  { id: 'redaksi', label: 'Susunan Redaksi', icon: Users, routePath: '/redaksi' },
  { id: 'kode-etik', label: 'Kode Etik', icon: ShieldCheck, routePath: '/kode-etik' },
  { id: 'pedoman', label: 'Pedoman Media Siber', icon: FileCheck, routePath: '/pedoman-media-siber' },
  { id: 'privacy', label: 'Kebijakan Privasi', icon: Lock, routePath: '/privacy-policy' },
  { id: 'disclaimer', label: 'Disclaimer', icon: AlertTriangle, routePath: '/disclaimer' },
  { id: 'dewan-pers', label: 'Dewan PERS', icon: Scale, routePath: '/dewan-pers' },
]

function determineTabFromRoute() {
  const p = route.path.toLowerCase()
  if (p.includes('/kode-etik')) activeTab.value = 'kode-etik'
  else if (p.includes('/pedoman-media-siber')) activeTab.value = 'pedoman'
  else if (p.includes('/privacy-policy') || p.includes('/kebijakan-privasi')) activeTab.value = 'privacy'
  else if (p.includes('/disclaimer')) activeTab.value = 'disclaimer'
  else if (p.includes('/dewan-pers')) activeTab.value = 'dewan-pers'
  else if (p.includes('/redaksi')) activeTab.value = 'redaksi'
  else if (p.includes('/profil') || p.includes('/tentang') || p.includes('/kontak')) activeTab.value = 'profil'
  else activeTab.value = props.defaultTab || 'profil'
}

watch(() => route.path, determineTabFromRoute, { immediate: true })

function switchTab(t) {
  activeTab.value = t.id
  if (route.path !== t.routePath) {
    router.push(t.routePath)
  }
}

async function loadData() {
  try {
    const resTeam = await api.get('/redaksi')
    team.value = resTeam.data || []
  } catch (e) {
    console.warn('Failed to load editorial team:', e)
  }

  try {
    const resPages = await api.get('/pages')
    if (resPages?.data && Array.isArray(resPages.data)) {
      pagesData.value = resPages.data
    }
  } catch (e) {
    console.warn('Failed to load pages data:', e)
  }
}

onMounted(() => {
  determineTabFromRoute()
  loadData()
})

const redaksiPage = computed(() => pagesData.value.find((p) => p.slug === 'redaksi') || defaultPages[0])
const kodeEtikPage = computed(() => pagesData.value.find((p) => p.slug === 'kode-etik') || defaultPages[1])
const pedomanPage = computed(() => pagesData.value.find((p) => p.slug === 'pedoman-media-siber') || defaultPages[2])
const privacyPage = computed(() => pagesData.value.find((p) => p.slug === 'privacy-policy') || defaultPages[3])
const disclaimerPage = computed(() => pagesData.value.find((p) => p.slug === 'disclaimer') || defaultPages[4])
const dewanPersPage = computed(() => pagesData.value.find((p) => p.slug === 'dewan-pers') || defaultPages[5])

const activeTabTitle = computed(() => {
  const current = tabs.find((t) => t.id === activeTab.value)
  return current ? current.label : 'Dokumen Redaksi'
})

function printPage() {
  window.print()
}

function sharePage() {
  if (navigator.share) {
    navigator.share({
      title: `${activeTabTitle.value} - ${portalState.settings.site_title}`,
      url: window.location.href,
    }).catch(() => {})
  } else {
    navigator.clipboard.writeText(window.location.href)
    alert('Tautan halaman berhasil disalin!')
  }
}
</script>

<template>
  <div class="max-w-6xl mx-auto px-3 sm:px-6 lg:px-8 py-6 sm:py-10 space-y-8">
    <!-- Breadcrumb & Top Bar -->
    <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3 pb-3 border-b border-slate-200">
      <div class="flex items-center gap-2 text-xs text-slate-500">
        <router-link to="/" class="hover:text-[#0A2463] font-semibold">Beranda</router-link>
        <ChevronRight class="w-3.5 h-3.5 text-slate-400" />
        <span class="font-bold text-[#D91E28]">Informasi Perusahaan &amp; Pers</span>
        <ChevronRight class="w-3.5 h-3.5 text-slate-400" />
        <span class="font-bold text-slate-800 uppercase">{{ activeTabTitle }}</span>
      </div>

      <div class="flex items-center gap-2 print:hidden">
        <button
          type="button"
          @click="sharePage"
          class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg border border-slate-200 bg-white hover:bg-slate-50 text-xs font-semibold text-slate-700 shadow-2xs transition-colors cursor-pointer"
        >
          <Share2 class="w-3.5 h-3.5" />
          <span>Bagikan</span>
        </button>
        <button
          type="button"
          @click="printPage"
          class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg border border-slate-200 bg-white hover:bg-slate-50 text-xs font-semibold text-slate-700 shadow-2xs transition-colors cursor-pointer"
        >
          <Printer class="w-3.5 h-3.5" />
          <span>Cetak Dokumen</span>
        </button>
      </div>
    </div>

    <!-- Institutional Tab Navigation Pills -->
    <nav class="flex items-center gap-2 overflow-x-auto pb-2 no-scrollbar print:hidden" aria-label="Navigasi Halaman Institusional">
      <button
        v-for="t in tabs"
        :key="t.id"
        type="button"
        @click="switchTab(t)"
        class="inline-flex items-center gap-2 px-4 py-2.5 rounded-xl text-xs sm:text-sm font-bold whitespace-nowrap transition-all shrink-0 shadow-2xs cursor-pointer"
        :class="
          activeTab === t.id
            ? 'bg-[#0A2463] text-white shadow-md ring-2 ring-[#D91E28]/30'
            : 'bg-white text-slate-700 hover:bg-slate-100 hover:text-[#0A2463] border border-slate-200/90'
        "
      >
        <component :is="t.icon" class="w-4 h-4" :class="activeTab === t.id ? 'text-[#F5B700]' : 'text-slate-400'" />
        <span>{{ t.label }}</span>
      </button>
    </nav>

    <!-- ============================================================== -->
    <!-- TAB 1: REDAKSI & SUSUNAN REDAKSI RESMI                        -->
    <!-- ============================================================== -->
    <div v-if="activeTab === 'redaksi'" class="space-y-6">
      <div class="bg-gradient-to-r from-[#071946] via-[#0A2463] to-[#1446A0] text-white rounded-3xl p-6 sm:p-8 shadow-md border-b-4 border-[#D91E28]">
        <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
          <div class="space-y-1.5">
            <span class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-white/10 text-[#F5B700] text-[11px] font-black uppercase tracking-wider">
              <Award class="w-3.5 h-3.5" /> Susunan Redaksi Resmi
            </span>
            <h1 class="text-2xl sm:text-3xl font-black font-editorial tracking-tight text-white">
              SUSUNAN REDAKSI HAI MR B NEWS
            </h1>
            <p class="text-xs sm:text-sm text-blue-100/90">
              {{ portalState.settings.company_name }} &bull; AHU-003311.AH.01.31.2022 &bull; KBLI 63122 &amp; 58130
            </p>
          </div>
          <div class="shrink-0 bg-white/10 p-3 rounded-2xl border border-white/20 text-center">
            <span class="text-[10px] uppercase font-bold text-blue-200 block">Kepatuhan Hukum</span>
            <span class="text-sm font-extrabold text-[#F5B700]">UU Pers No. 40 / 1999</span>
          </div>
        </div>
      </div>

      <!-- Boks Susunan Redaksi Resmi Sesuai Form Klien -->
      <div class="bg-white rounded-3xl border border-slate-200 p-6 sm:p-8 shadow-2xs space-y-6">
        <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3 pb-4 border-b border-slate-100">
          <div class="flex items-center gap-3">
            <img :src="resolveImg('/images/logo-haimrb.jpg')" alt="HAI MR B News" class="h-14 w-auto object-contain" />
            <div>
              <h2 class="text-lg font-black text-[#0A2463]">Boks Susunan Redaksi &amp; Perusahaan</h2>
              <p class="text-xs text-slate-500">Media Multiplatform HAI MR B News (HAI Mr B.id)</p>
            </div>
          </div>
          <span class="text-[11px] font-bold text-[#D91E28] bg-red-50 px-3 py-1 rounded-full self-start sm:self-auto">
            KTA &amp; SK Resmi PT HAI Cirebon
          </span>
        </div>

        <!-- Ringkasan Terstruktur Pimpinan, Redaksi, Biro Wartawan, Marketing/Sirkulasi/Iklan -->
        <div class="grid grid-cols-1 md:grid-cols-2 gap-4 text-xs sm:text-sm">
          <div class="p-4 rounded-2xl bg-blue-50/60 border border-blue-100 space-y-2.5">
            <div>
              <span class="text-[10px] font-black uppercase tracking-wider text-[#D91E28]">Pemimpin Perusahaan / Redaksi</span>
              <div class="font-black text-base text-[#0A2463]">MOH RIFAI</div>
            </div>
            <div>
              <span class="text-[10px] font-black uppercase tracking-wider text-[#D91E28]">Penasehat Hukum</span>
              <div class="font-bold text-slate-900">Dr. H. Harmono, SH, MH</div>
            </div>
            <div>
              <span class="text-[10px] font-black uppercase tracking-wider text-[#D91E28]">Redaktur Pelaksana</span>
              <div class="font-bold text-slate-900">Mohammad Abdillah Farhan</div>
            </div>
            <div>
              <span class="text-[10px] font-black uppercase tracking-wider text-[#D91E28]">Redaktur</span>
              <div class="font-semibold text-slate-800">Ana Sumianah, Naufal Rifan Analisa, Mohammad Alfian Darmawan</div>
            </div>
          </div>

          <div class="p-4 rounded-2xl bg-red-50/50 border border-red-100 space-y-2">
            <span class="text-[10px] font-black uppercase tracking-wider text-[#D91E28] block">Wartawan / Reporter Biro Daerah</span>
            <ul class="space-y-1.5 text-xs text-slate-800">
              <li><strong class="text-[#0A2463]">CIREBON:</strong> Mohammad Abdul Mukti, Maesaroh</li>
              <li><strong class="text-[#0A2463]">JAKARTA:</strong> Sunariyadi</li>
              <li><strong class="text-[#0A2463]">BEKASI:</strong> Mohammad Wahidin, Reza, Arya</li>
              <li><strong class="text-[#0A2463]">SUBANG:</strong> Mohammad Jumadi, Faizal, Sammy</li>
              <li><strong class="text-[#0A2463]">BANDUNG:</strong> Andriyani</li>
              <li><strong class="text-[#0A2463]">CIAMIS:</strong> Nurmawan, Wina</li>
            </ul>
            <div class="pt-2 mt-2 border-t border-red-200/70 grid grid-cols-3 gap-2 text-xs">
              <div>
                <span class="text-[10px] font-black uppercase text-[#D91E28] block">Marketing</span>
                <strong class="text-slate-900">Sanita / Endel</strong>
              </div>
              <div>
                <span class="text-[10px] font-black uppercase text-[#D91E28] block">Sirkulasi</span>
                <strong class="text-slate-900">Pepen</strong>
              </div>
              <div>
                <span class="text-[10px] font-black uppercase text-[#D91E28] block">Iklan</span>
                <strong class="text-slate-900">Tarsidi</strong>
              </div>
            </div>
          </div>
        </div>

        <!-- Daftar Kartu Anggota Redaksi Dinamis -->
        <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-3.5 pt-2">
          <div
            v-for="m in team"
            :key="m.id"
            class="p-4 rounded-2xl border border-slate-200/90 bg-slate-50/60 hover:bg-white hover:border-[#0A2463]/50 transition-all shadow-2xs"
          >
            <span class="text-[10px] font-black uppercase tracking-wider text-[#D91E28] block mb-1">
              {{ m.division || 'Redaksi' }}
            </span>
            <h3 class="text-sm font-extrabold text-slate-900">{{ m.name }}</h3>
            <p class="text-xs font-bold text-[#0A2463] mt-0.5">{{ m.position || m.role }}</p>
            <p v-if="m.description" class="text-xs text-slate-500 mt-1.5">{{ m.description }}</p>
            <div v-if="m.email || m.phone" class="text-[11px] text-slate-500 mt-2.5 pt-2 border-t border-slate-200/60">
              <span v-if="m.email" class="block">{{ m.email }}</span>
              <span v-if="m.phone" class="block">{{ m.phone }}</span>
            </div>
          </div>
        </div>
      </div>

      <!-- Landasan Moral & Etika Pers -->
      <div class="bg-white rounded-3xl border border-slate-200 p-6 sm:p-8 shadow-2xs space-y-5">
        <div class="flex items-center gap-2.5 pb-3 border-b border-slate-100">
          <span class="w-9 h-9 rounded-xl bg-blue-50 text-[#0A2463] flex items-center justify-center">
            <BookOpen class="w-5 h-5" />
          </span>
          <div>
            <h2 class="text-lg font-black text-[#0A2463]">Landasan Moral &amp; Etika Profesi Wartawan</h2>
            <p class="text-xs text-slate-500">Pedoman operasional dalam menjaga integritas dan kepercayaan publik</p>
          </div>
        </div>

        <div class="space-y-3 text-xs sm:text-sm text-slate-700 leading-relaxed">
          <p
            v-for="(para, idx) in redaksiPage.moral_foundation"
            :key="idx"
            class="p-4 rounded-2xl bg-slate-50/70 border border-slate-100 hover:border-blue-200 transition-colors"
          >
            {{ para }}
          </p>
        </div>
      </div>

      <!-- Hak Jawab & Hak Koreksi -->
      <div class="bg-amber-50/70 border border-amber-200/80 rounded-2xl p-5 text-xs sm:text-sm text-slate-800 space-y-2">
        <div class="font-extrabold text-amber-900 flex items-center gap-1.5 text-sm">
          <CheckCircle2 class="w-4 h-4 text-amber-700" /> Layanan Hak Jawab dan Hak Koreksi
        </div>
        <p class="leading-relaxed">
          Sesuai Undang-Undang Pers No. 40 Tahun 1999 Pasal 1 ayat (11) dan (12), setiap pihak berhak mengajukan Hak Jawab maupun Hak Koreksi melalui email resmi
          <strong>{{ portalState.settings.redaksi_email }}</strong> atau Hotline <strong>08138839049 / 08981256242</strong>.
        </p>
      </div>
    </div>

    <!-- ============================================================== -->
    <!-- TAB 2: KODE ETIK                                              -->
    <!-- ============================================================== -->
    <div v-if="activeTab === 'kode-etik'" class="space-y-6">
      <div class="bg-gradient-to-r from-[#0A2463] via-[#071946] to-[#D91E28] text-white rounded-3xl p-6 sm:p-8 shadow-md">
        <span class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-white/10 text-[#F5B700] text-[11px] font-black uppercase tracking-wider mb-2">
          <ShieldCheck class="w-3.5 h-3.5" /> Pedoman Etika Pers
        </span>
        <h1 class="text-2xl sm:text-3xl font-black font-editorial tracking-tight">
          KODE ETIK JURNALISTIK HAI MR B NEWS
        </h1>
        <p class="text-xs sm:text-sm text-blue-100/90 mt-1">
          Landasan independensi, integritas moral, dan tanggung jawab pemberitaan PT. Haji Abdullah Iman Cirebon.
        </p>
      </div>

      <div class="bg-white rounded-3xl border border-slate-200 p-6 sm:p-8 shadow-2xs space-y-4">
        <div class="p-5 rounded-2xl bg-gradient-to-br from-[#0A2463] to-[#D91E28] text-white shadow">
          <div class="text-[10px] font-black uppercase tracking-widest text-[#F5B700] mb-1">
            Komitmen Redaksi Multiplatform
          </div>
          <p class="text-sm sm:text-base font-semibold leading-relaxed">
            "{{ kodeEtikPage.commitment_text }}"
          </p>
        </div>

        <div class="p-4 rounded-2xl bg-blue-50/70 border border-blue-200 text-xs sm:text-sm text-slate-800 leading-relaxed">
          <strong class="text-[#0A2463] font-extrabold block mb-1">Standar Verifikasi Multiplatform:</strong>
          "{{ kodeEtikPage.tni_polri_support }}"
        </div>
      </div>

      <div class="bg-white rounded-3xl border border-slate-200 p-6 sm:p-8 shadow-2xs space-y-5">
        <div class="pb-3 border-b border-slate-100">
          <h2 class="text-lg font-black text-[#0A2463]">Sebelas (11) Pasal Kode Etik Jurnalistik (KEJ)</h2>
          <p class="text-xs text-slate-500 mt-0.5">Ditetapkan oleh Dewan Pers sebagai pedoman mutlak wartawan Indonesia</p>
        </div>

        <div class="space-y-3">
          <div
            v-for="item in kodeEtikPage.articles"
            :key="item.pasal"
            class="p-4 rounded-2xl bg-slate-50/70 border border-slate-200/90 hover:border-[#0A2463]/40 transition-colors"
          >
            <h3 class="text-xs sm:text-sm font-extrabold text-[#0A2463]">
              Pasal {{ item.pasal }} — {{ item.title }}
            </h3>
            <p class="text-xs text-slate-700 leading-relaxed mt-1">{{ item.desc }}</p>
          </div>
        </div>
      </div>
    </div>

    <!-- ============================================================== -->
    <!-- TAB 3: PEDOMAN MEDIA SIBER                                    -->
    <!-- ============================================================== -->
    <div v-if="activeTab === 'pedoman'" class="space-y-6">
      <div class="bg-gradient-to-r from-[#071946] to-[#0A2463] text-white rounded-3xl p-6 sm:p-8 shadow-md border-b-4 border-[#D91E28]">
        <span class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-white/10 text-[#F5B700] text-[11px] font-black uppercase tracking-wider mb-2">
          <FileCheck class="w-3.5 h-3.5" /> Regulasi Dewan Pers
        </span>
        <h1 class="text-2xl sm:text-3xl font-black font-editorial tracking-tight">
          PEDOMAN PEMBERITAAN MEDIA SIBER
        </h1>
        <p class="text-xs sm:text-sm text-blue-100/90 mt-1">
          Peraturan Dewan Pers Nomor: 1/Peraturan-DP/III/2012 tentang Standar Operasional Pemberitaan Media Siber di Indonesia.
        </p>
      </div>

      <div class="bg-white rounded-3xl border border-slate-200 p-6 sm:p-8 shadow-2xs space-y-5">
        <div
          v-for="c in pedomanPage.clauses"
          :key="c.no"
          class="p-5 rounded-2xl bg-slate-50/70 border border-slate-200/90 space-y-1.5"
        >
          <div class="text-[11px] font-black uppercase tracking-wider text-[#D91E28]">
            Butir {{ c.no }}
          </div>
          <h3 class="text-sm font-extrabold text-slate-900">{{ c.title }}</h3>
          <p class="text-xs sm:text-sm text-slate-700 leading-relaxed">{{ c.desc }}</p>
        </div>
      </div>
    </div>

    <!-- ============================================================== -->
    <!-- TAB 4: PRIVACY POLICY                                         -->
    <!-- ============================================================== -->
    <div v-if="activeTab === 'privacy'" class="space-y-6">
      <div class="bg-gradient-to-r from-slate-900 via-[#0A2463] to-slate-800 text-white rounded-3xl p-6 sm:p-8 shadow-md border-b-4 border-[#D91E28]">
        <span class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-white/10 text-[#F5B700] text-[11px] font-black uppercase tracking-wider mb-2">
          <Lock class="w-3.5 h-3.5" /> Keamanan &amp; Privasi
        </span>
        <h1 class="text-2xl sm:text-3xl font-black font-editorial tracking-tight">
          KEBIJAKAN PRIVASI (PRIVACY POLICY)
        </h1>
        <p class="text-xs sm:text-sm text-blue-100/90 mt-1">
          Perlindungan data pribadi pembaca, kerahasiaan identitas narasumber, dan keamanan informasi portal HAI Mr B.id.
        </p>
      </div>

      <div class="bg-white rounded-3xl border border-slate-200 p-6 sm:p-8 shadow-2xs space-y-4">
        <div
          v-for="(p, i) in privacyPage.points"
          :key="i"
          class="p-5 rounded-2xl bg-slate-50/70 border border-slate-200/90 space-y-1.5"
        >
          <h3 class="text-sm font-extrabold text-[#0A2463] flex items-center gap-2">
            <CheckCircle2 class="w-4 h-4 text-emerald-600 shrink-0" />
            {{ p.title }}
          </h3>
          <p class="text-xs sm:text-sm text-slate-700 leading-relaxed pl-6">{{ p.desc }}</p>
        </div>
      </div>
    </div>

    <!-- ============================================================== -->
    <!-- TAB 5: DISCLAIMER                                             -->
    <!-- ============================================================== -->
    <div v-if="activeTab === 'disclaimer'" class="space-y-6">
      <div class="bg-gradient-to-r from-[#D91E28] via-red-900 to-[#0A2463] text-white rounded-3xl p-6 sm:p-8 shadow-md">
        <span class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-white/10 text-white text-[11px] font-black uppercase tracking-wider mb-2">
          <AlertTriangle class="w-3.5 h-3.5" /> Sangkalan Hukum
        </span>
        <h1 class="text-2xl sm:text-3xl font-black font-editorial tracking-tight">
          DISCLAIMER &amp; IDENTITAS RESMI
        </h1>
        <p class="text-xs sm:text-sm text-red-100/90 mt-1">
          Ketentuan legalitas PT. Haji Abdullah Iman Cirebon, perlindungan integritas jurnalis, dan batasan tanggung jawab konten.
        </p>
      </div>

      <div class="bg-white rounded-3xl border border-slate-200 p-6 sm:p-8 shadow-2xs space-y-4">
        <div
          v-for="(n, i) in disclaimerPage.notices"
          :key="i"
          class="p-5 rounded-2xl bg-slate-50/70 border border-slate-200/90 space-y-1.5"
        >
          <h3 class="text-sm font-extrabold text-[#D91E28] flex items-center gap-2">
            <Shield class="w-4 h-4 text-[#D91E28] shrink-0" />
            {{ n.title }}
          </h3>
          <p class="text-xs sm:text-sm text-slate-700 leading-relaxed pl-6">{{ n.desc }}</p>
        </div>
      </div>
    </div>

    <!-- ============================================================== -->
    <!-- TAB 6: DEWAN PERS                                             -->
    <!-- ============================================================== -->
    <div v-if="activeTab === 'dewan-pers'" class="space-y-6">
      <div class="bg-gradient-to-r from-[#0A2463] via-[#1446A0] to-[#071946] text-white rounded-3xl p-6 sm:p-8 shadow-md border-b-4 border-[#D91E28]">
        <span class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-white/10 text-[#F5B700] text-[11px] font-black uppercase tracking-wider mb-2">
          <Scale class="w-3.5 h-3.5" /> Kepatuhan Standar Pers
        </span>
        <h1 class="text-2xl sm:text-3xl font-black font-editorial tracking-tight">
          DEWAN PERS &amp; HUKUM PERS
        </h1>
        <p class="text-xs sm:text-sm text-blue-100/90 mt-1">
          Komitmen implementasi Undang-Undang Pokok Pers No. 40 Tahun 1999 dan Standar Perusahaan Pers.
        </p>
      </div>

      <div class="bg-white rounded-3xl border border-slate-200 p-6 sm:p-8 shadow-2xs space-y-4">
        <div
          v-for="(c, i) in dewanPersPage.commitments"
          :key="i"
          class="p-5 rounded-2xl bg-slate-50/70 border border-slate-200/90 space-y-1.5"
        >
          <h3 class="text-sm font-extrabold text-[#0A2463] flex items-center gap-2">
            <Award class="w-4 h-4 text-[#F5B700] shrink-0" />
            {{ c.title }}
          </h3>
          <p class="text-xs sm:text-sm text-slate-700 leading-relaxed pl-6">{{ c.desc }}</p>
        </div>
      </div>
    </div>

    <!-- ============================================================== -->
    <!-- TAB 7: PROFIL PERUSAHAAN, LEGALITAS & VIDEO BUMPER OFFICIAL   -->
    <!-- ============================================================== -->
    <div v-if="activeTab === 'profil'" class="space-y-6">
      <div class="bg-gradient-to-r from-[#0A2463] via-[#071946] to-[#D91E28] text-white rounded-3xl p-6 sm:p-8 shadow-md">
        <span class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-white/10 text-[#F5B700] text-[11px] font-black uppercase tracking-wider mb-2">
          <Building2 class="w-3.5 h-3.5" /> Profil Resmi Perusahaan Pers
        </span>
        <h1 class="text-2xl sm:text-3xl font-black font-editorial tracking-tight text-white">
          HAI Mr B.id — MEDIA MULTIPLATFORM HAI MR B NEWS
        </h1>
        <p class="text-xs sm:text-sm text-blue-100/90 mt-1">
          Dikelola oleh {{ portalState.settings.company_name }}
        </p>
      </div>

      <div class="bg-white rounded-3xl border border-slate-200 p-6 sm:p-8 shadow-2xs space-y-6">
        <div class="flex flex-col sm:flex-row sm:items-center gap-5 pb-5 border-b border-slate-100">
          <img :src="resolveImg('/images/logo-haimrb.jpg')" alt="Logo Resmi HAI MR B News" class="h-24 w-auto object-contain self-start" />
          <div class="space-y-1">
            <span class="inline-block px-3 py-0.5 rounded-full bg-blue-50 text-[#0A2463] text-[10px] font-black uppercase tracking-widest">
              Identitas Resmi Perusahaan Pers
            </span>
            <h2 class="text-xl sm:text-2xl font-black text-[#0A2463]">
              HAI Mr B.id (HAI MR B News)
            </h2>
            <p class="text-xs sm:text-sm font-bold text-[#D91E28]">
              {{ portalState.settings.site_tagline }}
            </p>
          </div>
        </div>

        <div class="grid grid-cols-1 lg:grid-cols-12 gap-6 items-start">
          <!-- Legalitas Card -->
          <div class="lg:col-span-7 space-y-4">
            <p class="text-xs sm:text-sm text-slate-700 leading-relaxed">
              <strong>Media Multiplatform HAI MR B News (HAI Mr B.id)</strong> dikelola secara resmi oleh
              <strong>PT. Haji Abdullah Iman Cirebon (PT HAI Cirebon)</strong> yang berkedudukan di Desa Gegesik Kidul, Kecamatan Gegesik, Kabupaten Cirebon. Portal ini hadir sebagai media berita multiplatform yang terintegrasi dengan kanal YouTube, Instagram, Facebook, TikTok, dan X.
            </p>

            <div class="rounded-2xl bg-slate-50 border border-slate-200 p-5 space-y-3">
              <h3 class="text-sm font-black text-[#0A2463] uppercase tracking-wider flex items-center gap-2">
                <ShieldCheck class="w-4 h-4 text-[#D91E28]" /> Data Legalitas Badan Hukum
              </h3>
              <div class="grid grid-cols-1 sm:grid-cols-2 gap-3 text-xs">
                <div class="p-3 rounded-xl bg-white border border-slate-200/80">
                  <span class="text-[10px] font-bold uppercase text-slate-400 block">Nama Perusahaan</span>
                  <strong class="text-slate-900">PT. Haji Abdullah Iman Cirebon (PT HAI Cirebon)</strong>
                </div>
                <div class="p-3 rounded-xl bg-white border border-slate-200/80">
                  <span class="text-[10px] font-bold uppercase text-slate-400 block">Pemimpin Perusahaan / Redaksi</span>
                  <strong class="text-[#0A2463]">MOH RIFAI</strong>
                </div>
                <div class="p-3 rounded-xl bg-white border border-slate-200/80">
                  <span class="text-[10px] font-bold uppercase text-slate-400 block">Nomor AHU Kemenkumham</span>
                  <strong class="font-mono text-slate-900">AHU-003311.AH.01.31.2022</strong>
                </div>
                <div class="p-3 rounded-xl bg-white border border-slate-200/80">
                  <span class="text-[10px] font-bold uppercase text-slate-400 block">NPWP Perusahaan</span>
                  <strong class="font-mono text-slate-900">65.141.632-455.000</strong>
                </div>
                <div class="p-3 rounded-xl bg-white border border-slate-200/80">
                  <span class="text-[10px] font-bold uppercase text-slate-400 block">NIB (Nomor Induk Berusaha)</span>
                  <strong class="font-mono text-slate-900">2204220018356</strong>
                </div>
                <div class="p-3 rounded-xl bg-white border border-slate-200/80">
                  <span class="text-[10px] font-bold uppercase text-slate-400 block">KBLI Usaha Media &amp; Portal</span>
                  <strong class="font-mono text-slate-900">63122 &amp; 58130</strong>
                </div>
              </div>
            </div>
          </div>

          <!-- Official Video Bumper Showcase -->
          <div class="lg:col-span-5 rounded-2xl overflow-hidden border-2 border-[#0A2463] bg-slate-950 text-white shadow-md">
            <div class="px-4 py-2.5 bg-gradient-to-r from-[#D91E28] to-[#0A2463] flex items-center justify-between text-xs font-black uppercase">
              <span class="inline-flex items-center gap-1.5">
                <Play class="w-3.5 h-3.5 fill-current text-[#F5B700]" />
                Video Bumper Logo Official
              </span>
            </div>
            <video
              :src="resolveImg(portalState.settings.bumper_video_url || '/videos/bumper-official.mp4')"
              :poster="resolveImg('/images/logo-haimrb.jpg')"
              controls
              playsinline
              class="w-full aspect-video object-contain bg-black"
            ></video>
            <div class="p-3.5 text-[11px] text-blue-100/85 bg-[#071946]">
              Video bumper identitas resmi Media Multiplatform HAI MR B News (HAI Mr B.id).
            </div>
          </div>
        </div>

        <div class="p-5 rounded-2xl bg-slate-50 border border-slate-200 flex flex-col sm:flex-row items-center justify-between gap-4">
          <div class="space-y-1 text-center sm:text-left">
            <div class="text-xs font-black text-[#0A2463] uppercase tracking-wider">
              Susunan Redaksi &amp; Legalitas Pers
            </div>
            <p class="text-[11px] text-slate-500">
              Lihat daftar lengkap Dewan Redaksi, Penasehat Hukum, Biro Wartawan, Marketing, Sirkulasi, dan Iklan.
            </p>
          </div>
          <div class="flex items-center gap-2 shrink-0">
            <button
              type="button"
              @click="switchTab(tabs[1])"
              class="px-4 py-2 rounded-xl bg-[#0A2463] hover:bg-blue-900 text-white text-xs font-extrabold inline-flex items-center gap-1.5 transition-colors cursor-pointer"
            >
              <Users class="w-3.5 h-3.5" />
              <span>Buka Susunan Redaksi</span>
            </button>
            <button
              type="button"
              @click="switchTab(tabs[5])"
              class="px-4 py-2 rounded-xl bg-[#D91E28] hover:bg-red-700 text-white text-xs font-extrabold inline-flex items-center gap-1.5 transition-colors cursor-pointer"
            >
              <AlertTriangle class="w-3.5 h-3.5" />
              <span>Disclaimer</span>
            </button>
          </div>
        </div>
      </div>

      <!-- Kontak Redaksi, Iklan & Pengaduan -->
      <div id="kontak" class="rounded-3xl bg-gradient-to-br from-[#071946] to-[#0A2463] text-white p-6 sm:p-8 shadow-md space-y-4 border-b-4 border-[#D91E28]">
        <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-2 border-b border-white/10 pb-4">
          <div>
            <span class="text-[10px] uppercase font-bold text-[#F5B700] tracking-wider">Layanan Komunikasi Publik</span>
            <h2 class="text-lg font-black text-white">Alamat Redaksi, Hotline WA, Marketing &amp; Iklan</h2>
          </div>
          <div class="text-[11px] text-blue-200">
            Marketing: Sanita/Endel &bull; Sirkulasi: Pepen &bull; Iklan: Tarsidi
          </div>
        </div>

        <div class="grid grid-cols-1 sm:grid-cols-3 gap-4 text-xs sm:text-sm">
          <div class="bg-white/10 rounded-2xl p-4 space-y-1.5">
            <MapPin class="w-5 h-5 text-[#F5B700]" />
            <div class="font-bold text-white">Alamat Redaksi</div>
            <p class="text-blue-100/85 text-xs leading-relaxed">{{ portalState.settings.office_address }}</p>
          </div>

          <div class="bg-white/10 rounded-2xl p-4 space-y-1.5">
            <Phone class="w-5 h-5 text-[#F5B700]" />
            <div class="font-bold text-white">Hotline / WhatsApp Resmi</div>
            <a
              href="https://wa.me/628138839049"
              target="_blank"
              rel="noopener noreferrer"
              class="text-blue-100 hover:text-[#F5B700] text-xs font-semibold block transition-colors"
            >
              WA 1: 08138839049
            </a>
            <a
              href="https://wa.me/628981256242"
              target="_blank"
              rel="noopener noreferrer"
              class="text-blue-100 hover:text-[#F5B700] text-xs font-semibold block transition-colors"
            >
              WA 2: 08981256242
            </a>
          </div>

          <div class="bg-white/10 rounded-2xl p-4 space-y-1.5">
            <Mail class="w-5 h-5 text-[#F5B700]" />
            <div class="font-bold text-white">Email Redaksi &amp; Kerjasama</div>
            <a
              :href="`mailto:${portalState.settings.redaksi_email}`"
              class="text-blue-100 hover:text-[#F5B700] text-xs font-semibold block break-all transition-colors"
            >
              {{ portalState.settings.redaksi_email }}
            </a>
            <p class="text-[10px] text-blue-200/70">Kirimkan rilis pers, hak jawab, atau penawaran iklan.</p>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>
