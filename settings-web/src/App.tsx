import { useCallback, useEffect, useRef, useState } from 'react'
import { GlassCard, GlassButton, GlassTabs } from '@/components/liquid-glass'
import { Switch } from '@/components/liquid-glass/controls/Switch'
import { GlassInput } from '@/components/liquid-glass/glass-input'
import { GlassSelect } from '@/components/liquid-glass/glass-select'
import { SchemaPageView, searchableText, type SchemaPage, type SchemaNotice } from './schema'

/* ---------------------------------------------------------------- */
/* 与 Rust 宿主交换的数据（字段名和 src/glass_settings.rs 一一对应） */
/* ---------------------------------------------------------------- */

type ThemePref = 'system' | 'light' | 'dark'
type ThemeName = 'cobalt' | 'dark'

interface HotkeyReply {
  id: number
  ok: boolean
}

interface WelcomeSnapshot {
  title: string
  body: string
}

interface RouteSnapshot {
  page: string
  stamp: number
  plugin?: string | null
}

interface Snapshot {
  theme: 'light' | 'dark'
  preference: ThemePref
  show_tray_shortcut: boolean
  island_hotkey_enabled: boolean
  island_hotkey: string
  island_hotkey_error: boolean
  mouse_passthrough_enabled: boolean
  mouse_passthrough_key: string
  mouse_passthrough_choices: string[]
  hidden_busy: boolean
  hidden_error: string | null
  hotkey_reply?: HotkeyReply | null
  pages?: SchemaPage[]
  route?: RouteSnapshot | null
  notice?: SchemaNotice | null
  welcome?: WelcomeSnapshot | null
}

interface Pending {
  show_tray_shortcut?: boolean
  island_hotkey_enabled?: boolean
  island_hotkey?: string
  mouse_passthrough_enabled?: boolean
  mouse_passthrough_key?: string
  preference?: ThemePref
}

const DEMO_SNAPSHOT: Snapshot = {
  theme: 'light',
  preference: 'system',
  show_tray_shortcut: false,
  island_hotkey_enabled: true,
  island_hotkey: 'Ctrl + Shift + F11',
  island_hotkey_error: false,
  mouse_passthrough_enabled: false,
  mouse_passthrough_key: 'Alt',
  mouse_passthrough_choices: ['Alt', 'Ctrl', 'Shift', 'F1', 'F2', 'F3', 'F4', 'F5', 'F6', 'F7', 'F8', 'F9', 'F10', 'F11', 'F12'],
  hidden_busy: false,
  hidden_error: null,
  hotkey_reply: null,
  pages: [],
  notice: null,
  welcome: null,
}

const LIVE = typeof window !== 'undefined' && typeof (window as any).ipc?.postMessage === 'function'

function post(payload: unknown) {
  if (!LIVE) return
  ;(window as any).ipc.postMessage(JSON.stringify(payload))
}

/* ----------------------------- 快捷键 ----------------------------- */

const MOD_ORDER = ['Ctrl', 'Alt', 'Shift'] as const
type ModName = (typeof MOD_ORDER)[number]

function canonicalKeyName(raw: string): string {
  const k = raw.trim()
  if (/^f([1-9]|1[0-2])$/i.test(k)) return k.toUpperCase()
  if (k.length === 1) return k.toUpperCase()
  if (k.toLowerCase() === 'space' || k === ' ') return 'Space'
  return k
}

function formatHotkey(raw: string): string {
  const parts = raw.split('+').map((s) => s.trim()).filter(Boolean)
  const mods: string[] = []
  let key = ''
  for (const p of parts) {
    const l = p.toLowerCase()
    if (l === 'ctrl' || l === 'control') mods.push('Ctrl')
    else if (l === 'alt') mods.push('Alt')
    else if (l === 'shift') mods.push('Shift')
    else key = canonicalKeyName(p)
  }
  const ordered = MOD_ORDER.filter((m) => mods.includes(m))
  return [...ordered, key].filter(Boolean).join(' + ')
}

function keyFromEvent(e: KeyboardEvent): string | null {
  if (/^F([1-9]|1[0-2])$/.test(e.key)) return e.key
  if (/^Key[A-Z]$/.test(e.code)) return e.code.slice(3)
  if (/^Digit[0-9]$/.test(e.code)) return e.code.slice(5)
  if (e.code === 'Space') return 'Space'
  return null
}

/** 与 tide 的 KeyCombination::parse_island 保持同一套规则（Windows）。 */
function validateCombination(mods: ModName[], key: string): string | null {
  if (!key) return null
  if (mods.length === 0) return '至少按住一个修饰键（Ctrl、Alt 或 Shift），再搭配一个主键。'
  if (key === 'F12') return 'F12 留给系统调试，换一个主键吧。'
  if (mods.length === 1 && mods[0] === 'Alt' && key === 'F4') return 'Alt + F4 是 Windows 的关闭快捷键，请换一组。'
  return null
}

/* ------------------------------ 图标 ------------------------------ */

