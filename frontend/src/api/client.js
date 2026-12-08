import seedData from '../data/seedData.json'
import { defaultPages } from '../data/pagesData.js'
import { getSupabaseClient } from './supabase'

export const SESSION_DURATION_MS = 20 * 60 * 1000 // 20 menit

const STORE_KEY = 'haimrb_live_store_v1'
const TOKEN_KEY = 'haimrb_token'
const EXPIRES_KEY = 'haimrb_expires_at'
const USER_KEY = 'haimrb_user'

export function getRuntimeBase() {
  if (typeof window !== 'undefined') {
    const h = window.location.hostname || ''
    const p = window.location.pathname || '/'
    if (/\.github\.io$/i.test(h)) {
      const gh = p.match(/^(\/[^/]+)(?:\/|$)/)
      if (gh) return gh[1] + '/'
    }
    const match = p.match(/^(\/(?:HAI(?:%20|\s)Mr(?:%20|\s)B\.id|HaiMrB\.id))(?:\/|$)/i)
    if (match) {
      return match[1] + '/'
    }
  }
  const base = import.meta.env.BASE_URL || '/'
  return base.endsWith('/') ? base : base + '/'
}

export function extractYoutubeId(input) {
  if (!input) return ''
  const str = String(input).trim()
  if (/^[a-zA-Z0-9_-]{11}$/.test(str)) return str
  const m = str.match(/(?:youtube\.com\/(?:watch\?v=|embed\/|shorts\/)|youtu\.be\/)([a-zA-Z0-9_-]{11})/)
  return m ? m[1] : ''
}

