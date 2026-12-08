import { reactive, computed } from 'vue'
import {
  api,
  getToken,
  setToken,
  setSessionExpiresAt,
  isSessionExpired,
  clearAuthStorage,
  SESSION_DURATION_MS,
} from '../api/client'
import seedData from '../data/seedData.json'

const BOOKMARKS_KEY = 'haimrb_bookmarks'
const USER_KEY = 'haimrb_user'

const savedBookmarks = (() => {
  try {
    return JSON.parse(localStorage.getItem(BOOKMARKS_KEY) || '[]')
  } catch {
    return []
  }
})()

const savedUser = (() => {
  try {
    if (isSessionExpired()) {
      clearAuthStorage()
      return null
    }
    return JSON.parse(localStorage.getItem(USER_KEY) || 'null')
  } catch {
    return null
  }
})()

export const portalState = reactive({
  settings: {
    ...(seedData.settings || {}),
  },
  categories: [...(seedData.categories || [])],
  ads: [...(seedData.ads || [])],
  bookmarks: savedBookmarks,
  user: savedUser,
  bootstrapped: false,

  // Global UI drawers/modals
  drawerOpen: false,
  megaMenuOpen: false,
  searchOpen: false,
  bookmarksOpen: false,
  videoModal: null,
  photoModal: null,
  toast: null,
})

export function showToast(message, type = 'success') {
  portalState.toast = { message, type, id: Date.now() }
  setTimeout(() => {
    if (portalState.toast && portalState.toast.message === message) {
      portalState.toast = null
    }
  }, 3400)
}

export async function bootstrapPortal(force = false) {
  if (portalState.bootstrapped && !force) return
  try {
    const [setRes, catRes, adRes] = await Promise.all([
      api.get('/settings').catch(() => null),
      api.get('/categories').catch(() => null),
      api.get('/ads').catch(() => null),
    ])
    if (setRes?.data) {
      Object.assign(portalState.settings, setRes.data)
      if (portalState.settings.google_site_verification) {
        let gMeta = document.querySelector('meta[name="google-site-verification"]')
        if (!gMeta) {
          gMeta = document.createElement('meta')
          gMeta.setAttribute('name', 'google-site-verification')
          document.head.appendChild(gMeta)
        }
        gMeta.setAttribute('content', portalState.settings.google_site_verification)
      }
    }
    if (catRes?.data) {
      portalState.categories = catRes.data
    }
    if (adRes?.data) {
      portalState.ads = adRes.data
    }
    portalState.bootstrapped = true
  } catch (e) {
    console.error('Bootstrap error:', e)
  }
}

export async function refreshAds() {
  try {
    const res = await api.get('/ads')
    if (res?.data) {
      portalState.ads = res.data
    }
  } catch (e) {
    console.warn('Refresh ads error:', e)
  }
}

export function isBookmarked(slug) {
  return portalState.bookmarks.some((b) => b.slug === slug)
}

export function toggleBookmark(article) {
  const idx = portalState.bookmarks.findIndex((b) => b.slug === article.slug)
  if (idx >= 0) {
    portalState.bookmarks.splice(idx, 1)
    showToast('Dihapus dari daftar simpan', 'info')
  } else {
    portalState.bookmarks.unshift({
      id: article.id,
      slug: article.slug,
      title: article.title,
      thumbnail: article.thumbnail,
      category_name: article.category_name,
      published_at: article.published_at,
      read_time: article.read_time,
    })
    showToast('Berita disimpan untuk dibaca nanti')
  }
  localStorage.setItem(BOOKMARKS_KEY, JSON.stringify(portalState.bookmarks))
}

export function clearBookmarks() {
  portalState.bookmarks.splice(0)
  localStorage.setItem(BOOKMARKS_KEY, '[]')
}

export const isAuthenticated = computed(() => Boolean(getToken() && portalState.user && !isSessionExpired()))

export async function loginAdmin(usernameOrEmail, password) {
  const res = await api.post('/auth/login', {
    username: usernameOrEmail,
    email: usernameOrEmail,
    password,
  })
  const durationMs = res.expires_in ? Number(res.expires_in) * 1000 : SESSION_DURATION_MS
  setToken(res.token)
  setSessionExpiresAt(Date.now() + durationMs)
  portalState.user = res.user
  localStorage.setItem(USER_KEY, JSON.stringify(res.user))
  return res.user
}

export async function updateAdminAccount(payload) {
  const res = await api.put('/auth/account', payload)
  if (res.token) {
    const durationMs = res.expires_in ? Number(res.expires_in) * 1000 : SESSION_DURATION_MS
    setToken(res.token)
    setSessionExpiresAt(Date.now() + durationMs)
  }
  if (res.user) {
    portalState.user = res.user
    localStorage.setItem(USER_KEY, JSON.stringify(res.user))
  }
  return res
}

export function logoutAdmin() {
  clearAuthStorage()
  portalState.user = null
}