function Icon({ name, size = 17 }: { name: string; size?: number }) {
  const p: Record<string, React.ReactNode> = {
    sliders: <><path d="M4 7h10M18 7h2M4 17h2M10 17h10" /><circle cx="16" cy="7" r="2" /><circle cx="8" cy="17" r="2" /></>,
    drop: <path d="M12 3.5c3.6 4.2 6 7.2 6 10.3a6 6 0 0 1-12 0c0-3.1 2.4-6.1 6-10.3Z" />,
    pin: <><path d="M12 21s6.5-5.6 6.5-11a6.5 6.5 0 1 0-13 0C5.5 15.4 12 21 12 21Z" /><circle cx="12" cy="10" r="2.3" /></>,
    grid: <><rect x="4" y="4" width="6.5" height="6.5" rx="1.6" /><rect x="13.5" y="4" width="6.5" height="6.5" rx="1.6" /><rect x="4" y="13.5" width="6.5" height="6.5" rx="1.6" /><rect x="13.5" y="13.5" width="6.5" height="6.5" rx="1.6" /></>,
    note: <><path d="M9 18V6l10-2v12" /><circle cx="6.5" cy="18" r="2.5" /><circle cx="16.5" cy="16" r="2.5" /></>,
    timer: <><circle cx="12" cy="13" r="7.5" /><path d="M12 9v4l2.6 1.8M9.5 2.8h5M19 7l1.6-1.6" /></>,
    check: <><rect x="4" y="4" width="16" height="16" rx="4.5" /><path d="m8.5 12.2 2.4 2.4 4.6-5" /></>,
    bell: <><path d="M6.2 16.5V11a5.8 5.8 0 0 1 11.6 0v5.5l1.7 2H4.5l1.7-2Z" /><path d="M10 20.2a2.2 2.2 0 0 0 4 0" /></>,
    mail: <><rect x="3.5" y="5.5" width="17" height="13" rx="3.5" /><path d="m4.5 8 7.5 5.2L19.5 8" /></>,
    cal: <><rect x="4" y="5.5" width="16" height="14.5" rx="3.5" /><path d="M4 10h16M8.5 3.5v4M15.5 3.5v4" /></>,
    spark: <><path d="M12 3.5 13.9 9l5.6 1.9-5.6 1.9L12 18.5l-1.9-5.7L4.5 11 10.1 9 12 3.5Z" /></>,
    cloud: <><path d="M7 18.5h10a4 4 0 0 0 .6-7.95A6 6 0 0 0 6.2 9.4 4.6 4.6 0 0 0 7 18.5Z" /><path d="M12 5.5V3M9.5 6 8 4.3" /></>,
    clock: <><circle cx="12" cy="12" r="8.2" /><path d="M12 7.5V12l3 1.9" /></>,
    pulse: <path d="M3 12.5h4l2.2-6 4 12 2.3-6H21" />,
    blue: <><path d="m8 5 6.5 7L8 19M15 5l-2 3.5M15 19l-2-3.5" /></>,
    plug: <><path d="M9 3.5v4M15 3.5v4M6.5 7.5h11v3.2a5.5 5.5 0 0 1-11 0V7.5ZM12 16.2v4.3" /></>,
    info: <><circle cx="12" cy="12" r="8.2" /><path d="M12 11v5M12 7.8v.2" /></>,
    search: <><circle cx="11" cy="11" r="6.2" /><path d="m16 16 4.2 4.2" /></>,
    bolt: <path d="M13 3.5 5.5 13.5h5.3L10.5 20.5 18.5 10h-5.4L13 3.5Z" />,
    back: <><path d="M14.5 6 8.5 12l6 6" /><path d="M8.8 12h10.7" /></>,
    keyboard: <><rect x="3" y="6" width="18" height="12" rx="3" /><path d="M7 10h.01M10.5 10h.01M14 10h.01M17.5 10h.01M8 14h8" /></>,
  }
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.7" strokeLinecap="round" strokeLinejoin="round" aria-hidden>
      {p[name]}
    </svg>
  )
}

/* ------------------------------ 导航 ------------------------------ */

type NavEntry = { id: string; label: string; icon: string; sub: string; keys: string }

const NAV_MAIN: NavEntry[] = [
  { id: 'general', label: '通用', icon: 'sliders', sub: '系统托盘、呼出方式与鼠标穿透', keys: '托盘 隐藏图标 热键 快捷键 鼠标穿透 外观 主题 自动保存 通用' },
  { id: 'appearance', label: '外观', icon: 'drop', sub: '灵动岛的颜色、材质与动效', keys: '外观 颜色 材质 动效' },
  { id: 'position', label: '位置', icon: 'pin', sub: '决定汐屿停靠在屏幕的哪里', keys: '位置 屏幕 停靠' },
  { id: 'pages', label: '页面管理', icon: 'grid', sub: '选择哪些内容出现在岛上', keys: '页面 管理 显示' },
]
const NAV_FEATURES: NavEntry[] = [
  { id: 'music', label: '音乐', icon: 'note', sub: '岛上显示正在播放的音乐', keys: '音乐 歌词 播放' },
  { id: 'focus', label: '专注与健康', icon: 'timer', sub: '番茄钟与休息提醒', keys: '专注 健康 番茄钟 休息 提醒' },
  { id: 'todo', label: '待办与置物', icon: 'check', sub: '待办清单与岛上置物', keys: '待办 清单 置物' },
  { id: 'notify', label: '消息提醒', icon: 'bell', sub: '通知在岛上的呈现方式', keys: '消息 通知 提醒 免打扰' },
  { id: 'mail', label: '邮箱', icon: 'mail', sub: '邮箱账号与提醒', keys: '邮箱 邮件 提醒 账号' },
  { id: 'schedule', label: '日程', icon: 'cal', sub: '日历与日程提醒', keys: '日程 日历 提醒' },
  { id: 'ai', label: 'AI 额度', icon: 'spark', sub: 'AI 服务用量与额度', keys: 'ai 额度 用量' },
  { id: 'weather', label: '天气', icon: 'cloud', sub: '天气与空气质量', keys: '天气 空气 城市' },
  { id: 'time', label: '时光岛', icon: 'clock', sub: '纪念日与时光记录', keys: '时光岛 纪念日 生日 倒数' },
  { id: 'perf', label: '系统性能', icon: 'pulse', sub: 'CPU、内存与网络', keys: '系统 性能 cpu 内存 网络' },
  { id: 'wireless', label: '无线设备', icon: 'blue', sub: '蓝牙与无线设备', keys: '无线 蓝牙 设备 耳机' },
]
const NAV_BOTTOM: NavEntry[] = [
  { id: 'plugins', label: '插件', icon: 'plug', sub: '扩展汐屿的能力', keys: '插件 扩展' },
  { id: 'about', label: '关于', icon: 'info', sub: '版本与致谢', keys: '关于 版本 更新 致谢' },
]
const ALL_NAV = [...NAV_MAIN, ...NAV_FEATURES, ...NAV_BOTTOM]

