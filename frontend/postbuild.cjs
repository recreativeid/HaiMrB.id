const fs = require('fs')
const path = require('path')

const distDir = path.join(__dirname, 'dist')
const rootDir = path.join(__dirname, '..')
const docsDir = path.join(rootDir, 'docs')
const indexHtmlPath = path.join(distDir, 'index.html')

if (!fs.existsSync(indexHtmlPath)) {
  console.error('dist/index.html not found!')
  process.exit(1)
}

// Inject XAMPP subfolder compatibility in built dist/index.html when served under /HAI Mr B.id/
let html = fs.readFileSync(indexHtmlPath, 'utf8')
const assetTagRegex = /(<script type="module"[^>]+src=")(\/assets\/[^"]+)("[^>]*><\/script>\s*<link rel="stylesheet"[^>]+href=")(\/assets\/[^"]+)("[^>]*>)/i
const match = html.match(assetTagRegex)
if (match) {
  const jsAsset = match[2]
  const cssAsset = match[4]
  const loaderSnippet = `<script>
    (function () {
      var h = window.location.hostname || '';
      var p = window.location.pathname || '/';
      var base = '';
      if (/\\.github\\.io$/i.test(h)) {
        var gh = p.match(/^(\\/[^/]+)(?:\\/|$)/);
        if (gh) base = gh[1];
      } else {
        var m = p.match(/^(\\/(?:HAI(?:%20|\\s)Mr(?:%20|\\s)B\\.id|HaiMrB\\.id))(?:\\/|$)/i);
        if (m) base = m[1];
      }
      var icon = document.querySelector('link[rel="icon"]');
      if (icon && base) icon.setAttribute('href', base + '/images/logo-haimrb.jpg');
      var link = document.createElement('link');
      link.rel = 'stylesheet';
      link.crossOrigin = '';
      link.href = base + '${cssAsset}';
      document.head.appendChild(link);
      var s = document.createElement('script');
      s.type = 'module';
      s.crossOrigin = '';
      s.src = base + '${jsAsset}';
      document.head.appendChild(s);
    })();
    </script>`
  html = html.replace(assetTagRegex, loaderSnippet)
  fs.writeFileSync(indexHtmlPath, html, 'utf8')
}

const routes = [
  'admin',
  'admin/login',
  'admin/berita',
  'admin/kategori',
  'admin/video',
  'admin/komentar',
  'admin/iklan',
  'admin/redaksi',
  'admin/halaman',
  'admin/pengguna',
  'admin/akun',
  'admin/pengaturan',
  'kategori',
  'berita',
  'cari',
  'profil',
  'tentang',
  'redaksi',
  'kode-etik',
  'pedoman-media-siber',
  'privacy-policy',
  'kebijakan-privasi',
  'disclaimer',
  'dewan-pers',
  'indeks',
  'tentang-kami',
  'kontak',
]

// 1. Copy to 404.html
fs.copyFileSync(indexHtmlPath, path.join(distDir, '404.html'))

// 2. Create .nojekyll
fs.writeFileSync(path.join(distDir, '.nojekyll'), '', 'utf8')

// 3. Create static directories and index.html for each route
for (const r of routes) {
  const targetDir = path.join(distDir, r)
  if (!fs.existsSync(targetDir)) {
    fs.mkdirSync(targetDir, { recursive: true })
  }
  fs.copyFileSync(indexHtmlPath, path.join(targetDir, 'index.html'))
}

console.log(`[postbuild] Generated static fallbacks for ${routes.length} SPA routes + 404.html + .nojekyll`)

// 4. Generate SEO Sitemaps and Feeds
try {
  require('./scripts/generate-seo.cjs')
} catch (e) {
  console.warn('[postbuild] Warning generating SEO files:', e)
}

// 5. Sync built dist output to workspace root (for XAMPP & cPanel static hosting) and docs/
function copyRecursive(src, dest) {
  if (!fs.existsSync(src)) return
  const stat = fs.statSync(src)
  if (stat.isDirectory()) {
    if (!fs.existsSync(dest)) fs.mkdirSync(dest, { recursive: true })
    for (const entry of fs.readdirSync(src)) {
      copyRecursive(path.join(src, entry), path.join(dest, entry))
    }
  } else {
    fs.copyFileSync(src, dest)
  }
}

try {
  // Clean old hashed assets in root/assets before copying fresh assets
  const rootAssetsDir = path.join(rootDir, 'assets')
  if (fs.existsSync(rootAssetsDir)) {
    fs.rmSync(rootAssetsDir, { recursive: true, force: true })
  }
  copyRecursive(path.join(distDir, 'assets'), rootAssetsDir)
  copyRecursive(path.join(distDir, 'images'), path.join(rootDir, 'images'))
  copyRecursive(path.join(distDir, 'videos'), path.join(rootDir, 'videos'))

  fs.copyFileSync(indexHtmlPath, path.join(rootDir, 'index.html'))
  fs.copyFileSync(path.join(distDir, '404.html'), path.join(rootDir, '404.html'))
  fs.writeFileSync(path.join(rootDir, '.nojekyll'), '', 'utf8')

  for (const r of routes) {
    const rootRouteDir = path.join(rootDir, r)
    if (!fs.existsSync(rootRouteDir)) fs.mkdirSync(rootRouteDir, { recursive: true })
    fs.copyFileSync(indexHtmlPath, path.join(rootRouteDir, 'index.html'))
  }

  if (fs.existsSync(docsDir)) {
    const docsAssetsDir = path.join(docsDir, 'assets')
    if (fs.existsSync(docsAssetsDir)) {
      fs.rmSync(docsAssetsDir, { recursive: true, force: true })
    }
    copyRecursive(path.join(distDir, 'assets'), docsAssetsDir)
    copyRecursive(path.join(distDir, 'images'), path.join(docsDir, 'images'))
    copyRecursive(path.join(distDir, 'videos'), path.join(docsDir, 'videos'))
    fs.copyFileSync(indexHtmlPath, path.join(docsDir, 'index.html'))
    fs.copyFileSync(path.join(distDir, '404.html'), path.join(docsDir, '404.html'))
    fs.writeFileSync(path.join(docsDir, '.nojekyll'), '', 'utf8')
    for (const seoFile of ['robots.txt', 'sitemap.xml', 'news-sitemap.xml', 'rss.xml']) {
      const srcSeo = path.join(distDir, seoFile)
      if (fs.existsSync(srcSeo)) fs.copyFileSync(srcSeo, path.join(docsDir, seoFile))
    }
    for (const r of routes) {
      const docsRouteDir = path.join(docsDir, r)
      if (!fs.existsSync(docsRouteDir)) fs.mkdirSync(docsRouteDir, { recursive: true })
      fs.copyFileSync(indexHtmlPath, path.join(docsRouteDir, 'index.html'))
    }
  }

  console.log('[postbuild] Synced dist/ assets, HTML, images, videos & route fallbacks to workspace root.')
} catch (e) {
  console.warn('[postbuild] Warning syncing to root:', e)
}