// Konversi otomatis file gambar apa pun (JPG, PNG, WebP, GIF, BMP) menjadi format SVG vector
export async function convertImageFileToSvg(file) {
  if (!file) return null

  if (file.type === 'image/svg+xml' || file.name?.toLowerCase().endsWith('.svg')) {
    return new Promise((resolve, reject) => {
      const reader = new FileReader()
      reader.onload = () => {
        const text = String(reader.result)
        const svgBlob = new Blob([text], { type: 'image/svg+xml' })
        const svgFile = new File([svgBlob], file.name || 'image.svg', { type: 'image/svg+xml' })
        const dataUrl = text.startsWith('data:') ? text : `data:image/svg+xml;charset=utf-8,${encodeURIComponent(text)}`
        resolve({
          file: svgFile,
          blob: svgBlob,
          svgContent: text,
          dataUrl,
        })
      }
      reader.onerror = () => reject(new Error('Gagal membaca file SVG'))
      reader.readAsText(file)
    })
  }

  return new Promise((resolve, reject) => {
    const reader = new FileReader()
    reader.onload = (e) => {
      const rawDataUrl = e.target.result
      const img = new Image()
      img.onload = () => {
        const width = img.naturalWidth || img.width || 1200
        const height = img.naturalHeight || img.height || 800

        let finalWidth = width
        let finalHeight = height
        const maxDim = 1600
        if (finalWidth > maxDim) {
          finalHeight = Math.round((finalHeight * maxDim) / finalWidth)
          finalWidth = maxDim
        }

        const canvas = document.createElement('canvas')
        canvas.width = finalWidth
        canvas.height = finalHeight
        const ctx = canvas.getContext('2d')
        ctx.drawImage(img, 0, 0, finalWidth, finalHeight)

        let optimizedData = ''
        try {
          optimizedData = canvas.toDataURL('image/webp', 0.88)
        } catch (err) {}
        if (!optimizedData || !optimizedData.startsWith('data:image/webp')) {
          optimizedData = canvas.toDataURL('image/jpeg', 0.88)
        }

        const svgContent = `<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 ${finalWidth} ${finalHeight}" width="${finalWidth}" height="${finalHeight}">
  <image width="${finalWidth}" height="${finalHeight}" xlink:href="${optimizedData}" href="${optimizedData}"/>
</svg>`

        const baseName = (file.name ? file.name.replace(/\.[^.]+$/, '') : 'image') + '.svg'
        const svgBlob = new Blob([svgContent], { type: 'image/svg+xml' })
        const svgFile = new File([svgBlob], baseName, { type: 'image/svg+xml' })
        const svgDataUrl = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svgContent)}`

        resolve({
          file: svgFile,
          blob: svgBlob,
          svgContent,
          dataUrl: svgDataUrl,
        })
      }
      img.onerror = () => reject(new Error('Gagal memproses gambar untuk konversi SVG'))
      img.src = rawDataUrl
    }
    reader.onerror = () => reject(new Error('Gagal membaca file gambar'))
    reader.readAsDataURL(file)
  })
}

function createInitialStore() {
  const initial = {
    settings: { ...(seedData.settings || {}) },
    categories: JSON.parse(JSON.stringify(seedData.categories || [])),
    articles: JSON.parse(JSON.stringify(seedData.articles || [])),
    videos: JSON.parse(JSON.stringify(seedData.videos || [])),
    comments: JSON.parse(JSON.stringify(seedData.comments || [])),
    editorial_team: JSON.parse(JSON.stringify(seedData.editorial_team || [])),
    pages: JSON.parse(JSON.stringify(defaultPages)),
    ads: JSON.parse(JSON.stringify(seedData.ads || [])),
    users: JSON.parse(JSON.stringify(seedData.users || [])),
    next_ids: { ...(seedData.next_ids || {}) },
  }
  saveLocalStore(initial)
  return initial
}

// Inisialisasi local store dengan seed data HAI Mr B.id
function loadLocalStore() {
  try {
    const raw = localStorage.getItem(STORE_KEY)
    if (raw) {
      const parsed = JSON.parse(raw)
      if (parsed && Array.isArray(parsed.categories) && parsed.categories.length) {
        if (!parsed.pages || !parsed.pages.length) {
          parsed.pages = JSON.parse(JSON.stringify(defaultPages))
        }
        if (!Array.isArray(parsed.articles)) parsed.articles = []
        if (!Array.isArray(parsed.videos)) parsed.videos = JSON.parse(JSON.stringify(seedData.videos || []))
        if (!Array.isArray(parsed.editorial_team)) parsed.editorial_team = JSON.parse(JSON.stringify(seedData.editorial_team || []))
        if (!Array.isArray(parsed.ads)) parsed.ads = JSON.parse(JSON.stringify(seedData.ads || []))
        if (!Array.isArray(parsed.users)) parsed.users = JSON.parse(JSON.stringify(seedData.users || []))
        return parsed
      }
    }
  } catch (e) {
    console.warn('Failed to parse local store:', e)
  }
  return createInitialStore()
}

export function saveLocalStore(store) {
  try {
    localStorage.setItem(STORE_KEY, JSON.stringify(store))
  } catch (e) {
    console.warn('Failed to save local store:', e)
  }
}

export function getLocalStore() {
  return loadLocalStore()
}

// Token & Session Management
export function getToken() {
  return localStorage.getItem(TOKEN_KEY) || ''
}

export function setToken(token) {
  if (token) localStorage.setItem(TOKEN_KEY, token)
  else localStorage.removeItem(TOKEN_KEY)
}

export function getSessionExpiresAt() {
  const raw = Number(localStorage.getItem(EXPIRES_KEY) || 0)
  return Number.isFinite(raw) ? raw : 0
}

export function setSessionExpiresAt(expiresAtMs) {
  if (expiresAtMs) localStorage.setItem(EXPIRES_KEY, String(expiresAtMs))
  else localStorage.removeItem(EXPIRES_KEY)
}

export function isSessionExpired() {
  const token = getToken()
  if (!token) return true
  const exp = getSessionExpiresAt()
  if (!exp) return true
  return Date.now() >= exp
}

export function clearAuthStorage() {
  setToken('')
  setSessionExpiresAt(0)
  localStorage.removeItem(USER_KEY)
}

function buildDashboardStats(store) {
  const articles = store.articles || []
  const categories = store.categories || []
  const comments = store.comments || []
  const published = articles.filter((a) => (a.status || 'published') === 'published')
  const drafts = articles.filter((a) => a.status && a.status !== 'published')
  const totalViews = articles.reduce((acc, cur) => acc + (Number(cur.views) || 0), 0)
  const pendingComments = comments.filter((c) => !c.is_approved && c.status !== 'approved').length

  const categoryStats = categories
    .map((c) => {
      const catArticles = articles.filter((a) => a.category_slug === c.slug || a.category_id === c.id)
      const catViews = catArticles.reduce((acc, cur) => acc + (Number(cur.views) || 0), 0)
      return {
        id: c.id,
        name: c.name,
        slug: c.slug,
        count: catArticles.length,
        views: catViews,
      }
    })
    .sort((a, b) => b.count - a.count)
    .slice(0, 10)

  const latestArticles = [...articles]
    .sort((a, b) => new Date(b.published_at || 0) - new Date(a.published_at || 0))
    .slice(0, 6)

  const topArticles = [...articles]
    .sort((a, b) => (Number(b.views) || 0) - (Number(a.views) || 0))
    .slice(0, 5)

  return {
    total_articles: articles.length,
    published_articles: published.length,
    draft_articles: drafts.length,
    total_views: totalViews,
    total_categories: categories.length,
    total_users: (store.users || []).length,
    total_videos: (store.videos || []).length,
    total_ads: (store.ads || []).length,
    pending_comments: pendingComments,
    total_comments: comments.length,
    category_stats: categoryStats,
    latest_articles: latestArticles,
    top_articles: topArticles,
    recent_comments: comments.slice(0, 5),
    articles: articles.length,
    views: totalViews,
    comments: comments.length,
    categories: categories.length,
    recent_articles: latestArticles,
  }
}

// Core API Gateway: Supabase first with local store fallback
export const api = {
  async get(path) {
    const supabase = getSupabaseClient()

    // 1. /settings
    if (path === '/settings' || path === '/admin/settings') {
      if (supabase) {
        try {
          const { data, error } = await supabase.from('settings').select('key, value')
          if (!error && data?.length) {
            const map = {}
            data.forEach((r) => (map[r.key] = r.value))
            return { data: map }
          }
        } catch (e) {
          console.warn('[Supabase] Settings fetch fallback:', e)
        }
      }
      const store = getLocalStore()
      return { data: store.settings }
    }

    // 2. /categories or /admin/categories
    if (path === '/categories' || path === '/admin/categories') {
      if (supabase) {
        try {
          const { data, error } = await supabase.from('categories').select('*').order('sort_order', { ascending: true })
          if (!error && data?.length) return { data }
        } catch (e) {
          console.warn('[Supabase] Categories fetch fallback:', e)
        }
      }
      const store = getLocalStore()
      const counts = {}
      ;(store.articles || []).forEach((a) => {
        if ((a.status || 'published') === 'published') {
          counts[a.category_slug] = (counts[a.category_slug] || 0) + 1
          counts[String(a.category_id)] = (counts[String(a.category_id)] || 0) + 1
        }
      })
      const enriched = (store.categories || []).map((c) => ({
        ...c,
        article_count: counts[c.slug] || counts[String(c.id)] || 0,
      }))
      return { data: enriched }
    }

    // 3. /articles query or /admin/articles
    if (path.startsWith('/articles') || path.startsWith('/admin/articles')) {
      const urlObj = new URL(path, 'http://dummy.local')
      const p = urlObj.pathname
      const params = urlObj.searchParams
      const isAdminPath = p.startsWith('/admin')

      // Single article by slug: /articles/:slug
      const singleMatch = p.match(/^\/articles\/([^/]+)$/)
      if (singleMatch && singleMatch[1] !== 'search') {
        const slug = decodeURIComponent(singleMatch[1])
        if (supabase) {
          try {
            const { data, error } = await supabase.from('articles').select('*').eq('slug', slug).single()
            if (!error && data) {
              return {
                data,
                article: data,
                related: [],
                comments: [],
              }
            }
          } catch (e) {
            console.warn('[Supabase] Single article fallback:', e)
          }
        }
        const store = getLocalStore()
        const found = store.articles.find((a) => a.slug === slug || String(a.id) === slug)
        if (!found) throw new Error('Berita tidak ditemukan')

        found.views = (found.views || 0) + 1
        saveLocalStore(store)

        const related = (store.articles || [])
          .filter((a) => (a.category_id === found.category_id || a.category_slug === found.category_slug) && a.id !== found.id)
          .slice(0, 4)

        const comments = (store.comments || []).filter(
          (c) => (c.article_slug === slug || c.article_id === found.id) && c.is_approved
        )

        return {
          data: found,
          article: found,
          related,
          comments,
        }
      }

      // Comments for article: /articles/:slug/comments
      const commentsMatch = p.match(/^\/articles\/([^/]+)\/comments$/)
      if (commentsMatch) {
        const slug = decodeURIComponent(commentsMatch[1])
        if (supabase) {
          try {
            const { data, error } = await supabase
              .from('comments')
              .select('*')
              .eq('article_slug', slug)
              .eq('is_approved', true)
              .order('created_at', { ascending: false })
            if (!error && data) return { data }
          } catch (e) {
            console.warn('[Supabase] Comments fetch fallback:', e)
          }
        }
        const store = getLocalStore()
        const filtered = store.comments.filter((c) => c.article_slug === slug && c.is_approved)
        return { data: filtered }
      }

      // List articles with filters (Supabase public path)
      const catParam = params.get('category')
      const isPopular = params.get('popular') === 'true' || params.get('sort') === 'popular'
      const isBreaking = params.get('breaking') === 'true' || catParam === 'breaking-news'

      if (supabase && !isAdminPath) {
        try {
          let query = supabase.from('articles').select('*').eq('status', 'published')
          if (catParam && catParam !== 'breaking-news' && catParam !== 'berita-baru' && catParam !== 'terbaru' && catParam !== 'berita-populer' && catParam !== 'terpopuler') {
            query = query.eq('category_slug', catParam)
          }
          if (params.get('headline') === 'true') {
            query = query.eq('is_headline', true)
          }
          if (params.get('featured') === 'true') {
            query = query.eq('is_featured', true)
          }
          if (isBreaking) {
            query = query.eq('is_breaking', true)
          }
          if (isPopular) {
            query = query.order('views', { ascending: false })
          } else {
            query = query.order('published_at', { ascending: false })
          }
          const { data, error } = await query
          if (!error && data?.length) {
            const limit = Number(params.get('limit') || 30)
            const page = Math.max(1, Number(params.get('page') || 1))
            const start = (page - 1) * limit
            return {
              data: data.slice(start, start + limit),
              total: data.length,
              page,
              totalPages: Math.max(1, Math.ceil(data.length / limit)),
            }
          }
        } catch (e) {
          console.warn('[Supabase] Articles list fallback:', e)
        }
      }

      // Local store query
      const store = getLocalStore()
      let list = [...(store.articles || [])]

      if (!isAdminPath) {
        list = list.filter((a) => (a.status || 'published') === 'published')
      } else if (params.get('status') && params.get('status') !== 'all') {
        list = list.filter((a) => a.status === params.get('status'))
      }

      if (catParam) {
        const cSlug = catParam.toLowerCase()
        if (cSlug === 'breaking-news') {
          const breakingList = list.filter((a) => a.is_breaking)
          list = breakingList.length ? breakingList : list.filter((a) => a.is_featured)
        } else if (cSlug === 'berita-foto' || cSlug === 'foto') {
          list = list.filter((a) => a.category_slug === 'berita-foto' || a.category_slug === 'foto')
        } else if (cSlug === 'berita-video' || cSlug === 'video') {
          list = list.filter((a) => a.category_slug === 'berita-video' || a.category_slug === 'video')
        } else if (cSlug !== 'berita-baru' && cSlug !== 'terbaru' && cSlug !== 'berita-populer' && cSlug !== 'terpopuler') {
          list = list.filter((a) => a.category_slug === cSlug || String(a.category_id) === cSlug)
        }
      }

      if (params.get('q')) {
        const q = params.get('q').toLowerCase()
        list = list.filter(
          (a) =>
            a.title?.toLowerCase().includes(q) ||
            a.excerpt?.toLowerCase().includes(q) ||
            a.content?.toLowerCase().includes(q) ||
            (Array.isArray(a.tags) ? a.tags.join(',').toLowerCase().includes(q) : String(a.tags || '').toLowerCase().includes(q))
        )
      }
      if (params.get('headline') === 'true') {
        list = list.filter((a) => a.is_headline)
      }
      if (params.get('featured') === 'true') {
        list = list.filter((a) => a.is_featured)
      }
      if (params.get('breaking') === 'true' && catParam !== 'breaking-news') {
        const breakingList = list.filter((a) => a.is_breaking)
        list = breakingList.length ? breakingList : list
      }

      if (isPopular || catParam === 'berita-populer' || catParam === 'terpopuler') {
        list.sort((a, b) => (Number(b.views) || 0) - (Number(a.views) || 0))
      } else {
        list.sort((a, b) => new Date(b.published_at || 0) - new Date(a.published_at || 0))
      }

      const total = list.length
      const limitParam = params.get('limit')
      const page = Math.max(1, Number(params.get('page') || 1))
      const limit = limitParam ? Math.max(1, Number(limitParam)) : total || 30
      const totalPages = Math.max(1, Math.ceil(total / limit))
      const start = (page - 1) * limit
      const paged = list.slice(start, start + limit)

      return {
        data: paged,
        total,
        page,
        totalPages,
      }
    }

    // 4. /videos or /admin/videos
    if (path.startsWith('/videos') || path.startsWith('/admin/videos')) {
      if (supabase) {
        try {
          const { data, error } = await supabase.from('videos').select('*').order('created_at', { ascending: false })
          if (!error && data?.length) return { data }
        } catch (e) {
          console.warn('[Supabase] Videos fetch fallback:', e)
        }
      }
      const store = getLocalStore()
      return { data: store.videos }
    }

    // 5. /ads or /admin/ads
    if (path.startsWith('/ads') || path.startsWith('/admin/ads')) {
      if (supabase) {
        try {
          const { data, error } = await supabase.from('ads').select('*').order('id', { ascending: true })
          if (!error && data?.length) return { data }
        } catch (e) {
          console.warn('[Supabase] Ads fetch fallback:', e)
        }
      }
      const store = getLocalStore()
      return { data: store.ads }
    }

    // 6. /editorial or /admin/editorial or /redaksi or /admin/redaksi
    if (
      path.startsWith('/editorial') ||
      path.startsWith('/admin/editorial') ||
      path.startsWith('/redaksi') ||
      path.startsWith('/admin/redaksi')
    ) {
      if (supabase) {
        try {
          const { data, error } = await supabase.from('editorial_team').select('*').order('sort_order', { ascending: true })
          if (!error && data?.length) return { data }
        } catch (e) {
          console.warn('[Supabase] Editorial fetch fallback:', e)
        }
      }
      const store = getLocalStore()
      const sorted = [...(store.editorial_team || [])].sort((a, b) => (a.sort_order || 999) - (b.sort_order || 999))
      return { data: sorted }
    }

    // 6b. /pages or /admin/pages
    if (path.startsWith('/pages') || path.startsWith('/admin/pages')) {
      const store = getLocalStore()
      store.pages = store.pages || JSON.parse(JSON.stringify(defaultPages))
      const match = path.match(/^\/(?:admin\/)?pages\/([a-zA-Z0-9_-]+)$/)
      if (match) {
        const p = store.pages.find((pg) => pg.slug === match[1])
        return { data: p || null }
      }
      return { data: store.pages }
    }

    // 7. /admin/comments
    if (path.startsWith('/admin/comments')) {
      const store = getLocalStore()
      let commentsList = []
      if (supabase) {
        try {
          const { data, error } = await supabase.from('comments').select('*').order('created_at', { ascending: false })
          if (!error && data?.length) commentsList = data
        } catch (e) {
          console.warn('[Supabase] Admin comments fallback:', e)
        }
      }
      if (!commentsList.length) {
        commentsList = store.comments || []
      }

      const enriched = commentsList.map((cm) => {
        let art = null
        if (cm.article_slug) {
          art = store.articles.find((a) => a.slug === cm.article_slug)
        }
        if (!art && cm.article_id) {
          art = store.articles.find((a) => String(a.id) === String(cm.article_id))
        }
        return {
          ...cm,
          article_title: cm.article_title || art?.title || (cm.article_id ? `Artikel #${cm.article_id}` : 'Artikel Redaksi'),
          article_slug: cm.article_slug || art?.slug || '',
          article_thumbnail: cm.article_thumbnail || art?.thumbnail || '',
          article_category: cm.article_category || art?.category_name || '',
          comment: cm.comment || cm.content || '',
        }
      })
      return { data: enriched }
    }

    // 8. /admin/users
    if (path.startsWith('/admin/users')) {
      if (supabase) {
        try {
          const { data, error } = await supabase.from('admin_users').select('id, name, email, role, status, avatar, bio, last_login')
          if (!error && data?.length) return { data }
        } catch (e) {
          console.warn('[Supabase] Admin users fallback:', e)
        }
      }
      const store = getLocalStore()
      return { data: store.users }
    }

    // 9. /admin/dashboard or /admin/stats
    if (path.startsWith('/admin/dashboard') || path.startsWith('/admin/stats')) {
      const store = getLocalStore()
      const dashboardData = buildDashboardStats(store)
      if (path.startsWith('/admin/dashboard')) {
        return dashboardData
      }
      return { data: dashboardData }
    }

    return { data: null }
  },

  async post(path, body) {
    const supabase = getSupabaseClient()
    const store = getLocalStore()

    // 1. Auth Login: /auth/login
    if (path === '/auth/login') {
      const ident = (body?.username || body?.email || '').trim().toLowerCase()
      const password = body?.password || ''
      if (!ident || !password) {
        throw new Error('Username/email dan kata sandi wajib diisi')
      }

      const user = store.users.find((u) => {
        const uEmail = (u.email || '').toLowerCase()
        const uName = (u.name || '').toLowerCase()
        return (
          uEmail === ident ||
          uName === ident ||
          (ident === 'admin' && (u.role === 'Administrator' || uEmail.startsWith('haimrb') || uEmail.startsWith('admin'))) ||
          (ident === 'admin@haimrb.id' && u.role === 'Administrator') ||
          (ident === 'editor' && (u.role === 'Editor' || uEmail.startsWith('redaksi'))) ||
          (ident === 'reporter' && (u.role === 'Reporter' || uEmail.startsWith('reporter')))
        )
      })

      if (!user) {
        throw new Error('Kredensial tidak valid: Akun tidak ditemukan')
      }

      const isDefault = password === 'admin123'
      const isCustomMatch = user.plain_password && user.plain_password === password
      if (!isDefault && !isCustomMatch) {
        throw new Error('Kredensial tidak valid: Kata sandi salah')
      }

      user.last_login = new Date().toISOString()
      saveLocalStore(store)

      const token = 'haimrb_' + Math.random().toString(36).substring(2) + Date.now().toString(36)
      return {
        token,
        expires_in: 20 * 60,
        user: {
          id: user.id,
          name: user.name,
          email: user.email,
          role: user.role,
          avatar: user.avatar,
        },
      }
    }

    // 2. Submit Comments: /articles/:slug/comments
    const commentsMatch = path.match(/^\/articles\/([^/]+)\/comments$/)
    if (commentsMatch) {
      const slug = decodeURIComponent(commentsMatch[1])
      const article = store.articles.find((a) => a.slug === slug)
      const nextId = (store.next_ids.comments = (store.next_ids.comments || 0) + 1)
      const commentText = body.comment || body.content || ''
      const newComment = {
        id: nextId,
        article_id: article ? article.id : (body.article_id || 1),
        article_slug: slug,
        article_title: article ? article.title : (body.article_title || 'Artikel Terkait'),
        article_category: article ? article.category_name : '',
        article_thumbnail: article ? article.thumbnail : '',
        name: body.name || 'Pembaca',
        email: body.email || '',
        comment: commentText,
        content: commentText,
        status: 'approved',
        is_approved: true,
        created_at: new Date().toISOString(),
      }
      store.comments.unshift(newComment)
      saveLocalStore(store)

      if (supabase) {
        try {
          await supabase.from('comments').insert([newComment])
        } catch (e) {
          console.warn('[Supabase] Comment insert failed:', e)
        }
      }
      return { data: newComment, message: 'Komentar berhasil dikirim' }
    }

    // 3. Admin Articles: /admin/articles
    if (path === '/admin/articles') {
      const nextId = (store.next_ids.articles = (store.next_ids.articles || 0) + 1)
      const selectedCat = store.categories.find((c) => c.id === Number(body.category_id)) || {}
      const slug =
        body.slug ||
        (body.title || '')
          .toLowerCase()
          .replace(/[^a-z0-9]+/g, '-')
          .replace(/(^-|-$)/g, '') +
          '-' +
          Date.now()
      const newArticle = {
        id: nextId,
        title: body.title,
        slug,
        excerpt: body.excerpt || '',
        content: body.content || '',
        thumbnail: body.thumbnail || '/images/logo-haimrb.jpg',
        caption: body.caption || '',
        category_id: body.category_id || selectedCat.id || 1,
        category_name: body.category_name || selectedCat.name || 'Daerah',
        category_slug: body.category_slug || selectedCat.slug || 'daerah',
        author_name: body.author_name || 'Redaksi HAI Mr B.id',
        author_role: body.author_role || 'Redaksi',
        status: body.status || 'published',
        is_headline: Boolean(body.is_headline || body.is_featured),
        is_featured: Boolean(body.is_featured),
        is_popular: Boolean(body.is_popular),
        is_breaking: Boolean(body.is_breaking),
        views: 0,
        read_time: body.read_time || '3 mnt',
        tags: Array.isArray(body.tags)
          ? body.tags
          : typeof body.tags === 'string'
          ? body.tags.split(',').map((t) => t.trim()).filter(Boolean)
          : [],
        published_at: new Date().toISOString(),
        created_at: new Date().toISOString(),
        updated_at: new Date().toISOString(),
      }
      store.articles.unshift(newArticle)
      saveLocalStore(store)

      if (supabase) {
        try {
          await supabase.from('articles').insert([newArticle])
        } catch (e) {
          console.warn('[Supabase] Article insert failed:', e)
        }
      }
      return { data: newArticle, article: newArticle, message: 'Berita berhasil diterbitkan' }
    }

    // 4. Admin Categories: /admin/categories
    if (path === '/admin/categories') {
      const nextId = (store.next_ids.categories = (store.next_ids.categories || 0) + 1)
      const slug =
        body.slug ||
        (body.name || '')
          .toLowerCase()
          .replace(/[^a-z0-9]+/g, '-')
          .replace(/(^-|-$)/g, '')
      const newCat = {
        id: nextId,
        name: body.name,
        slug,
        description: body.description || '',
        color: body.color || '#0A2463',
        icon: body.icon || 'newspaper',
        sort_order: body.sort_order || store.categories.length + 1,
      }
      store.categories.push(newCat)
      saveLocalStore(store)

      if (supabase) {
        try {
          await supabase.from('categories').insert([newCat])
        } catch (e) {
          console.warn('[Supabase] Category insert failed:', e)
        }
      }
      return { data: newCat, message: 'Kategori berhasil ditambahkan' }
    }

    // 5. Admin Videos: /admin/videos
    if (path === '/admin/videos') {
      const nextId = (store.next_ids.videos = (store.next_ids.videos || 0) + 1)
      const ytId = extractYoutubeId(body.youtube_id || body.youtube_url)
      const newVideo = {
        id: nextId,
        title: body.title,
        slug: body.slug || 'video-' + nextId,
        video_url: body.video_url || '',
        youtube_url: body.youtube_url || '',
        youtube_id: ytId,
        duration: body.duration || '05:00',
        thumbnail: body.thumbnail || (ytId ? '' : '/images/logo-haimrb.jpg'),
        caption: body.caption || '',
        category_name: body.category_name || 'Berita Video',
        is_active: body.is_active !== undefined ? Boolean(body.is_active) : true,
        is_official_bumper: Boolean(body.is_official_bumper),
        views: 0,
        created_at: new Date().toISOString(),
      }
      store.videos.unshift(newVideo)
      saveLocalStore(store)
      if (supabase) {
        try {
          await supabase.from('videos').insert([newVideo])
        } catch (e) {}
      }
      return { data: newVideo, message: 'Video berhasil ditambahkan' }
    }

    // 6. Admin Ads: /admin/ads
    if (path === '/admin/ads') {
      const nextId = (store.next_ids.ads = (store.next_ids.ads || 0) + 1)
      const newAd = {
        id: nextId,
        title: body.title,
        position: body.position || 'home_middle',
        type: body.type || 'banner',
        image: body.image || body.image_url || '',
        image_url: body.image_url || body.image || '',
        target_url: body.target_url || '',
        description: body.description || '',
        html_code: body.html_code || '',
        is_active: body.is_active !== undefined ? Boolean(body.is_active) : true,
        created_at: new Date().toISOString(),
      }
      store.ads.push(newAd)
      saveLocalStore(store)
      if (supabase) {
        try {
          await supabase.from('ads').insert([newAd])
        } catch (e) {}
      }
      return { data: newAd, message: 'Iklan berhasil ditambahkan' }
    }

    // 7. Admin Editorial: /admin/editorial or /admin/redaksi
    if (path === '/admin/editorial' || path === '/admin/redaksi') {
      const nextId = (store.next_ids.editorial_team = (store.next_ids.editorial_team || 0) + 1)
      const newMember = {
        id: nextId,
        name: body.name,
        position: body.position || body.role || 'Redaktur',
        role: body.position || body.role || 'Redaktur',
        division: body.division || 'Dewan Redaktur',
        description: body.description || body.bio || '',
        email: body.email || '',
        phone: body.phone || '',
        avatar: body.avatar || '',
        sort_order: Number(body.sort_order) || store.editorial_team.length + 1,
        status: body.status || 'active',
        created_at: new Date().toISOString(),
      }
      store.editorial_team.push(newMember)
      saveLocalStore(store)
      if (supabase) {
        try {
          await supabase.from('editorial_team').insert([newMember])
        } catch (e) {}
      }
      return { data: newMember, message: 'Anggota redaksi berhasil ditambahkan' }
    }

    // 8. Admin Users: /admin/users
    if (path === '/admin/users') {
      const nextId = (store.next_ids.users = (store.next_ids.users || 0) + 1)
      const newUser = {
        id: nextId,
        name: body.name,
        email: body.email,
        role: body.role || 'Reporter',
        status: body.status || 'active',
        bio: body.bio || '',
        avatar: body.avatar || '/images/logo-haimrb.jpg',
        plain_password: body.password || 'admin123',
        created_at: new Date().toISOString(),
      }
      store.users.push(newUser)
      saveLocalStore(store)
      return { data: newUser, message: 'Pengguna berhasil ditambahkan' }
    }

    // 9. Admin Upload: /admin/upload
    if (path === '/admin/upload') {
      const rawFile = body instanceof FormData ? body.get('file') : null
      if (!rawFile) throw new Error('File tidak ditemukan')

      let svgResult = null
      try {
        svgResult = await convertImageFileToSvg(rawFile)
      } catch (err) {
        console.warn('Gagal konversi ke SVG, memakai file asli:', err)
      }

      const fileToUpload = svgResult?.file || rawFile
      const fallbackUrl = svgResult?.dataUrl

      if (supabase) {
        try {
          const fileName = `${Date.now()}_${Math.random().toString(36).slice(2)}.svg`
          const { error: uploadError } = await supabase.storage
            .from('haimrb-uploads')
            .upload(fileName, fileToUpload, {
              contentType: 'image/svg+xml',
              upsert: true,
            })
          if (!uploadError) {
            const { data } = supabase.storage.from('haimrb-uploads').getPublicUrl(fileName)
            if (data?.publicUrl) {
              return { url: data.publicUrl }
            }
          }
        } catch (e) {
          console.warn('[Supabase] Storage upload fallback to SVG data url:', e)
        }
      }

      if (fallbackUrl) {
        return { url: fallbackUrl }
      }

      return new Promise((resolve, reject) => {
        const reader = new FileReader()
        reader.onload = () => resolve({ url: reader.result })
        reader.onerror = () => reject(new Error('Gagal membaca file gambar'))
        reader.readAsDataURL(fileToUpload)
      })
    }

    // 10. Admin Pages Create: /admin/pages
    if (path === '/admin/pages') {
      store.pages = store.pages || JSON.parse(JSON.stringify(defaultPages))
      const slug = body.slug || (body.title || 'halaman-baru').toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/(^-|-$)/g, '')
      const newPage = {
        id: Date.now(),
        slug,
        title: body.title || 'Halaman Baru',
        short_title: body.short_title || body.title || 'Halaman',
        subtitle: body.subtitle || '',
        summary: body.summary || '',
        content: body.content || '',
        status: body.status || 'published',
        created_at: new Date().toISOString(),
        updated_at: new Date().toISOString(),
        ...body,
      }
      store.pages.push(newPage)
      saveLocalStore(store)
      return { data: newPage, message: 'Halaman statis berhasil ditambahkan' }
    }

    return { data: null }
  },

  async put(path, body) {
    const supabase = getSupabaseClient()
    const store = getLocalStore()

    // 1. Update Account: /auth/account
    if (path === '/auth/account') {
      const user = store.users[0]
      if (!user) throw new Error('Pengguna tidak ditemukan')

      if (body.new_password) {
        const curPass = body.current_password
        const isDefault = curPass === 'admin123'
        const isCustomMatch = user.plain_password && user.plain_password === curPass
        if (!isDefault && !isCustomMatch) {
          throw new Error('Kata sandi saat ini tidak sesuai')
        }
        user.plain_password = body.new_password
      }

      if (body.name) user.name = body.name
      if (body.email) user.email = body.email.trim().toLowerCase()
      if (body.avatar) user.avatar = body.avatar
      if (body.bio !== undefined) user.bio = body.bio
      user.updated_at = new Date().toISOString()

      saveLocalStore(store)

      const token = 'haimrb_' + Math.random().toString(36).substring(2) + Date.now().toString(36)
      return {
        message: 'Akun berhasil diperbarui',
        token,
        expires_in: 20 * 60,
        user: {
          id: user.id,
          name: user.name,
          email: user.email,
          role: user.role,
          avatar: user.avatar,
        },
      }
    }

    // 2. Update Settings: /admin/settings
    if (path === '/admin/settings') {
      Object.assign(store.settings, body)
      saveLocalStore(store)

      if (supabase) {
        try {
          const rows = Object.entries(body).map(([key, value]) => ({ key, value: String(value) }))
          await supabase.from('settings').upsert(rows)
        } catch (e) {}
      }
      return { data: store.settings, message: 'Pengaturan berhasil disimpan' }
    }

    // 3. Update Articles: /admin/articles/:id
    const artMatch = path.match(/^\/admin\/articles\/(\d+)$/)
    if (artMatch) {
      const id = Number(artMatch[1])
      const idx = store.articles.findIndex((a) => a.id === id)
      if (idx === -1) throw new Error('Berita tidak ditemukan')
      const selectedCat = store.categories.find((c) => c.id === Number(body.category_id)) || {}
      store.articles[idx] = {
        ...store.articles[idx],
        ...body,
        category_name: body.category_name || selectedCat.name || store.articles[idx].category_name,
        category_slug: body.category_slug || selectedCat.slug || store.articles[idx].category_slug,
        is_breaking: body.is_breaking !== undefined ? Boolean(body.is_breaking) : store.articles[idx].is_breaking,
        tags: Array.isArray(body.tags)
          ? body.tags
          : typeof body.tags === 'string'
          ? body.tags.split(',').map((t) => t.trim()).filter(Boolean)
          : store.articles[idx].tags,
        updated_at: new Date().toISOString(),
      }
      saveLocalStore(store)

      if (supabase) {
        try {
          await supabase.from('articles').update(body).eq('id', id)
        } catch (e) {}
      }
      return { data: store.articles[idx], article: store.articles[idx], message: 'Berita berhasil diperbarui' }
    }

    // 4. Update Categories: /admin/categories/:id
    const catMatch = path.match(/^\/admin\/categories\/(\d+)$/)
    if (catMatch) {
      const id = Number(catMatch[1])
      const idx = store.categories.findIndex((c) => c.id === id)
      if (idx === -1) throw new Error('Kategori tidak ditemukan')
      store.categories[idx] = { ...store.categories[idx], ...body }
      saveLocalStore(store)

      if (supabase) {
        try {
          await supabase.from('categories').update(body).eq('id', id)
        } catch (e) {}
      }
      return { data: store.categories[idx], message: 'Kategori berhasil diperbarui' }
    }

    // 5. Update Videos: /admin/videos/:id
    const vidMatch = path.match(/^\/admin\/videos\/(\d+)$/)
    if (vidMatch) {
      const id = Number(vidMatch[1])
      const idx = store.videos.findIndex((v) => v.id === id)
      if (idx === -1) throw new Error('Video tidak ditemukan')
      const ytId = body.youtube_url !== undefined ? extractYoutubeId(body.youtube_url) : store.videos[idx].youtube_id
      store.videos[idx] = {
        ...store.videos[idx],
        ...body,
        youtube_id: ytId || body.youtube_id || '',
      }
      saveLocalStore(store)
      if (supabase) {
        try {
          await supabase.from('videos').update(body).eq('id', id)
        } catch (e) {}
      }
      return { data: store.videos[idx], message: 'Video berhasil diperbarui' }
    }

    // 6. Update Ads: /admin/ads/:id
    const adMatch = path.match(/^\/admin\/ads\/(\d+)$/)
    if (adMatch) {
      const id = Number(adMatch[1])
      const idx = store.ads.findIndex((a) => a.id === id)
      if (idx === -1) throw new Error('Iklan tidak ditemukan')
      store.ads[idx] = {
        ...store.ads[idx],
        ...body,
        image: body.image || body.image_url || store.ads[idx].image,
      }
      saveLocalStore(store)
      if (supabase) {
        try {
          await supabase.from('ads').update(body).eq('id', id)
        } catch (e) {}
      }
      return { data: store.ads[idx], message: 'Iklan berhasil diperbarui' }
    }

    // 7. Update Editorial: /admin/editorial/:id or /admin/redaksi/:id
    const editMatch = path.match(/^\/admin\/(?:editorial|redaksi)\/(\d+)$/)
    if (editMatch) {
      const id = Number(editMatch[1])
      const idx = store.editorial_team.findIndex((e) => e.id === id)
      if (idx === -1) throw new Error('Anggota redaksi tidak ditemukan')
      store.editorial_team[idx] = {
        ...store.editorial_team[idx],
        ...body,
        role: body.position || body.role || store.editorial_team[idx].role,
      }
      saveLocalStore(store)
      if (supabase) {
        try {
          await supabase.from('editorial_team').update(body).eq('id', id)
        } catch (e) {}
      }
      return { data: store.editorial_team[idx], message: 'Anggota redaksi diperbarui' }
    }

    // 7b. Update Users: /admin/users/:id
    const userMatch = path.match(/^\/admin\/users\/(\d+)$/)
    if (userMatch) {
      const id = Number(userMatch[1])
      const idx = store.users.findIndex((u) => u.id === id)
      if (idx === -1) throw new Error('Pengguna tidak ditemukan')
      const updated = {
        ...store.users[idx],
        name: body.name ?? store.users[idx].name,
        email: body.email ?? store.users[idx].email,
        role: body.role ?? store.users[idx].role,
        status: body.status ?? store.users[idx].status,
        bio: body.bio ?? store.users[idx].bio,
        updated_at: new Date().toISOString(),
      }
      if (body.password) updated.plain_password = body.password
      store.users[idx] = updated
      saveLocalStore(store)
      return { data: store.users[idx], message: 'Pengguna diperbarui' }
    }

    // 7c. Update Pages: /admin/pages/:slug
    const pageMatch = path.match(/^\/admin\/pages\/([a-zA-Z0-9_-]+)$/)
    if (pageMatch) {
      const slug = pageMatch[1]
      store.pages = store.pages || JSON.parse(JSON.stringify(defaultPages))
      const idx = store.pages.findIndex((p) => p.slug === slug)
      if (idx !== -1) {
        store.pages[idx] = { ...store.pages[idx], ...body, updated_at: new Date().toISOString() }
      } else {
        store.pages.push({ ...body, slug, updated_at: new Date().toISOString() })
      }
      saveLocalStore(store)
      return { data: store.pages.find((p) => p.slug === slug), message: 'Halaman statis berhasil diperbarui' }
    }

    // 8. Update Comments (Approve/Reject): /admin/comments/:id or /admin/comments/:id/status
    const comMatch = path.match(/^\/admin\/comments\/(\d+)(?:\/status)?$/)
    if (comMatch) {
      const id = Number(comMatch[1])
      const idx = store.comments.findIndex((c) => c.id === id)
      if (idx === -1) throw new Error('Komentar tidak ditemukan')
      const newStatus = body.status || store.comments[idx].status || 'approved'
      store.comments[idx] = {
        ...store.comments[idx],
        ...body,
        status: newStatus,
        is_approved: newStatus === 'approved',
      }
      saveLocalStore(store)
      if (supabase) {
        try {
          await supabase
            .from('comments')
            .update({ status: newStatus, is_approved: newStatus === 'approved' })
            .eq('id', id)
        } catch (e) {}
      }
      return { data: store.comments[idx], message: 'Status komentar diperbarui' }
    }

    return { data: null }
  },

  async del(path) {
    const supabase = getSupabaseClient()
    const store = getLocalStore()

    // 1. Delete Articles: /admin/articles/:id
    const artMatch = path.match(/^\/admin\/articles\/(\d+)$/)
    if (artMatch) {
      const id = Number(artMatch[1])
      store.articles = store.articles.filter((a) => a.id !== id)
      saveLocalStore(store)
      if (supabase) {
        try {
          await supabase.from('articles').delete().eq('id', id)
        } catch (e) {}
      }
      return { message: 'Berita berhasil dihapus' }
    }

    // 2. Delete Categories: /admin/categories/:id
    const catMatch = path.match(/^\/admin\/categories\/(\d+)$/)
    if (catMatch) {
      const id = Number(catMatch[1])
      store.categories = store.categories.filter((c) => c.id !== id)
      saveLocalStore(store)
      if (supabase) {
        try {
          await supabase.from('categories').delete().eq('id', id)
        } catch (e) {}
      }
      return { message: 'Kategori berhasil dihapus' }
    }

    // 3. Delete Videos: /admin/videos/:id
    const vidMatch = path.match(/^\/admin\/videos\/(\d+)$/)
    if (vidMatch) {
      const id = Number(vidMatch[1])
      store.videos = store.videos.filter((v) => v.id !== id)
      saveLocalStore(store)
      if (supabase) {
        try {
          await supabase.from('videos').delete().eq('id', id)
        } catch (e) {}
      }
      return { message: 'Video berhasil dihapus' }
    }

    // 4. Delete Ads: /admin/ads/:id
    const adMatch = path.match(/^\/admin\/ads\/(\d+)$/)
    if (adMatch) {
      const id = Number(adMatch[1])
      store.ads = store.ads.filter((a) => a.id !== id)
      saveLocalStore(store)
      if (supabase) {
        try {
          await supabase.from('ads').delete().eq('id', id)
        } catch (e) {}
      }
      return { message: 'Iklan berhasil dihapus' }
    }

    // 5. Delete Editorial: /admin/editorial/:id or /admin/redaksi/:id
    const editMatch = path.match(/^\/admin\/(?:editorial|redaksi)\/(\d+)$/)
    if (editMatch) {
      const id = Number(editMatch[1])
      store.editorial_team = store.editorial_team.filter((e) => e.id !== id)
      saveLocalStore(store)
      if (supabase) {
        try {
          await supabase.from('editorial_team').delete().eq('id', id)
        } catch (e) {}
      }
      return { message: 'Anggota redaksi dihapus' }
    }

    // 6. Delete Users: /admin/users/:id
    const userMatch = path.match(/^\/admin\/users\/(\d+)$/)
    if (userMatch) {
      const id = Number(userMatch[1])
      store.users = store.users.filter((u) => u.id !== id)
      saveLocalStore(store)
      return { message: 'Pengguna dihapus' }
    }

    // 7. Delete Comments: /admin/comments/:id
    const comMatch = path.match(/^\/admin\/comments\/(\d+)$/)
    if (comMatch) {
      const id = Number(comMatch[1])
      store.comments = store.comments.filter((c) => c.id !== id)
      saveLocalStore(store)
      if (supabase) {
        try {
          await supabase.from('comments').delete().eq('id', id)
        } catch (e) {}
      }
      return { message: 'Komentar berhasil dihapus' }
    }

    // 8. Delete Pages: /admin/pages/:slug
    const pageMatch = path.match(/^\/admin\/pages\/([a-zA-Z0-9_-]+)$/)
    if (pageMatch) {
      const slug = pageMatch[1]
      store.pages = store.pages || JSON.parse(JSON.stringify(defaultPages))
      store.pages = store.pages.filter((p) => p.slug !== slug)
      saveLocalStore(store)
      return { message: 'Halaman berhasil dihapus' }
    }

    return { message: 'Operasi selesai' }
  },

  upload(file) {
    const fd = new FormData()
    fd.append('file', file)
    return this.post('/admin/upload', fd)
  },
}