// 插件的子页面（详情、市场、权限等）都位于同一张“插件”导航下。
// 兼容宿主以 plugins 或 plugin_glass 指定目标，避免旧业务入口落到占位页。
function findSchemaPage(pages: SchemaPage[] | undefined, id: string): SchemaPage | undefined {
  const direct = (pages ?? []).find((page) => page.id === id)
  if (direct || id !== 'plugins') return direct
  return (pages ?? []).find((page) => page.id === 'plugin_glass')
}

const ACCENT = '#ff7057'

// 钴蓝底偏暗，GlassCard 默认会判成深色调玻璃；这里把它按成奶白磨砂。
const FROST_ON_COBALT = {
  dark: {
    tintColor: '#f4f7ff',
    tint: 0.88,
    borderColor: '#ffffff',
    borderAlpha: 0.7,
    outlineColor: '#0b1740',
    outlineAlpha: 0.12,
  },
}

/* ------------------------------ 小工具 ---------------------------- */

let requestSeq = 0
function nextRequestId(): number {
  requestSeq = Math.max(requestSeq + 1, Date.now() % 1_000_000_000)
  return requestSeq
}

function prefConfirmed(s: Snapshot, pref: ThemePref): boolean {
  if (s.preference !== pref) return false
  if (pref === 'system') return true
  return s.theme === pref
}

