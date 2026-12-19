// 设置页的共享渲染器：Rust 宿主按页构造 SchemaPage，普通控件通过 patch 写回，
// 业务动作（测试连接、打开文件夹等）走 action 并等待宿主 notice。这里不保存业务状态。
import { useEffect, useRef, useState, type ReactNode } from 'react'
import { GlassButton, GlassCard, GlassTabs } from '@/components/liquid-glass'
import { Switch } from '@/components/liquid-glass/controls/Switch'
import { GlassSelect } from '@/components/liquid-glass/glass-select'

export type SchemaOption = { value: string; label: string }
export type RowAction = {
  action: string
  value?: string
  label: string
  tone?: string
  disabled?: boolean
  busy?: boolean
  confirm?: string
  success?: string
}
export type ListRow = {
  id: string
  title: string
  subtitle?: string
  meta?: string
  tone?: string
  active?: boolean
  actions?: RowAction[]
}
export type Stat = { label: string; value: string; detail?: string; tone?: string }
export type CardChoice = { value: string; label: string; desc?: string; badge?: string }
export type PluginListChild = {
  key: string
  label: string
  kind: string
  default: string
  options: SchemaOption[]
  min?: number
  max?: number
  step?: number
  unit?: string
  precision?: number
}

export type SchemaItem =
  | { kind: 'switch'; key: string; label: string; desc?: string; value: boolean; disabled?: boolean; badge?: string }
  | { kind: 'segmented'; key: string; label: string; desc?: string; value: string; options: SchemaOption[]; disabled?: boolean }
  | { kind: 'select'; key: string; label: string; desc?: string; value: string; options: SchemaOption[]; disabled?: boolean }
  | { kind: 'range'; key: string; label: string; desc?: string; value: number; min: number; max: number; step: number; unit?: string; disabled?: boolean }
  | { kind: 'number'; key: string; label: string; desc?: string; value: number; min: number; max: number; step: number; unit?: string; disabled?: boolean }
  | { kind: 'text'; key: string; label: string; desc?: string; value: string; placeholder?: string; textarea?: boolean; secret?: boolean; configured?: boolean; max_length?: number; disabled?: boolean }
  | { kind: 'action'; action: string; value?: string; label: string; desc?: string; button?: string; tone?: string; busy?: boolean; disabled?: boolean; status?: string; status_tone?: string; confirm?: string; success?: string }
  | { kind: 'note'; text: string; tone?: string }
  | { kind: 'stats'; items: Stat[] }
  | { kind: 'choice_cards'; key: string; label: string; desc?: string; value: string; options: CardChoice[]; columns?: number; disabled?: boolean }
  | { kind: 'list'; key: string; label?: string; desc?: string; rows: ListRow[]; empty?: string }
  | { kind: 'weekdays'; key: string; label: string; desc?: string; value: string; disabled?: boolean }
  | { kind: 'plugin_list'; key: string; label: string; desc?: string; value: string; fields: PluginListChild[]; max_items: number; disabled?: boolean }

export type SchemaSection = { id?: string; title: string; hint?: string; items: SchemaItem[] }
export type SchemaPage = { id: string; title: string; subtitle: string; sections: SchemaSection[] }
export type SchemaNotice = { id: number; ok: boolean; message?: string | null; key?: string | null }
export type SchemaActionContext = { label: string; success?: string }

type Props = {
  page: SchemaPage
  theme: 'light' | 'dark'
  overrides: Record<string, unknown>
  pendingAction: string | null
  focusKey?: string | null
  onPatch: (key: string, value: unknown, label: string) => void
  onAction: (action: string, value: string | undefined, ctx: SchemaActionContext) => void
  scrollRoot?: HTMLElement | null
}

function textParts(value: unknown): string {
  if (value === null || value === undefined) return ''
  if (typeof value === 'string' || typeof value === 'number' || typeof value === 'boolean') return String(value)
  if (Array.isArray(value)) return value.map(textParts).join(' ')
  if (typeof value === 'object') {
    const o = value as Record<string, unknown>
    return [o.label, o.title, o.desc, o.subtitle, o.value].map(textParts).filter(Boolean).join(' ')
  }
  return ''
}