// Image & Media Resolver with runtime subfolder support (XAMPP & root domain)
export function resolveImg(src) {
  const cleanBase = getRuntimeBase()

  if (!src) {
    return cleanBase + 'images/logo-haimrb.jpg'
  }
  if (src.startsWith('http://') || src.startsWith('https://') || src.startsWith('data:')) {
    return src
  }
  const cleanSrc = src.startsWith('/') ? src.slice(1) : src
  return cleanBase + cleanSrc
}

export function formatDateID(dateStr, withTime = false) {
  if (!dateStr) return ''
  const d = new Date(dateStr)
  if (Number.isNaN(d.getTime())) return dateStr
  const opts = {
    weekday: 'long',
    day: 'numeric',
    month: 'long',
    year: 'numeric',
  }
  if (withTime) {
    opts.hour = '2-digit'
    opts.minute = '2-digit'
  }
  const formatted = new Intl.DateTimeFormat('id-ID', opts).format(d)
  return withTime ? `${formatted} WIB` : formatted
}

export function timeAgoID(dateStr) {
  if (!dateStr) return ''
  const d = new Date(dateStr)
  const diff = Math.floor((Date.now() - d.getTime()) / 1000)
  if (diff < 60) return 'Baru saja'
  if (diff < 3600) return `${Math.floor(diff / 60)} menit lalu`
  if (diff < 86400) return `${Math.floor(diff / 3600)} jam lalu`
  if (diff < 604800) return `${Math.floor(diff / 86400)} hari lalu`
  return new Intl.DateTimeFormat('id-ID', { day: 'numeric', month: 'short', year: 'numeric' }).format(d)
}

export function formatNumber(n) {
  return new Intl.NumberFormat('id-ID').format(Number(n || 0))
}
