import { resolveImg } from '../api/client'

const BASE_URL = 'https://haimrb.id'
const DEFAULT_TITLE = 'HAI Mr B.id — Media Multiplatform HAI MR B News | Aktual & Terpercaya'
const DEFAULT_DESC = 'HAI Mr B.id (Media Multiplatform HAI MR B News) dikelola oleh PT. Haji Abdullah Iman Cirebon (PT HAI Cirebon) — Portal berita aktual daerah, nasional, seni, budaya, pariwisata, ekonomi, politik, dan hukum.'
const DEFAULT_IMAGE = `${BASE_URL}/images/logo-haimrb.jpg`

function getOrCreateMeta(attrName, attrVal, isProperty = false) {
  const selector = isProperty ? `meta[property="${attrVal}"]` : `meta[${attrName}="${attrVal}"]`
  let el = document.querySelector(selector)
  if (!el) {
    el = document.createElement('meta')
    if (isProperty) el.setAttribute('property', attrVal)
    else el.setAttribute(attrName, attrVal)
    document.head.appendChild(el)
  }
  return el
}

export function setPageSeo({
  title,
  description,
  keywords,
  image,
  url,
  type = 'website',
  article = null,
}) {
  const fullTitle = title ? `${title} — HAI Mr B.id` : DEFAULT_TITLE
  const fullDesc = description || DEFAULT_DESC
  const fullUrl = url ? (url.startsWith('http') ? url : `${BASE_URL}${url}`) : BASE_URL
  const fullImg = image ? (image.startsWith('http') ? image : `${BASE_URL}${resolveImg(image)}`) : DEFAULT_IMAGE

  document.title = fullTitle

  let canonicalEl = document.querySelector('link[rel="canonical"]')
  if (!canonicalEl) {
    canonicalEl = document.createElement('link')
    canonicalEl.setAttribute('rel', 'canonical')
    document.head.appendChild(canonicalEl)
  }
  canonicalEl.setAttribute('href', fullUrl)

  getOrCreateMeta('name', 'description').setAttribute('content', fullDesc)
  if (keywords) {
    getOrCreateMeta('name', 'keywords').setAttribute('content', Array.isArray(keywords) ? keywords.join(', ') : keywords)
  }

  getOrCreateMeta('name', 'og:title', true).setAttribute('content', fullTitle)
  getOrCreateMeta('name', 'og:description', true).setAttribute('content', fullDesc)
  getOrCreateMeta('name', 'og:url', true).setAttribute('content', fullUrl)
  getOrCreateMeta('name', 'og:type', true).setAttribute('content', type)
  getOrCreateMeta('name', 'og:image', true).setAttribute('content', fullImg)

  getOrCreateMeta('name', 'twitter:title').setAttribute('content', fullTitle)
  getOrCreateMeta('name', 'twitter:description').setAttribute('content', fullDesc)
  getOrCreateMeta('name', 'twitter:image').setAttribute('content', fullImg)

  let ldEl = document.getElementById('article-seo-schema')
  if (article) {
    if (!ldEl) {
      ldEl = document.createElement('script')
      ldEl.id = 'article-seo-schema'
      ldEl.type = 'application/ld+json'
      document.head.appendChild(ldEl)
    }

    const schemaObj = {
      '@context': 'https://schema.org',
      '@type': 'NewsArticle',
      mainEntityOfPage: {
        '@type': 'WebPage',
        '@id': fullUrl,
      },
      headline: article.title,
      description: article.excerpt || fullDesc,
      image: [fullImg],
      datePublished: article.published_at || new Date().toISOString(),
      dateModified: article.updated_at || article.published_at || new Date().toISOString(),
      author: {
        '@type': 'Person',
        name: article.author_name || 'Redaksi HAI Mr B.id',
      },
      publisher: {
        '@type': 'NewsMediaOrganization',
        name: 'HAI Mr B.id (PT. Haji Abdullah Iman Cirebon)',
        logo: {
          '@type': 'ImageObject',
          url: `${BASE_URL}/images/logo-haimrb.jpg`,
        },
      },
      articleSection: article.category_name || 'Daerah',
      keywords: Array.isArray(article.tags) ? article.tags.join(', ') : (article.tags || 'berita, cirebon, nasional, hai mr b'),
    }

    ldEl.textContent = JSON.stringify(schemaObj)
  } else if (ldEl) {
    ldEl.remove()
  }
}

export function resetPageSeo() {
  document.title = DEFAULT_TITLE
  const ldEl = document.getElementById('article-seo-schema')
  if (ldEl) ldEl.remove()
}