/** 供顶部搜索使用：标题、分区、控件文案、选项、列表行全部可检索。 */
export function searchableText(page: SchemaPage): string {
  return [
    page.title,
    page.subtitle,
    ...page.sections.flatMap((s) => [s.title, s.hint, ...s.items.map(textParts)]),
  ].filter(Boolean).join(' ')
}

function effective<T>(overrides: Record<string, unknown>, key: string, fallback: T): T {
  return Object.prototype.hasOwnProperty.call(overrides, key) ? (overrides[key] as T) : fallback
}

function RangeItem({ item, value, onChange }: { item: Extract<SchemaItem, { kind: 'range' }>; value: number; onChange: (v: number) => void }) {
  const [draft, setDraft] = useState(value)
  const active = useRef(false)
  useEffect(() => {
    if (!active.current) setDraft(value)
  }, [value])
  const commit = (v: number) => {
    active.current = false
    if (v !== value) onChange(v)
  }
  const shown = Number.isFinite(draft) ? draft : value
  return (
    <div className="row schema-row">
      <div className="row-text">
        <div className="row-title">{item.label}</div>
        {item.desc && <div className="row-desc">{item.desc}</div>}
      </div>
      <div className="row-ctrl schema-range">
        <span className="schema-range-value">{shown}{item.unit ?? ''}</span>
        <input
          aria-label={item.label}
          type="range"
          min={item.min}
          max={item.max}
          step={item.step}
          value={shown}
          disabled={item.disabled}
          onPointerDown={() => { active.current = true }}
          onChange={(e) => setDraft(Number(e.target.value))}
          onPointerUp={(e) => commit(Number((e.target as HTMLInputElement).value))}
          onKeyUp={(e) => commit(Number((e.target as HTMLInputElement).value))}
          onBlur={(e) => commit(Number(e.target.value))}
        />
      </div>
    </div>
  )
}

function NumberItem({ item, value, onChange }: { item: Extract<SchemaItem, { kind: 'number' }>; value: number; onChange: (v: number) => void }) {
  const [draft, setDraft] = useState(String(value))
  useEffect(() => setDraft(String(value)), [value])
  const commit = () => {
    const n = Number(draft)
    if (!Number.isFinite(n)) { setDraft(String(value)); return }
    const clamped = Math.min(item.max, Math.max(item.min, Math.round(n / item.step) * item.step))
    if (clamped !== value) onChange(clamped)
    setDraft(String(clamped))
  }
  return (
    <div className="row schema-row">
      <div className="row-text">
        <div className="row-title">{item.label}</div>
        {item.desc && <div className="row-desc">{item.desc}</div>}
      </div>
      <div className="row-ctrl schema-number">
        <button type="button" className="schema-step" aria-label={`${item.label} 减少`} disabled={item.disabled || value <= item.min} onClick={() => onChange(Math.max(item.min, value - item.step))}>−</button>
        <input
          aria-label={item.label}
          type="number"
          min={item.min}
          max={item.max}
          step={item.step}
          value={draft}
          disabled={item.disabled}
          onChange={(e) => setDraft(e.target.value)}
          onBlur={commit}
          onKeyDown={(e) => { if (e.key === 'Enter') { e.preventDefault(); (e.currentTarget as HTMLInputElement).blur() } }}
        />
        {item.unit && <span className="schema-unit">{item.unit}</span>}
        <button type="button" className="schema-step" aria-label={`${item.label} 增加`} disabled={item.disabled || value >= item.max} onClick={() => onChange(Math.min(item.max, value + item.step))}>＋</button>
      </div>
    </div>
  )
}

const WEEKDAYS = [
  ['1', '周一'], ['2', '周二'], ['3', '周三'], ['4', '周四'], ['5', '周五'], ['6', '周六'], ['7', '周日'],
] as const