export default function App() {
  const [rawSnap, setRawSnap] = useState<Snapshot | null>(LIVE ? null : DEMO_SNAPSHOT)
  const rawRef = useRef<Snapshot | null>(rawSnap)
  rawRef.current = rawSnap

  const [pending, setPendingState] = useState<Pending>({})
  const pendingRef = useRef<Pending>({})
  const updatePending = useCallback((fn: (p: Pending) => Pending) => {
    const next = fn(pendingRef.current)
    pendingRef.current = next
    setPendingState(next)
  }, [])

  const [bootTheme, setBootTheme] = useState<ThemeName | null>(null)
  const [activeId, setActiveId] = useState('general')
  const routeStampRef = useRef(0)
  const [query, setQuery] = useState('')
  const [scrolled, setScrolled] = useState(false)
  const [toast, setToast] = useState<string | null>(null)
  const toastTimer = useRef<number | null>(null)
  const showToast = useCallback((text: string) => {
    setToast(text)
    if (toastTimer.current !== null) window.clearTimeout(toastTimer.current)
    toastTimer.current = window.setTimeout(() => {
      setToast(null)
      toastTimer.current = null
    }, 2800)
  }, [])

  // Schema 页的乐观回显：每个请求都带唯一 id，宿主的 notice 确认或拒绝后结束。
  const [schemaOverrides, setSchemaOverridesState] = useState<Record<string, unknown>>({})
  const schemaOverridesRef = useRef<Record<string, unknown>>({})
  const setSchemaOverrides = useCallback((fn: (prev: Record<string, unknown>) => Record<string, unknown>) => {
    const next = fn(schemaOverridesRef.current)
    schemaOverridesRef.current = next
    setSchemaOverridesState(next)
  }, [])
  const schemaRequests = useRef<Record<number, { key: string | null; label: string; previous?: unknown; kind: 'patch' | 'action'; success?: string }>>({})
  const schemaId = useRef(1)
  const [pendingAction, setPendingAction] = useState<string | null>(null)
  const pendingActionRef = useRef<string | null>(null)
  const [pluginRoute, setPluginRoute] = useState<{ id: string; stamp: number } | null>(null)

  // 快捷键编辑器状态
  const [editing, setEditingState] = useState(false)
  const editingRef = useRef(false)
  const setEditing = useCallback((v: boolean) => {
    editingRef.current = v
    setEditingState(v)
  }, [])
  const [draftMods, setDraftMods] = useState<ModName[]>([])
  const draftModsRef = useRef<ModName[]>([])
  const [draftKey, setDraftKey] = useState<string | null>(null)
  const draftKeyRef = useRef<string | null>(null)
  const [hkLocalError, setHkLocalError] = useState<string | null>(null)
  const [pendingApply, setPendingApplyState] = useState<{ id: number; value: string } | null>(null)
  const pendingApplyRef = useRef<{ id: number; value: string } | null>(null)
  const setPendingApply = useCallback((v: { id: number; value: string } | null) => {
    pendingApplyRef.current = v
    setPendingApplyState(v)
  }, [])

  // 隐藏图标按钮的即时防抖（真正的忙碌状态来自宿主）
  const [hiddenClicked, setHiddenClicked] = useState(false)
  const hiddenTimer = useRef<number | null>(null)

  // 浏览器演示模式跟随系统
  const [demoSystemDark, setDemoSystemDark] = useState(false)
  useEffect(() => {
    if (LIVE) return
    const mq = window.matchMedia('(prefers-color-scheme: dark)')
    const sync = () => setDemoSystemDark(mq.matches)
    sync()
    mq.addEventListener('change', sync)
    return () => mq.removeEventListener('change', sync)
  }, [])

  const preference: ThemePref = pending.preference ?? rawSnap?.preference ?? 'system'
  let dark: boolean
  if (preference === 'dark') dark = true
  else if (preference === 'light') dark = false
  else dark = LIVE ? rawSnap?.theme === 'dark' : demoSystemDark

  // 把解析后的主题写给玻璃引擎（MutationObserver 监听 data-theme）
  useEffect(() => {
    const root = document.documentElement
    if (dark) root.dataset.theme = 'dark'
    else delete root.dataset.theme
  }, [dark])

  /* ------------------------- 收到宿主快照 ------------------------- */

  const receiveSnapshot = useCallback(
    (raw: Snapshot) => {
      const s: Snapshot = {
        ...DEMO_SNAPSHOT,
        ...raw,
        mouse_passthrough_choices: Array.isArray(raw?.mouse_passthrough_choices) ? raw.mouse_passthrough_choices : DEMO_SNAPSHOT.mouse_passthrough_choices,
        hidden_error: raw?.hidden_error ?? null,
        hotkey_reply: raw?.hotkey_reply ?? null,
      }
      rawRef.current = s
      setRawSnap(s)
      if (s.route && s.route.stamp > routeStampRef.current) {
        routeStampRef.current = s.route.stamp
        const routeId = s.route.page === 'plugin_glass' ? 'plugins' : s.route.page
        if (ALL_NAV.some((entry) => entry.id === routeId)) {
          setActiveId(routeId)
          setQuery('')
        }
        if (routeId === 'plugins' && s.route.plugin) {
          setPluginRoute({ id: s.route.plugin, stamp: s.route.stamp })
        } else if (routeId !== 'plugins') {
          setPluginRoute(null)
        }
      }
      if (s.notice) {
        const notice = s.notice
        const request = schemaRequests.current[notice.id]
        if (request) {
          delete schemaRequests.current[notice.id]
          // 同一个键可能还有更新的请求在路上；由最后一个请求决定乐观值的去留，
          // 避免较早返回的确认或拒绝覆盖用户刚刚输入的新值。
          const hasNewerPatchForSameKey = Object.entries(schemaRequests.current).some(
            ([requestId, pendingRequest]) =>
              Number(requestId) > notice.id && pendingRequest.kind === 'patch' && pendingRequest.key === request.key,
          )
          if (request.kind === 'action') {
            pendingActionRef.current = null
            setPendingAction(null)
          } else if (notice.ok && request.key && !hasNewerPatchForSameKey) {
            setSchemaOverrides((prev) => {
              if (!Object.prototype.hasOwnProperty.call(prev, request.key!)) return prev
              const next = { ...prev }
              delete next[request.key!]
              return next
            })
          } else if (!notice.ok && request.key && !hasNewerPatchForSameKey) {
            setSchemaOverrides((prev) => {
              if (!Object.prototype.hasOwnProperty.call(prev, request.key!)) return prev
              const next = { ...prev }
              if (request.previous === undefined) delete next[request.key!]
              else next[request.key!] = request.previous
              return next
            })
          }
          if (notice.ok) {
            if (notice.message) showToast(notice.message)
            else if (request.success) showToast(request.success)
          } else {
            showToast(notice.message || '这项设置暂时无法保存，请稍后再试')
          }
        }
      }
      let p: Pending = { ...pendingRef.current }
      const reply = s.hotkey_reply
      if (reply) {
        delete p.island_hotkey_enabled
        const ap = pendingApplyRef.current
        if (ap && ap.id === reply.id) {
          delete p.island_hotkey
          setPendingApply(null)
          if (reply.ok) {
            setEditing(false)
            setDraftKey(null)
            draftKeyRef.current = null
            setDraftMods([])
            draftModsRef.current = []
            setHkLocalError(null)
            showToast(
              s.island_hotkey_enabled
                ? `呼出快捷键已更新为 ${formatHotkey(ap.value)}`
                : '快捷键已保存，开启「呼出汐屿」后生效',
            )
          } else {
            setHkLocalError(null)
            showToast('这组快捷键暂时不可用，请换一组再试')
          }
        } else if (!ap) {
          if (reply.ok) {
            if (s.island_hotkey_enabled) showToast(`呼出快捷键已开启：${formatHotkey(s.island_hotkey)}`)
          } else {
            showToast('快捷键未能更新，原有设置保持不变')
          }
        }
      }
      for (const k of Object.keys(p) as (keyof Pending)[]) {
        if (k === 'preference') {
          if (prefConfirmed(s, p.preference!)) delete p.preference
        } else if (k === 'island_hotkey') {
          if (s.island_hotkey === p.island_hotkey) delete p.island_hotkey
        } else if (k === 'island_hotkey_enabled') {
          if (s.island_hotkey_enabled === p.island_hotkey_enabled) delete p.island_hotkey_enabled
        } else if ((s[k] as unknown) === p[k]) {
          delete p[k]
        }
      }
      pendingRef.current = p
      setPendingState(p)
      if (s.hidden_busy || s.hidden_error !== null) setHiddenClicked(false)
    },
    [setEditing, setPendingApply, showToast],
  )

  // 注册给宿主的全局入口（evaluate_script 调用）
  useEffect(() => {
    if (!LIVE) return
    const w = window as any
    w.xiyuBoot = (theme: string) => {
      setBootTheme(theme === 'dark' ? 'dark' : 'cobalt')
      const root = document.documentElement
      if (theme === 'dark') root.dataset.theme = 'dark'
      else delete root.dataset.theme
    }
    w.xiyuReceive = (payload: string | Snapshot) => {
      try {
        const s = typeof payload === 'string' ? (JSON.parse(payload) as Snapshot) : payload
        receiveSnapshot(s)
      } catch (err) {
        console.error('[xiyu] bad snapshot', err)
      }
    }
    post({ type: 'ready' })
    return () => {
      delete w.xiyuBoot
      delete w.xiyuReceive
    }
  }, [receiveSnapshot])

  useEffect(
    () => () => {
      if (toastTimer.current !== null) window.clearTimeout(toastTimer.current)
      if (hiddenTimer.current !== null) window.clearTimeout(hiddenTimer.current)
    },
    [],
  )

  /* ---------------------------- 设置操作 --------------------------- */

  const patch = useCallback(
    (changes: Record<string, unknown>, id?: number) => {
      updatePending((prev) => {
        const next: Pending = { ...prev }
        for (const [k, v] of Object.entries(changes)) {
          if (k === 'settings_theme') next.preference = v as ThemePref
          else (next as Record<string, unknown>)[k] = v
        }
        return next
      })
      post({ type: 'patch', id, changes })
    },
    [updatePending],
  )

  const patchSchema = useCallback(
    (key: string, value: unknown, label: string) => {
      if (!LIVE) return
      const id = schemaId.current++
      const previous = schemaOverridesRef.current[key]
      schemaRequests.current[id] = { key, label, previous, kind: 'patch' }
      setSchemaOverrides((prev) => ({ ...prev, [key]: value }))
      post({ type: 'patch', id, changes: { [key]: value } })
    },
    [setSchemaOverrides],
  )

  const actionSchema = useCallback(
    (action: string, value: string | undefined, ctx: { label: string; success?: string }) => {
      if (!LIVE) {
        showToast('演示模式：这项操作只在汐屿原生窗口里可用')
        return
      }
      const id = schemaId.current++
      schemaRequests.current[id] = { key: null, label: ctx.label, kind: 'action', success: ctx.success }
      const token = `${action}\u0000${value ?? ''}`
      pendingActionRef.current = token
      setPendingAction(token)
      post({ type: 'action', action, value, id })
    },
    [showToast],
  )

  // 岛上的“设置”入口可以直达具体插件；导航抵达后由同一个玻璃动作管线打开详情。
  useEffect(() => {
    if (pluginRoute) actionSchema('plugin_glass_action', `open_plugin:${pluginRoute.id}`, { label: '打开插件设置' })
  }, [pluginRoute, actionSchema])

  const setTray = useCallback(
    (v: boolean) => {
      if (!LIVE) {
        setRawSnap((s) => (s ? { ...s, show_tray_shortcut: v } : s))
        return
      }
      patch({ show_tray_shortcut: v })
    },
    [patch],
  )

  const setPass = useCallback(
    (v: boolean) => {
      if (!LIVE) {
        setRawSnap((s) => (s ? { ...s, mouse_passthrough_enabled: v } : s))
        return
      }
      patch({ mouse_passthrough_enabled: v })
    },
    [patch],
  )

  const setPassKey = useCallback(
    (v: string) => {
      if (!LIVE) {
        setRawSnap((s) => (s ? { ...s, mouse_passthrough_key: v } : s))
        return
      }
      patch({ mouse_passthrough_key: v })
    },
    [patch],
  )

  const setPreference = useCallback(
    (v: string) => {
      const pref = (v === 'light' || v === 'dark' ? v : 'system') as ThemePref
      if (!LIVE) {
        setRawSnap((s) => (s ? { ...s, preference: pref } : s))
        return
      }
      patch({ settings_theme: pref })
    },
    [patch],
  )

  const openHiddenIcons = useCallback(() => {
    if (!LIVE) {
      showToast('演示模式：在汐屿里会打开系统托盘的隐藏图标面板')
      return
    }
    setHiddenClicked(true)
    if (hiddenTimer.current !== null) window.clearTimeout(hiddenTimer.current)
    hiddenTimer.current = window.setTimeout(() => setHiddenClicked(false), 1200)
    post({ type: 'action', action: 'open_hidden_icons' })
  }, [showToast])

  const toggleHotkey = useCallback(
    (v: boolean) => {
      setHkLocalError(null)
      if (!LIVE) {
        setRawSnap((s) => (s ? { ...s, island_hotkey_enabled: v, island_hotkey_error: false } : s))
        showToast(v ? '呼出快捷键已开启' : '呼出快捷键已关闭')
        return
      }
      const id = nextRequestId()
      updatePending((prev) => ({ ...prev, island_hotkey_enabled: v }))
      // 宿主把这次修改转成 Cmd::SetIslandHotkey，并在下一帧用 hotkey_reply 回执结果
      post({ type: 'patch', id, changes: { island_hotkey_enabled: v } })
    },
    [showToast, updatePending],
  )

  /* -------------------------- 快捷键编辑器 ------------------------- */

  const beginEditHotkey = useCallback(() => {
    setEditing(true)
    setDraftMods([])
    draftModsRef.current = []
    setDraftKey(null)
    draftKeyRef.current = null
    setHkLocalError(null)
  }, [setEditing])

  const cancelEditHotkey = useCallback(() => {
    if (pendingApplyRef.current) return
    setEditing(false)
    setDraftKey(null)
    draftKeyRef.current = null
    setDraftMods([])
    draftModsRef.current = []
    setHkLocalError(null)
  }, [setEditing])

  const submitDraft = useCallback(() => {
    const key = draftKeyRef.current
    if (!key || pendingApplyRef.current) return
    const mods = draftModsRef.current
    const reason = validateCombination(mods, key)
    if (reason) {
      setHkLocalError(reason)
      return
    }
    const value = [...MOD_ORDER.filter((m) => mods.includes(m)), canonicalKeyName(key)].join(' + ')
    setHkLocalError(null)
    if (!LIVE) {
      setRawSnap((s) =>
        s
          ? {
              ...s,
              island_hotkey: value,
              island_hotkey_error: false,
              hotkey_reply: null,
            }
          : s,
      )
      setEditing(false)
      setDraftKey(null)
      draftKeyRef.current = null
      setDraftMods([])
      draftModsRef.current = []
      const enabled = rawRef.current?.island_hotkey_enabled ?? false
      showToast(enabled ? `呼出快捷键已更新为 ${formatHotkey(value)}` : '快捷键已保存，开启「呼出汐屿」后生效')
      return
    }
    const id = nextRequestId()
    const req = { id, value }
    setPendingApply(req)
    updatePending((prev) => ({ ...prev, island_hotkey: value }))
    post({ type: 'action', action: 'apply_hotkey', value, id })
  }, [setEditing, setPendingApply, showToast, updatePending])

  // 捕获阶段拦截键盘，录入时不让玻璃控件抢走按键
  const keyHandlerRef = useRef<(e: KeyboardEvent) => void>(() => {})
  const keyUpHandlerRef = useRef<(e: KeyboardEvent) => void>(() => {})
  const submitRef = useRef(submitDraft)
  submitRef.current = submitDraft

  const handleKeyDown = (e: KeyboardEvent) => {
    if (!editingRef.current) return
    if (e.key === 'Escape') {
      e.preventDefault()
      e.stopPropagation()
      cancelEditHotkey()
      return
    }
    if (e.key === 'Enter') {
      e.preventDefault()
      e.stopPropagation()
      if (draftKeyRef.current) submitRef.current()
      return
    }
    if (e.key === 'Control' || e.key === 'Alt' || e.key === 'Shift' || e.key === 'Meta') {
      const mods: ModName[] = []
      if (e.ctrlKey) mods.push('Ctrl')
      if (e.altKey) mods.push('Alt')
      if (e.shiftKey) mods.push('Shift')
      draftModsRef.current = mods
      setDraftMods(mods)
      return
    }
    // 录入期间不把按键交给页面或宿主
    e.preventDefault()
    e.stopPropagation()
    if (e.metaKey) {
      setHkLocalError('暂不支持 Win 键，请使用 Ctrl、Alt 或 Shift。')
      return
    }
    const key = keyFromEvent(e)
    if (!key) {
      setHkLocalError('只支持字母 A–Z、数字 0–9、F1–F12 和空格作为主键。')
      setDraftKey(null)
      draftKeyRef.current = null
      return
    }
    const mods: ModName[] = []
    if (e.ctrlKey) mods.push('Ctrl')
    if (e.altKey) mods.push('Alt')
    if (e.shiftKey) mods.push('Shift')
    draftModsRef.current = mods
    setDraftMods(mods)
    const reason = validateCombination(mods, key)
    if (reason) {
      setHkLocalError(reason)
      setDraftKey(null)
      draftKeyRef.current = null
      return
    }
    setHkLocalError(null)
    setDraftKey(key)
    draftKeyRef.current = key
  }
  keyHandlerRef.current = handleKeyDown

  const handleKeyUp = (e: KeyboardEvent) => {
    if (!editingRef.current) return
    // 主键一旦按下，这组组合键就冻结；松开修饰键不能把刚录入的 Ctrl / Alt / Shift 抹掉。
    if (draftKeyRef.current) return
    const released = e.key === 'Control' ? 'Ctrl' : e.key === 'Alt' ? 'Alt' : e.key === 'Shift' ? 'Shift' : null
    if (!released || !draftModsRef.current.includes(released)) return
    const mods = draftModsRef.current.filter((m) => m !== released)
    draftModsRef.current = mods
    setDraftMods(mods)
  }
  keyUpHandlerRef.current = handleKeyUp

  useEffect(() => {
    const down = (e: KeyboardEvent) => keyHandlerRef.current(e)
    const up = (e: KeyboardEvent) => keyUpHandlerRef.current(e)
    window.addEventListener('keydown', down, true)
    window.addEventListener('keyup', up, true)
    return () => {
      window.removeEventListener('keydown', down, true)
      window.removeEventListener('keyup', up, true)
    }
  }, [])
  // 切页后新页面的滚动容器从顶部开始；清掉上一页留存的顶部渐隐状态。
  useEffect(() => {
    setScrolled(false)
  }, [activeId])

  /* --------------------------- 窗口拖动/按钮 ------------------------ */

  const startDrag = (e: React.PointerEvent<HTMLElement>) => {
    if (e.button !== 0) return
    const el = e.target as HTMLElement
    if (el.closest('button, a, input, select, textarea, [role="button"], [role="tab"], [data-no-drag]')) return
    if (!LIVE) return
    e.preventDefault()
    post({ type: 'window', action: 'drag' })
  }

  const winAction = (action: 'minimize' | 'close') => {
    if (!LIVE) {
      showToast('演示模式：窗口按钮只在汐屿原生窗口里生效')
      return
    }
    post({ type: 'window', action })
  }

  /* ------------------------------ 渲染 ----------------------------- */

  if (!rawSnap) {
    // 宿主已用 xiyuBoot 写好主题；快照通常在下一帧就到达
    return <div className={`app theme-${bootTheme ?? 'cobalt'}`} aria-busy="true" />
  }

  const snap = rawSnap
  const theme: ThemeName = dark ? 'dark' : 'cobalt'
  const optics = theme === 'cobalt' ? FROST_ON_COBALT : undefined
  const tray = pending.show_tray_shortcut ?? snap.show_tray_shortcut
  const hotkeyOn = pending.island_hotkey_enabled ?? snap.island_hotkey_enabled
  const pass = pending.mouse_passthrough_enabled ?? snap.mouse_passthrough_enabled
  const passKey = pending.mouse_passthrough_key ?? snap.mouse_passthrough_key
  const hotkeyText = formatHotkey(pending.island_hotkey ?? snap.island_hotkey)
  const hotkeyBusy = pending.island_hotkey_enabled !== undefined || pendingApply !== null
  const hiddenBusy = snap.hidden_busy || hiddenClicked
  const saving = Object.keys(pending).length > 0 || pendingApply !== null || Object.keys(schemaOverrides).length > 0 || pendingAction !== null
  const serverError = snap.island_hotkey_error ? '这组快捷键无法注册，可能已被其他应用占用。' : null
  const schemaPage = findSchemaPage(snap.pages, activeId)
  const page = ALL_NAV.find((n) => n.id === activeId) ?? { id: activeId, label: schemaPage?.title ?? '设置', icon: 'sliders', sub: schemaPage?.subtitle ?? '', keys: '' }
  const pageTitle = schemaPage?.title ?? page.label
  const pageSubtitle = schemaPage?.subtitle ?? page.sub

  const q = query.trim().toLowerCase()
  const matches = (n: NavEntry) => {
    if (!q) return true
    const schema = findSchemaPage(snap.pages, n.id)
    return `${n.label} ${n.keys}${schema ? ' ' + searchableText(schema) : ''}`.toLowerCase().includes(q)
  }
  const mainItems = NAV_MAIN.filter(matches)
  const featureItems = NAV_FEATURES.filter(matches)
  const bottomItems = NAV_BOTTOM.filter(matches)
  const nothingFound = mainItems.length + featureItems.length + bottomItems.length === 0

  const NavButton = ({ item }: { item: NavEntry }) => {
    const active = item.id === activeId
    return (
      <button
        type="button"
        className={`nav-item${active ? ' active' : ''}`}
        aria-current={active ? 'page' : undefined}
        onClick={() => {
          setActiveId(item.id)
          if (item.id !== 'general' && editingRef.current) cancelEditHotkey()
        }}
      >
        <Icon name={item.icon} />
        <span>{item.label}</span>
      </button>
    )
  }

  const chipsMods = draftMods
  const inlineError = hkLocalError ?? serverError

  return (
    <div className={`app theme-${theme}`}>
      <div className="backdrop" aria-hidden>
        <div className="sun" />
        <div className="ring ring-a" />
        <div className="ring ring-b" />
        <div className="glow" />
      </div>

      <div className="win-controls">
        <button type="button" className="win-btn" title="最小化" aria-label="最小化" onClick={() => winAction('minimize')}>
          <svg width="12" height="12" viewBox="0 0 12 12" aria-hidden><path d="M2.5 6.5h7" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" /></svg>
        </button>
        <button type="button" className="win-btn win-close" title="关闭" aria-label="关闭设置" onClick={() => winAction('close')}>
          <svg width="12" height="12" viewBox="0 0 12 12" aria-hidden><path d="m3 3 6 6M9 3l-6 6" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" /></svg>
        </button>
      </div>

      <div className="shell">
        <aside className="rail">
          <div className="brand" onPointerDown={startDrag}>
            <span className="brand-mark" aria-hidden><span /></span>
            <span className="brand-name">汐屿</span>
            <span className="brand-sub">设置</span>
          </div>

          <div className="rail-search">
            <GlassInput
              size="sm"
              placeholder="搜索设置"
              aria-label="搜索设置"
              start={<Icon name="search" size={15} />}
              clearable={false}
              value={query}
              onChange={(e: React.ChangeEvent<HTMLInputElement>) => setQuery(e.target.value)}
              className="w-full"
            />
          </div>

          <nav className="nav" aria-label="设置分类">
            {mainItems.map((it) => <NavButton key={it.id} item={it} />)}
            {featureItems.length > 0 && <div className="nav-group">功能</div>}
            {featureItems.map((it) => <NavButton key={it.id} item={it} />)}
            {nothingFound && <div className="nav-empty">没有找到匹配的设置。<br />换个关键词试试。</div>}
          </nav>

          {bottomItems.length > 0 && (
            <div className="nav-bottom">
              {bottomItems.map((it) => <NavButton key={it.id} item={it} />)}
            </div>
          )}
        </aside>

        <main className="content">
          <header className="page-head" onPointerDown={startDrag}>
            <div>
              <h1>{pageTitle}</h1>
              <p className="page-sub">{pageSubtitle}</p>
            </div>
            <span className="saved-pill" role="status" aria-live="polite">
              <span className={`saved-dot${saving ? ' busy' : ''}`} />
              {saving ? '正在保存…' : '已自动保存'}
            </span>
          </header>

          {schemaPage ? (
            <div
              className={`scroll${scrolled ? ' scrolled' : ''}`}
              onScroll={(e) => setScrolled(e.currentTarget.scrollTop > 4)}
            >
              <SchemaPageView
                page={schemaPage}
                theme={theme === 'dark' ? 'dark' : 'light'}
                overrides={schemaOverrides}
                pendingAction={pendingAction}
                onPatch={patchSchema}
                onAction={actionSchema}
              />
            </div>
          ) : activeId !== 'general' ? (
            <div
              className={`scroll${scrolled ? ' scrolled' : ''}`}
              onScroll={(e) => setScrolled(e.currentTarget.scrollTop > 4)}
            >
              <GlassCard className="card placeholder-card" optics={optics}>
                <span className="placeholder-icon"><Icon name={page.icon} size={28} /></span>
                <h2>这一页还在玻璃工坊里</h2>
                <p>
                  「{page.label}」的内容暂时不可用。请稍后重试，或先查看「通用」与其他设置页。
                </p>
                <div className="ph-action">
                  <GlassButton
                    size="md"
                    material="tinted"
                    icon={<Icon name="back" size={16} />}
                    iconPosition="start"
                    className="bg-[#ff7057] text-white"
                    onClick={() => setActiveId('general')}
                  >
                    回到通用
                  </GlassButton>
                </div>
              </GlassCard>
            </div>
          ) : (
            <div
              className={`scroll${scrolled ? ' scrolled' : ''}`}
              onScroll={(e) => setScrolled(e.currentTarget.scrollTop > 4)}
            >
              <section>
                <div className="section-label">系统托盘</div>
                <GlassCard className="card" optics={optics}>
                  <div className="row">
                    <div className="row-text">
                      <div className="row-title">在岛上显示托盘按钮</div>
                      <div className="row-desc">在汐屿顶端显示一个可以点击的托盘按钮</div>
                    </div>
                    <div className="row-ctrl">
                      <Switch label="" checked={tray} onChange={setTray} color={ACCENT} />
                    </div>
                  </div>
                  <div className="hairline" />
                  <div className="row">
                    <div className="row-text">
                      <div className="row-title">显示隐藏的图标</div>
                      <div className="row-desc">让系统托盘里被折叠的图标重新露面</div>
                      {snap.hidden_error && (
                        <div className="row-error" role="alert">{snap.hidden_error}</div>
                      )}
                    </div>
                    <div className="row-ctrl">
                      <GlassButton
                        material="tinted"
                        size="md"
                        disabled={hiddenBusy}
                        onClick={openHiddenIcons}
                        icon={<Icon name="bolt" size={16} />}
                        iconPosition="start"
                        className="bg-[#ff7057] text-white disabled:cursor-default disabled:opacity-70"
                      >
                        {hiddenBusy ? '正在打开…' : '显示隐藏的图标'}
                      </GlassButton>
                    </div>
                  </div>
                </GlassCard>
              </section>

              <section>
                <div className="section-label">快捷键</div>
                <GlassCard className="card" optics={optics}>
                  <div className="row">
                    <div className="row-text">
                      <div className="row-title">呼出汐屿</div>
                      <div className="row-desc">鼠标进入汐屿后，移开自动收起；也可以用键盘快捷呼出</div>
                    </div>
                    <div className="row-ctrl">
                      <Switch label="" checked={hotkeyOn} onChange={toggleHotkey} color={ACCENT} disabled={hotkeyBusy} />
                    </div>
                  </div>
                  <div className="hairline" />
                  <div className="row">
                    <div className="row-text">
                      <div className="row-title">组合键</div>
                      <div className="row-desc">按下这组按键即可唤出汐屿</div>
                      {!editing && serverError && <div className="row-error" role="alert">{serverError}</div>}
                    </div>
                    <div className="row-ctrl">
                      <span className={`keycap${editing ? ' recording' : ''}`} aria-label={`当前组合键 ${hotkeyText}`}>
                        {editing ? '请按下新组合键…' : hotkeyText}
                      </span>
                      <GlassButton
                        size="md"
                        material="clear"
                        disabled={editing || pendingApply !== null}
                        onClick={beginEditHotkey}
                        icon={<Icon name="keyboard" size={16} />}
                        iconPosition="start"
                      >
                        手动输入
                      </GlassButton>
                    </div>
                  </div>

                  {editing && (
                    <div className="hotkey-editor" data-no-drag>
                      <div className="hk-line" aria-live="polite">
                        {chipsMods.length === 0 && !draftKey && (
                          <span className="hk-placeholder">按住修饰键，再按一个主键…</span>
                        )}
                        {MOD_ORDER.filter((m) => chipsMods.includes(m)).map((m) => (
                          <span key={m} className="hk-chip mod">{m}</span>
                        ))}
                        {chipsMods.length > 0 && <span className="hk-plus">+</span>}
                        {draftKey ? (
                          <span className="hk-chip key">{canonicalKeyName(draftKey)}</span>
                        ) : (
                          chipsMods.length > 0 && <span className="hk-placeholder">主键</span>
                        )}
                      </div>
                      <div className="hk-hint">
                        支持 Ctrl、Alt、Shift 搭配字母、数字、F1–F12 或空格。按 Enter 或点击「应用」保存，Esc 取消。
                      </div>
                      {inlineError && (
                        <div className="hk-error" role="alert">{inlineError}</div>
                      )}
                      <div className="hk-actions">
                        <GlassButton
                          size="sm"
                          material="tinted"
                          disabled={!draftKey || pendingApply !== null}
                          onClick={submitDraft}
                          className="bg-[#ff7057] text-white disabled:cursor-default disabled:opacity-50"
                        >
                          {pendingApply ? '正在保存…' : '应用'}
                        </GlassButton>
                        <GlassButton size="sm" material="clear" disabled={pendingApply !== null} onClick={cancelEditHotkey}>
                          取消
                        </GlassButton>
                      </div>
                    </div>
                  )}

                  <div className="hairline" />
                  <div className="row">
                    <div className="row-text">
                      <div className="row-title">鼠标穿透</div>
                      <div className="row-desc">开启后，按住下方快捷键再点击，可操作汐屿下方的应用</div>
                    </div>
                    <div className="row-ctrl">
                      <Switch label="" checked={pass} onChange={setPass} color={ACCENT} />
                    </div>
                  </div>
                  <div className="hairline" />
                  <div className="row">
                    <div className="row-text">
                      <div className="row-title">鼠标穿透快捷键</div>
                      <div className="row-desc">按住它，鼠标就能穿过汐屿落到下方窗口</div>
                    </div>
                    <div className="row-ctrl">
                      <GlassSelect
                        label={<span className="sr-only">鼠标穿透快捷键</span>}
                        className="w-44"
                        value={passKey}
                        onValueChange={setPassKey}
                        options={snap.mouse_passthrough_choices.map((c) => ({ value: c, label: c }))}
                      />
                    </div>
                  </div>
                </GlassCard>
              </section>

              <section>
                <div className="section-label">设置页外观</div>
                <GlassCard className="card" optics={optics}>
                  <div className="row">
                    <div className="row-text">
                      <div className="row-title">外观</div>
                      <div className="row-desc">跟随系统，或固定为钴蓝浅色、深海深色</div>
                    </div>
                    <div className="row-ctrl">
                      <div className={`theme-tabs ${theme === 'dark' ? 'tabs-dark' : 'tabs-light'}`}>
                        <GlassTabs
                          aria-label="设置页外观"
                          value={preference}
                          onValueChange={setPreference}
                          highlightClassName={
                            theme === 'dark'
                              ? 'bg-white/15'
                              : 'bg-white shadow-[0_2px_10px_rgba(16,33,88,0.16)]'
                          }
                          options={[
                            { value: 'system', label: '跟随系统' },
                            { value: 'light', label: '浅色' },
                            { value: 'dark', label: '深色' },
                          ]}
                        />
                      </div>
                    </div>
                  </div>
                </GlassCard>
              </section>

            </div>
          )}
        </main>
      </div>

      {toast && (
        <div className="toast" role="status" aria-live="polite">
          <span className="toast-dot" />
          {toast}
        </div>
      )}
      {snap.welcome && (
        <div className="welcome-overlay">
          <section className="welcome-panel" role="dialog" aria-modal="true" aria-labelledby="welcome-title">
            <div className="welcome-mark" aria-hidden><span /></div>
            <div className="welcome-kicker">汐屿 · 此刻有潮汐</div>
            <h2 id="welcome-title">{snap.welcome.title}</h2>
            <p>{snap.welcome.body}</p>
            <GlassButton
              size="md"
              material="tinted"
              className="bg-[#ff7057] text-white"
              onClick={() => post({ type: 'action', action: 'welcome_get_started' })}
            >
              开始使用
            </GlassButton>
          </section>
        </div>
      )}
    </div>
  )
}
