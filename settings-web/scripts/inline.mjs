// 把 Vite 产出的脚本、样式内联进一个 HTML，供 Rust include_str! 编译进可执行文件。
// 不使用任何第三方依赖，也不发起网络请求。
import fs from 'node:fs'
import path from 'node:path'

const dist = path.resolve(import.meta.dirname, '..', 'dist')
const htmlPath = path.join(dist, 'index.html')
let html = fs.readFileSync(htmlPath, 'utf8')

const readAsset = (url) => {
  if (!url.startsWith('/') && !url.startsWith('./')) throw new Error(`unexpected asset url: ${url}`)
  const file = path.join(dist, url.replace(/^\.?\//, ''))
  return fs.readFileSync(file, 'utf8')
}

html = html.replace(/<script([^>]*?)src="([^"]+)"([^>]*)><\/script>/g, (_m, _a, src) => {
  const code = readAsset(src).replace(/<\/script/gi, '<\\/script')
  return `<script type="module">\n${code}\n</script>`
})
html = html.replace(/<link[^>]*?rel="stylesheet"[^>]*?href="([^"]+)"[^>]*>/g, (_m, href) => {
  const css = readAsset(href).replace(/<\/style/gi, '<\\/style')
  return `<style>\n${css}\n</style>`
})
html = html.replace(/<link[^>]*rel="modulepreload"[^>]*>\s*/g, '')
if (/\s(?:src|href)="\/assets\//.test(html)) throw new Error('inline failed: external asset reference remains')
fs.writeFileSync(path.join(dist, 'settings.html'), html)
console.log(`[inline] settings.html ${Buffer.byteLength(html)} bytes`)