function WeekdaysItem({ item, value, onChange }: { item: Extract<SchemaItem, { kind: 'weekdays' }>; value: string; onChange: (v: string) => void }) {
  const selected = new Set(value.split(',').filter(Boolean))
  const toggle = (day: string) => {
    if (item.disabled) return
    const next = new Set(selected)
    if (next.has(day)) next.delete(day)
    else next.add(day)
    onChange(WEEKDAYS.filter(([key]) => next.has(key)).map(([key]) => key).join(','))
  }
  return (
    <div className="row schema-row">
      <div className="row-text">
        <div className="row-title">{item.label}</div>
        {item.desc && <div className="row-desc">{item.desc}</div>}
      </div>
      <div className="row-ctrl schema-weekdays" role="group" aria-label={item.label}>
        {WEEKDAYS.map(([day, name]) => (
          <button key={day} type="button" className={`schema-weekday${selected.has(day) ? ' active' : ''}`}
            aria-pressed={selected.has(day)} disabled={item.disabled} onClick={() => toggle(day)}>{name}</button>
        ))}
      </div>
    </div>
  )
}

function TextItem({ item, value, onChange }: { item: Extract<SchemaItem, { kind: 'text' }>; value: string; onChange: (v: string) => void }) {
  const [draft, setDraft] = useState(item.secret ? '' : value)
  const [focused, setFocused] = useState(false)
  useEffect(() => {
    if (!item.secret && !focused) setDraft(value)
  }, [value, item.secret, focused])
  const dirty = item.secret ? draft.length > 0 : draft !== value
  const commit = () => {
    if (!dirty || item.disabled) return
    onChange(draft)
    if (item.secret) setDraft('')
  }
  const common = {
    'aria-label': item.label,
    value: draft,
    disabled: item.disabled,
    placeholder: item.secret ? (item.configured ? '已配置，留空表示不修改' : (item.placeholder ?? '尚未配置')) : (item.placeholder ?? ''),
    maxLength: item.max_length,
    onFocus: () => setFocused(true),
    onBlur: () => { setFocused(false); if (!item.secret && !item.textarea) commit() },
    onChange: (e: React.ChangeEvent<HTMLInputElement | HTMLTextAreaElement>) => setDraft(e.target.value),
    onKeyDown: (e: React.KeyboardEvent) => {
      if (e.key === 'Enter' && (!item.textarea || e.ctrlKey || e.metaKey)) { e.preventDefault(); commit() }
    },
  }
  const wide = Boolean(item.textarea) || Boolean(item.secret)
  return (
    <div className={`schema-field${wide ? ' schema-field-wide' : ''}`}>
      <div className="row-text">
        <div className="row-title">{item.label}{item.secret && item.configured && <span className="schema-chip ok">已配置</span>}</div>
        {item.desc && <div className="row-desc">{item.desc}</div>}
      </div>
      <div className="schema-input-line">
        {item.textarea
          ? <textarea className="schema-input schema-textarea" rows={4} {...common} />
          : <input className="schema-input" type={item.secret ? 'password' : 'text'} autoComplete="off" spellCheck={false} {...common} />}
        {(item.secret || item.textarea) && (
          <GlassButton size="sm" material="tinted" className="schema-save bg-[#ff7057] text-white" disabled={!dirty || item.disabled} onClick={commit}>
            {item.secret ? '保存凭据' : '保存'}
          </GlassButton>
        )}
      </div>
    </div>
  )
}

type PluginRow = Record<string, string>

function pluginDefaultRow(fields: PluginListChild[]): PluginRow {
  return Object.fromEntries(fields.map((f) => [f.key, f.default ?? '']))
}

/** 列表字段的原文由插件宿主按清单逐列校验；这里只编辑与序列化，不自行决定默认值。 */
function parsePluginRows(raw: string, fields: PluginListChild[]): PluginRow[] {
  try {
    const parsed: unknown = JSON.parse(raw)
    if (!Array.isArray(parsed)) return [pluginDefaultRow(fields)]
    return parsed.map((entry) => {
      const source = entry && typeof entry === 'object' ? entry as Record<string, unknown> : {}
      return Object.fromEntries(fields.map((f) => {
        const v = source[f.key]
        return [f.key, typeof v === 'string' ? v : typeof v === 'number' || typeof v === 'boolean' ? String(v) : (f.default ?? '')]
      }))
    })
  } catch {
    return [pluginDefaultRow(fields)]
  }
}

function PluginListItem({ item, value, onChange }: { item: Extract<SchemaItem, { kind: 'plugin_list' }>; value: string; onChange: (v: string) => void }) {
  const [rows, setRows] = useState<PluginRow[]>(() => parsePluginRows(value, item.fields))
  const sent = useRef(value)
  useEffect(() => {
    // 本组件的提交会立即得到同值回传；只有后端拒绝或外部改动导致回滚时才重载草稿。
    if (value !== sent.current) {
      sent.current = value
      setRows(parsePluginRows(value, item.fields))
    }
  }, [value, item.fields])
  const commit = (next: PluginRow[]) => {
    setRows(next)
    const raw = JSON.stringify(next)
    if (raw !== value) {
      sent.current = raw
      onChange(raw)
    }
  }
  const editCell = (ri: number, key: string, text: string, persist: boolean) => {
    const next = rows.map((row, i) => i === ri ? { ...row, [key]: text } : row)
    if (persist) commit(next)
    else setRows(next)
  }
  const resetCell = (ri: number, field: PluginListChild) => {
    // 优先退回最后一次已提交的内容；后端拒绝期间它仍是可靠的已保存版本。
    const stable = parsePluginRows(sent.current, item.fields)
    const old = stable[ri]?.[field.key] ?? field.default ?? ''
    setRows(rows.map((row, i) => i === ri ? { ...row, [field.key]: old } : row))
  }
  const finishNumber = (ri: number, field: PluginListChild) => {
    const raw = rows[ri]?.[field.key] ?? ''
    const n = Number(raw)
    if (raw.trim() === '' || !Number.isFinite(n)) { resetCell(ri, field); return }
    const lo = typeof field.min === 'number' ? field.min : -Infinity
    const hi = typeof field.max === 'number' ? field.max : Infinity
    const bounded = Math.min(hi, Math.max(lo, n))
    editCell(ri, field.key, String(bounded), true)
  }
  const full = rows.length >= item.max_items
  return (
    <div className="schema-field schema-plugin-list">
      <div className="row-text">
        <div className="row-title">{item.label}<span className="schema-chip">{rows.length} / {item.max_items}</span></div>
        {item.desc && <div className="row-desc">{item.desc}</div>}
      </div>
      {rows.length === 0 && <div className="schema-empty">这里还没有条目，点击下方按钮添加。</div>}
      <div className="schema-list-editor">
        {rows.map((row, ri) => (
          <div className="schema-list-editor-row" key={ri} data-plugin-row={ri}>
            <div className="schema-list-editor-head">
              <span>第 {ri + 1} 项</span>
              <button type="button" className="schema-list-remove" aria-label={`删除${item.label}第 ${ri + 1} 项`} disabled={item.disabled} onClick={() => commit(rows.filter((_, i) => i !== ri))}>移除</button>
            </div>
            <div className="schema-list-fields">
              {item.fields.map((field) => {
                const label = `${item.label} 第 ${ri + 1} 项 ${field.label}`
                const raw = row[field.key] ?? ''
                if (field.kind === 'switch') {
                  return (
                    <div className="schema-list-child" key={field.key}>
                      <div className="schema-list-child-label">{field.label}</div>
                      <button type="button" role="switch" aria-label={label} aria-checked={raw === 'true'} disabled={item.disabled}
                        className={`schema-list-toggle${raw === 'true' ? ' on' : ''}`}
                        onClick={() => editCell(ri, field.key, raw === 'true' ? 'false' : 'true', true)}><span aria-hidden /></button>
                    </div>
                  )
                }
                const options = field.options ?? []
                if (options.length > 0) {
                  return (
                    <div className="schema-list-child" key={field.key}>
                      <div className="schema-list-child-label">{field.label}</div>
                      <select className="schema-input schema-list-control" aria-label={label} value={raw} disabled={item.disabled}
                        onChange={(e) => editCell(ri, field.key, e.target.value, true)}>
                        {!options.some((o) => o.value === raw) && <option value={raw}>{raw || '请选择'}</option>}
                        {options.map((o) => <option key={o.value} value={o.value}>{o.label}</option>)}
                      </select>
                    </div>
                  )
                }
                const type = field.kind === 'number' ? 'number' : field.kind === 'date' ? 'date' : field.kind === 'time' ? 'time' : 'text'
                return (
                  <div className="schema-list-child" key={field.key}>
                    <div className="schema-list-child-label">{field.label}</div>
                    <div className="schema-list-control-wrap">
                      <input className="schema-input schema-list-control" aria-label={label} type={type} value={raw} disabled={item.disabled}
                        min={field.kind === 'number' ? field.min : undefined} max={field.kind === 'number' ? field.max : undefined}
                        step={field.kind === 'number' ? field.step : undefined} maxLength={field.kind === 'text' ? 80 : undefined}
                        onChange={(e) => editCell(ri, field.key, e.target.value, false)}
                        onBlur={() => { if (field.kind === 'number') finishNumber(ri, field); else commit(rows) }}
                        onKeyDown={(e) => { if (e.key === 'Enter') { e.preventDefault(); (e.currentTarget as HTMLInputElement).blur() } }}
                      />
                      {field.unit && <span className="schema-unit">{field.unit}</span>}
                    </div>
                  </div>
                )
              })}
            </div>
          </div>
        ))}
      </div>
      <div className="schema-list-editor-foot">
        <GlassButton size="sm" material="tinted" className="schema-save bg-[#ff7057] text-white" disabled={item.disabled || full}
          onClick={() => commit([...rows, pluginDefaultRow(item.fields)])}>添加一项</GlassButton>
        {full && <span className="schema-list-limit">已达清单允许的 {item.max_items} 项上限</span>}
      </div>
    </div>
  )
}

export function SchemaPageView({ page, theme, overrides, pendingAction, focusKey, onPatch, onAction, scrollRoot }: Props) {
  const [confirm, setConfirm] = useState<{ action: string; value?: string; label: string; message: string; success?: string } | null>(null)
  const [flashKey, setFlashKey] = useState<string | null>(null)
  useEffect(() => {
    if (!focusKey) return
    const node = document.getElementById(`schema-key-${focusKey}`)
    if (node) {
      node.scrollIntoView({ block: 'center', behavior: 'smooth' })
      setFlashKey(focusKey)
      const timer = window.setTimeout(() => setFlashKey(null), 1800)
      return () => window.clearTimeout(timer)
    }
  }, [focusKey, page.id])
  const runAction = (action: string, value: string | undefined, label: string, confirmText?: string, success?: string) => {
    if (confirmText) setConfirm({ action, value, label, message: confirmText, success })
    else onAction(action, value, { label, success })
  }
  return (
    <>
      {page.sections.map((section, si) => (
        <section key={section.id ?? `${page.id}-${si}`} className="schema-section" data-section-id={section.id ?? `${page.id}-${si}`}>
          <div className="section-label">{section.title}</div>
          {section.hint && <p className="section-hint">{section.hint}</p>}
          <GlassCard className="card schema-card">
            {section.items.map((item, ii) => {
              const key = item.kind !== 'note' && item.kind !== 'stats' && item.kind !== 'action' ? item.key : `${page.id}-${si}-${ii}`
              const flash = flashKey !== null && ('key' in item ? item.key === flashKey : false)
              const wrapProps = { id: item.kind !== 'note' && item.kind !== 'stats' && item.kind !== 'action' ? `schema-key-${item.key}` : undefined, className: `schema-item${ii > 0 ? ' divided' : ''}${flash ? ' schema-flash' : ''}` }
              switch (item.kind) {
                case 'switch': {
                  const value = effective(overrides, item.key, item.value)
                  return (
                    <div key={key} {...wrapProps}>
                      <div className="row schema-row">
                        <div className="row-text">
                          <div className="row-title">{item.label}{item.badge && <span className="schema-chip">{item.badge}</span>}</div>
                          {item.desc && <div className="row-desc">{item.desc}</div>}
                        </div>
                        <div className="row-ctrl"><Switch label="" checked={value} disabled={item.disabled} color="#ff7057" onChange={(v) => onPatch(item.key, v, item.label)} /></div>
                      </div>
                    </div>
                  )
                }
                case 'segmented': {
                  const value = effective(overrides, item.key, item.value)
                  return (
                    <div key={key} {...wrapProps}>
                      <div className="schema-field schema-field-inline">
                        <div className="row-text"><div className="row-title">{item.label}</div>{item.desc && <div className="row-desc">{item.desc}</div>}</div>
                        <div className={`theme-tabs schema-tabs ${theme === 'dark' ? 'tabs-dark' : 'tabs-light'}`}>
                          <GlassTabs aria-label={item.label} value={value} options={item.options} onValueChange={(v) => { if (v !== value && !item.disabled) onPatch(item.key, v, item.label) }} />
                        </div>
                      </div>
                    </div>
                  )
                }
                case 'select': {
                  const value = effective(overrides, item.key, item.value)
                  return (
                    <div key={key} {...wrapProps}>
                      <div className="row schema-row">
                        <div className="row-text"><div className="row-title">{item.label}</div>{item.desc && <div className="row-desc">{item.desc}</div>}</div>
                        <div className="row-ctrl">
                          <GlassSelect label={<span className="sr-only">{item.label}</span>} className="schema-select" value={value} disabled={item.disabled} options={item.options} onValueChange={(v) => { if (v !== null && v !== value) onPatch(item.key, v, item.label) }} />
                        </div>
                      </div>
                    </div>
                  )
                }
                case 'range': {
                  const value = effective(overrides, item.key, item.value)
                  return <div key={key} {...wrapProps}><RangeItem item={item} value={value} onChange={(v) => onPatch(item.key, v, item.label)} /></div>
                }
                case 'number': {
                  const value = effective(overrides, item.key, item.value)
                  return <div key={key} {...wrapProps}><NumberItem item={item} value={value} onChange={(v) => onPatch(item.key, v, item.label)} /></div>
                }
                case 'weekdays': {
                  const value = effective(overrides, item.key, item.value)
                  return <div key={key} {...wrapProps}><WeekdaysItem item={item} value={value} onChange={(v) => onPatch(item.key, v, item.label)} /></div>
                }
                case 'plugin_list': {
                  const value = effective(overrides, item.key, item.value)
                  return <div key={key} {...wrapProps}><PluginListItem item={item} value={value} onChange={(v) => onPatch(item.key, v, item.label)} /></div>
                }
                case 'text': {
                  const value = effective(overrides, item.key, item.value)
                  return <div key={key} {...wrapProps}><TextItem item={item} value={value} onChange={(v) => onPatch(item.key, v, item.label)} /></div>
                }
                case 'action': {
                  const running = Boolean(item.busy)
                  return (
                    <div key={key} {...wrapProps}>
                      <div className="row schema-row">
                        <div className="row-text">
                          <div className="row-title">{item.label}</div>
                          {item.desc && <div className="row-desc">{item.desc}</div>}
                          {item.status && <div className={`schema-status tone-${item.status_tone ?? 'muted'}`} role="status">{item.status}</div>}
                        </div>
                        <div className="row-ctrl">
                          <GlassButton
                            size="sm"
                            material={item.tone === 'primary' ? 'tinted' : 'clear'}
                            className={item.tone === 'primary' ? 'schema-action primary bg-[#ff7057] text-white' : item.tone === 'danger' ? 'schema-action danger' : 'schema-action'}
                            disabled={item.disabled || running || pendingAction === `${item.action}\u0000${item.value ?? ''}`}
                            onClick={() => runAction(item.action, item.value, item.label, item.confirm, item.success)}
                          >
                            {running ? '处理中…' : (item.button ?? item.label)}
                          </GlassButton>
                        </div>
                      </div>
                    </div>
                  )
                }
                case 'note': {
                  return <div key={key} className={`schema-note tone-${item.tone ?? 'muted'}`} role={item.tone === 'danger' ? 'alert' : 'note'}>{item.text}</div>
                }
                case 'stats': {
                  return (
                    <div key={key} className="schema-stats">
                      {item.items.map((s, k) => (
                        <div key={k} className={`schema-stat tone-${s.tone ?? 'muted'}`}>
                          <div className="schema-stat-label">{s.label}</div>
                          <div className="schema-stat-value">{s.value}</div>
                          {s.detail && <div className="schema-stat-detail">{s.detail}</div>}
                        </div>
                      ))}
                    </div>
                  )
                }
                case 'choice_cards': {
                  const value = effective(overrides, item.key, item.value)
                  return (
                    <div key={key} {...wrapProps}>
                      <div className="schema-field">
                        <div className="row-text"><div className="row-title">{item.label}</div>{item.desc && <div className="row-desc">{item.desc}</div>}</div>
                        <div className="schema-choice-grid" style={{ '--schema-cols': item.columns ?? 3 } as React.CSSProperties}>
                          {item.options.map((o) => {
                            const selected = o.value === value
                            return (
                              <button
                                key={o.value}
                                type="button"
                                role="radio"
                                aria-checked={selected}
                                disabled={item.disabled}
                                className={`schema-choice${selected ? ' selected' : ''}`}
                                onClick={() => { if (!selected) onPatch(item.key, o.value, item.label) }}
                              >
                                <span className="schema-choice-mark" aria-hidden />
                                <span className="schema-choice-title">{o.label}{o.badge && <span className="schema-chip ok">{o.badge}</span>}</span>
                                {o.desc && <span className="schema-choice-desc">{o.desc}</span>}
                              </button>
                            )
                          })}
                        </div>
                      </div>
                    </div>
                  )
                }
                case 'list': {
                  return (
                    <div key={key} {...wrapProps}>
                      {item.label && <div className="schema-list-title">{item.label}</div>}
                      {item.desc && <div className="row-desc schema-list-desc">{item.desc}</div>}
                      {item.rows.length === 0 ? <div className="schema-empty">{item.empty ?? '这里还没有内容。'}</div> : (
                        <div className="schema-list">
                          {item.rows.map((row, ri) => (
                            <div className={`schema-list-row${ri > 0 ? ' divided' : ''}`} key={`${row.id}-${ri}`} data-row-id={row.id}>
                              <div className="schema-list-main">
                                <div className="schema-list-heading">
                                  {row.active !== undefined && <span className={`schema-dot${row.active ? ' on' : ''}`} aria-hidden />}
                                  <span className="schema-list-name">{row.title}</span>
                                  {(row.tone === 'ok' || row.tone === 'warn' || row.tone === 'error') && <span className={`schema-chip tone-${row.tone}`}>{row.tone === 'ok' ? '正常' : row.tone === 'warn' ? '需留意' : '异常'}</span>}
                                  {row.meta && <span className="schema-list-meta">{row.meta}</span>}
                                </div>
                                {row.subtitle && <div className="schema-list-sub">{row.subtitle}</div>}
                              </div>
                              {row.actions && row.actions.length > 0 && (
                                <div className="schema-list-actions">
                                  {row.actions.map((a) => (
                                    <GlassButton
                                      key={`${a.action}-${a.value ?? ''}-${a.label}`}
                                      size="sm"
                                      material="clear"
                                      className={`schema-list-btn${a.tone === 'primary' ? ' primary' : a.tone === 'danger' ? ' danger' : ''}`}
                                      disabled={a.disabled || a.busy || pendingAction === `${a.action}\u0000${a.value ?? ''}`}
                                      onClick={() => runAction(a.action, a.value, `${a.label}：${row.title}`, a.confirm, a.success)}
                                    >
                                      {a.busy ? '处理中…' : a.label}
                                    </GlassButton>
                                  ))}
                                </div>
                              )}
                            </div>
                          ))}
                        </div>
                      )}
                    </div>
                  )
                }
                default:
                  return null
              }
            })}
          </GlassCard>
        </section>
      ))}
      {confirm && (
        <div className="schema-modal-backdrop" role="presentation" onMouseDown={(e) => { if (e.target === e.currentTarget) setConfirm(null) }}>
          <div className="schema-modal" role="alertdialog" aria-modal="true" aria-label={confirm.label}>
            <div className="schema-modal-icon" aria-hidden>!</div>
            <h3>{confirm.label}</h3>
            <p>{confirm.message}</p>
            <div className="schema-modal-actions">
              <GlassButton size="sm" material="clear" onClick={() => setConfirm(null)}>取消</GlassButton>
              <GlassButton size="sm" material="tinted" className="bg-[#ff7057] text-white" onClick={() => { const c = confirm; setConfirm(null); onAction(c.action, c.value, { label: c.label, success: c.success }) }}>确认</GlassButton>
            </div>
          </div>
        </div>
      )}
    </>
  )
}
