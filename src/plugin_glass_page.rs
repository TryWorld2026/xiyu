//! 插件页的玻璃宿主适配：全部读写经由 LocalPlugins 的既有校验、持久化与权限路径。
//! 本模块由 spike/local.rs 作为子模块纳入；不直接访问文件系统来绕过安装/授权流程。
use super::*;
use crate::plugin_setting_catalog;
#[cfg(windows)]
use crate::christmas_desktop::{self, RendererStatus, SnowAction, SnowOptions};

pub(crate) const PAGE_ID: &str = "plugins";
pub(crate) const ACTION: &str = "plugin_glass_action";
const KEY_QUERY: &str = "plugin_glass.query";
const KEY_PANE: &str = "plugin_glass.pane";
const KEY_SOURCE: &str = "plugin_glass.market_source";
const KEY_SORT: &str = "plugin_glass.sort";
const KEY_SOURCE_URL: &str = "plugin_glass.source_url";
const KEY_SOURCE_IP: &str = "plugin_glass.source_ip";
const KEY_SOURCE_SECRET: &str = "plugin_glass.source_secret:";
const KEY_SOURCE_CLEAR: &str = "plugin_glass.source_clear:";
const KEY_REFRESH: &str = "plugin_glass.refresh_minutes:";
const KEY_CHRISTMAS_SWITCH: &str = "plugin_glass.christmas.switch:";
const KEY_CHRISTMAS_OPTION: &str = "plugin_glass.christmas.option:";
const KEY_CHRISTMAS_LEVEL: &str = "plugin_glass.christmas.level:";

/// 只存在于宿主内存的玻璃页交互状态。秘密值不序列化、不进入 Schema。
pub(crate) struct State {
    pane: String,
    query: String,
    market_official: bool,
    sort: String,
    market_filter: String,
    selected_market: Option<(bool, String)>,
    selected_plugin: Option<String>,
    source_plugin: Option<String>,
    source_url: String,
    source_ip: String,
    source_secrets: BTreeMap<String, String>,
    source_clears: BTreeSet<String>,
    source_file: Option<PathBuf>,
    local_candidate: Option<(PathBuf, Package)>,
    import_candidate: Option<(String, PathBuf)>,
    notice: String,
}
impl Default for State {
    fn default() -> Self {
        Self {
            pane: "installed".into(), query: String::new(), market_official: cfg!(test),
            sort: "featured".into(), market_filter: "all".into(), selected_market: None, selected_plugin: None,
            source_plugin: None, source_url: String::new(), source_ip: String::new(),
            source_secrets: BTreeMap::new(), source_clears: BTreeSet::new(), source_file: None, local_candidate: None,
            import_candidate: None, notice: String::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schema_containers_are_complete() {
        let mut page = json!({"id":"plugins","sections":[
            {"id":"a","title":"A","items":[{"kind":"list","key":"x"},{"kind":"choice_cards","key":"y"}]}
        ]});
        normalize_schema(&mut page);
        let items = page["sections"][0]["items"].as_array().unwrap();
        assert!(items[0]["rows"].as_array().is_some_and(Vec::is_empty));
        assert!(items[1]["options"].as_array().is_some_and(Vec::is_empty));
    }
}

fn action(value: impl Into<String>, label: &str) -> Value {
    json!({"kind":"action","action":ACTION,"value":value.into(),"label":label})
}
fn with_confirm(mut item: Value, confirm: impl Into<String>) -> Value {
    if let Some(object) = item.as_object_mut() { object.insert("confirm".into(), Value::String(confirm.into())); }
    item
}
fn text_item(key: &str, label: &str, desc: &str, value: &str) -> Value {
    json!({"kind":"text","key":key,"label":label,"desc":desc,"value":value})
}
fn secret_item(key: &str, label: &str, desc: &str) -> Value {
    // secret 字段由渲染器保持空值并在离开/保存后清空内存。
    json!({"kind":"text","key":key,"label":label,"desc":desc,"value":"","secret":true,"placeholder":"输入凭据后点击保存","max_length":2048})
}
fn note(text: impl Into<String>, tone: &str) -> Value { json!({"kind":"note","text":text.into(),"tone":tone}) }
fn readonly_item(label: &str, value: &str) -> Value {
    // settingsInfo 是宿主只读投影，不能伪装成可编辑字段（否则会产生必然失败的 patch）。
    note(format!("{label}：{value}"), "info")
}
fn section(id: &str, title: &str, items: Vec<Value>) -> Value {
    json!({"id":id,"title":title,"items":items})
}

fn flag_name(flag: &str) -> &'static str {
    match flag {
        "card" => "写入待办/日历卡片", "calendar.marker" => "标注日历日期", "quota.source" => "提供额度来源",
        "quota.read" => "读取你逐项共享的只读 AI 额度快照", "status.page" => "拥有独立状态页",
        "status.canvas" => "在状态页自绘画布", "island.pinned" => "在岛体常驻显示内容并响应操作",
        "action" => "响应你的点击与表单操作", "timer" => "定时刷新", "storage" => "保存私有数据",
        "apps.launch" => "启动你逐个授权的本机应用", "browser.open" => "在浏览器打开链接",
        "event" => "接收宿主事件", "notice" => "发布通知", "file.drop" => "接收拖入文件",
        "navigation.goto" => "请求跳转到页面", "selection.read" => "读取选中文本（需全局快捷键授权）",
        "codex.tasks" => "打开 Codex 任务（需单独授权）", "input.state" => "读取输入法状态",
        "appearance.material" => "GPU 材质（需屏幕捕获授权）", "appearance.skin" => "替换皮肤",
        "appearance.icon" => "替换图标", "appearance.pet" => "替换宠物素材", "appearance.font" => "替换字体",
        "appearance.lyrics" => "替换歌词样式", "navigation.shortcuts" => "提供快捷入口",
        "mail.view" => "邮件视图", "wireless.receivers" => "无线设备兼容包", _ => "插件能力",
    }
}

fn permissions(manifest: &Manifest) -> String {
    let mut lines = Vec::new();
    for capability in &manifest.capabilities {
        lines.push(format!("• {}", flag_name(capability)));
    }
    if !manifest.capabilities.contains(&String::from("action")) && manifest.permissions.values().any(|v| v.as_str() == Some("loopback")) {
        lines.push("• 访问你授权的本机数据源".into());
    }
    #[cfg(windows)]
    {
        if manifest.network.is_some() || manifest.https_post() { lines.push("• 连接声明的主机读取网络数据；是否授权、密钥与内网地址由你决定".into()); }
        if !manifest.write_sources.is_empty() { lines.push("• 向你授权的本机接口发送 POST 动作；不是任意网络写权限".into()); }
        if manifest.loopback_bearer { lines.push("• 本机动作可能使用你保存的配对凭据".into()); }
        if manifest.material.is_some() { lines.push("• GPU 材质启用时捕获岛体背后的屏幕像素，仅用于渲染；需要一次性明确授权".into()); }
    }
    if manifest.source_file_optional { lines.push("• 可选读取由你明确授权的单个普通本地文件".into()); }
    if manifest.is_page_shortcuts() { lines.push("• 提供导航快捷入口并读取对应页面名称".into()); }
    if manifest.file_drop.is_some() { lines.push("• 接收你拖入的文件（由宿主限制大小和类型）".into()); }
    if !manifest.data.is_empty() { lines.push(format!("• 使用随包只读数据（{} 个文件）", manifest.data.len())); }
    if lines.is_empty() { lines.push("• 未声明额外外部权限".into()); }
    lines.join("\n")
}

fn market_status_label(status: market_state::MarketStatus) -> &'static str {
    match status {
        market_state::MarketStatus::Install => "可安装", market_state::MarketStatus::Update => "可更新",
        market_state::MarketStatus::Installed => "已安装", market_state::MarketStatus::OtherSource => "已从其他来源安装",
        market_state::MarketStatus::Unavailable => "当前不可用", market_state::MarketStatus::Revoked => "该版本已撤回",
    }
}

impl LocalPlugins {
    fn glass_note(&mut self, text: impl Into<String>) { self.glass.notice = text.into(); }
    fn glass_error(&mut self, error: impl std::fmt::Display) { self.glass.notice = format!("{error}"); }

    fn nav_section(&self) -> Value {
        json!({"id":"plugin-glass-nav","title":"插件管理","items":[{"kind":"choice_cards","key":KEY_PANE,"label":"位置","value":self.glass.pane,
            "options":[{"value":"installed","label":"已安装"},{"value":"market","label":"插件集市"},{"value":"local","label":"导入本地插件"}],"desc":"所有插件管理都在此处完成。"}]})
    }

    /// 玻璃插件页：不输出任何经典设置跳转；所有数据来自已校验的记录与集市目录。
    pub(crate) fn glass_page(&self) -> Value {
        let mut sections = vec![self.nav_section()];
        if !self.glass.notice.is_empty() {
            sections.push(section("plugin-glass-notice","操作结果",vec![note(self.glass.notice.clone(),"info")]));
        }
        if let Some((name, version)) = self.market_file_update() {
            sections.push(section("plugin-glass-file-review","更新需要确认",vec![
                note(format!("{name} v{version} 的新版本新增或修改了文件读取能力。更新会替换程序，保留原版本的数据与设置；不会自动获得任何文件访问权。接受后仍需在插件设置中另行选择并授权文件；取消则保持旧版本与数据不变。"),"warn"),
                action("pending_update:decline","取消更新，保留旧版本"),
                action("pending_update:accept","接受更新（文件权限仍为空）"),
            ]));
        }
        match self.glass.pane.as_str() {
            "market" => self.glass_market_sections(&mut sections),
            "local" => self.glass_local_sections(&mut sections),
            _ => self.glass_installed_sections(&mut sections),
        }
        let mut page = json!({"id":PAGE_ID,"title":"插件","subtitle":"管理已安装插件、权限、设置与本地数据。危险操作都会先说明后果并再次确认。","sections":sections});
        normalize_schema(&mut page);
        page
    }

    fn glass_installed_sections(&self, sections: &mut Vec<Value>) {
        let mut rows = Vec::new();
        for (id, record) in &self.records {
            let Some(package) = &record.package else { continue };
            let manifest = &package.manifest;
            if manifest.id != *id { continue; }
            let error = self.errors.get(id);
            let mut subtitle = format!("{} · v{} · {}", manifest.author, manifest.version, if record.enabled { "运行中" } else { "已停用" });
            if record.market_revoked { subtitle.push_str(" · 已撤回"); }
            if error.is_some() { subtitle.push_str(" · 运行错误"); }
            let mut row_actions = vec![
                json!({"action":ACTION,"value":format!("open_plugin:{id}"),"label":"设置","tone":"primary"})
            ];
            if record.market_revoked && !record.from_market { /* still allow settings/repair */ }
            if self.market_update(id).is_some() {
                row_actions.push(json!({"action":ACTION,"value":format!("update_plugin:{id}"),"label":"更新","tone":"primary"}));
            }
            if let Some(task) = &self.glass.import_candidate.as_ref().filter(|(p, _)| p == id) {
                let _ = task;
                row_actions.push(with_confirm(
                    json!({"action":ACTION,"value":"confirm_storage_import","label":"确认恢复数据","tone":"danger"}),
                    "将用已选择的备份整块替换此插件的当前私有数据；现有数据会丢失且不可撤销。请确认备份属于同一插件和数据版本。",
                ));
            }
            rows.push(json!({"id":id,"title":manifest.name,"subtitle":subtitle,"meta":format!("{} · {}", id, manifest.runtime),
                "tone":if error.is_some() || record.market_revoked { "error" } else if record.enabled { "ok" } else { "warn" }, "actions":row_actions}));
        }
        let mut items: Vec<Value> = Vec::new();
        if rows.is_empty() { items.push(note("还没有已安装的插件。可以前往插件集市，或在“导入本地插件”中选择本地 plugin.json。","info")); }
        else { items.push(json!({"kind":"list","key":"plugin-glass-installed","rows":rows,"empty":"还没有已安装的插件。"})); }
        items.push(action("pick_local","从本地 plugin.json 导入"));
        sections.push(section("plugin-glass-installed","已安装",items));
        if let Some(invalid) = self.glass_invalid_section() { sections.push(invalid); }

        let Some(id) = self.glass.selected_plugin.as_deref() else { return };
        let Some(record) = self.records.get(id).filter(|r| r.package.is_some()) else {
            sections.push(section("plugin-glass-missing","插件详情",vec![note("该插件已不在已安装列表中。","warn")]));
            return;
        };
        self.glass_plugin_detail(sections, id, record);
    }

    fn glass_invalid_section(&self) -> Option<Value> {
        if self.invalid.is_empty() { return None; }
        let rows: Vec<Value> = self.invalid.iter().map(|id| json!({
            "id":id,
            "title":id,
            "subtitle":"启动时校验失败，已停止运行；记录仍占用此插件 ID。",
            "meta":"失效安装记录",
            "tone":"error",
            "actions":[with_confirm(
                json!({"action":ACTION,"value":format!("forget_invalid:{id}"),"label":"移除失效记录","tone":"danger"}),
                format!("只会删除 {id} 留下的失效安装记录文件，不会删除其他插件或集市条目。移除后可从可信来源重新安装；若该插件仍有私有数据，重新安装不会自动恢复授权。"),
            )]
        })).collect();
        Some(section("plugin-glass-invalid","需要处理的安装记录",vec![
            note("这些记录没有通过启动校验，因此不会运行。先移除失效记录，再从集市或可信本地清单重新安装；不要把它当作仍可安全启用的插件。","warn"),
            json!({"kind":"list","key":"plugin-glass-invalid-list","rows":rows,"empty":"没有失效记录。"}),
        ]))
    }

    fn glass_plugin_detail(&self, sections: &mut Vec<Value>, id: &str, record: &Record) {
        let package = record.package.as_ref().unwrap();
        let manifest = &package.manifest;
        let mut header = vec![
            json!({"kind":"stats","items":[
                {"label":"版本","value":manifest.version},{"label":"运行环境","value":manifest.runtime},
                {"label":"状态","value":if record.enabled {"运行中"} else {"已停用"},"tone":if record.enabled {"ok"} else {"warn"}},
                {"label":"归属","value":manifest.owner}
            ]}),
        ];
        if let Some(error) = self.errors.get(id) { header.push(note(format!("最近一次运行错误：{error}"),"danger")); }
        #[cfg(windows)]
        if record.market_revoked { header.push(note("当前版本已被集市撤回。宿主已停用该版本；请安装更新版本（若提供），或卸载。","danger")); }
        let enable_confirm = if manifest.is_material() && !record.enabled {
            "启用此 GPU 材质插件将允许它读取岛体背后的屏幕画面用于渲染。这涉及屏幕内容隐私；仅在你信任该插件时授权。"
        } else { "" };
        let toggle = json!({"kind":"switch","key":format!("plugin_toggle:{id}"),"label":"启用插件","desc":if manifest.is_material() {"GPU 材质需要屏幕捕获授权；停用不会删除数据。"} else {"宿主校验后才会运行；停用不会删除私有数据与授权。"},"value":record.enabled});
        // 删除/停用开关不交给非白名单 patch，使用下方显式按钮，避免误把未知键当成字段。
        let _ = toggle;
        let enable_action = if record.enabled { action(format!("disable_plugin:{id}"), "停用插件") } else if manifest.is_material() {
            with_confirm(action(format!("enable_plugin:{id}"), "授权屏幕捕获并启用"), enable_confirm)
        } else { action(format!("enable_plugin:{id}"), "启用插件") };
        header.push(enable_action);
        if self.market_update(id).is_some() {
            header.push(with_confirm(action(format!("update_plugin:{id}"), "更新到集市新版本"), format!("将下载并验证新版本 {}。更新会替换程序；原数据与设置按兼容规则保留。若新版本新增文件读取权限，会暂停并再次要求你确认，不会静默授权。", self.market_update(id).map(|x| x.1).unwrap_or_default())));
        }
        header.push(with_confirm(action(format!("uninstall:{id}:keep"), "卸载并保留数据"), format!("将停用并卸载 {id}。保留本地私有数据与设置以便以后重装；运行授权和集市/数据源授权会失效，数据不会上传。")));
        header.push(with_confirm(action(format!("uninstall:{id}:purge"), "彻底卸载并删除数据"), format!("将永久删除 {id} 的程序、私有存储、设置、保存的凭据、数据源授权、应用授权和额度共享设置。此操作不可恢复。")));
        header.push(action("close_plugin","关闭详情"));
        sections.push(section("plugin-glass-detail",&format!("{} 详情",manifest.name),header));
        sections.push(section("plugin-glass-permissions","权限与数据边界",vec![note(permissions(manifest),"info")]));
        let mut setting_items = Vec::new();
        for field in &manifest.settings {
            #[cfg(windows)]
            if manifest.id == christmas_desktop::PLUGIN_ID && matches!(field.key.as_str(), "desktop-snow" | "island-snow") {
                continue;
            }
            let current = record.values.get(&field.key).unwrap_or(&field.default);
            setting_items.extend(self.glass_field_item(id, field, current));
        }
        if !setting_items.is_empty() {
            setting_items.push(note("文本在离开输入框或按 Enter 后提交；事项列表的增删与条目修改由宿主逐项校验并立即保存。","info"));
            sections.push(section("plugin-glass-settings","插件设置",setting_items));
        }
        if let Some(extra) = self.glass_source_sections(id, record) { sections.extend(extra); }
        if let Some(extra) = self.glass_capability_sections(id, record) { sections.extend(extra); }
        #[cfg(windows)]
        if let Some(extra) = self.glass_christmas_section(id, record) { sections.push(extra); }
        if let Some(extra) = self.glass_settings_info_sections(record) { sections.extend(extra); }
    }

    #[cfg(windows)]
    fn glass_christmas_section(&self, id: &str, record: &Record) -> Option<Value> {
        let package = record.package.as_ref()?;
        if package.manifest.id != christmas_desktop::PLUGIN_ID { return None; }
        let (desktop, island) = self.christmas_switches();
        let options = christmas_desktop::external_options().unwrap_or_else(SnowOptions::load);
        let status = christmas_desktop::external_status();
        let effects = self.christmas_effects().0;
        let mut items = vec![note(
            "这里控制内置圣诞桌面的实时选项与互动；改动会写入桌面设置，只有插件启用、独立状态页开启且渲染器就绪时才会实际显示。互动按钮只把请求交给渲染器，不代表动作已经完成。",
            "info",
        )];
        items.push(note(format!(
            "插件：{}；渲染器：{}；铲雪车：{}；当前互动：{}",
            if record.enabled { "已启用" } else { "已停用" },
            if status.ready { "已就绪" } else { "未就绪（可能未启用或启动中）" },
            if status.plow { "进行中" } else { "未开始" },
            if status.playing { "进行中" } else { "无" },
        ), if effects { "ok" } else { "warn" }));

        items.push(json!({"kind":"switch","key":format!("{KEY_CHRISTMAS_SWITCH}{id}:desktop"),"label":"桌面落雪","desc":"飘雪、窗沿积雪和桌面装饰。关闭后所有互动动作都会停止。","value":desktop}));
        items.push(json!({"kind":"switch","key":format!("{KEY_CHRISTMAS_SWITCH}{id}:island"),"label":"汐屿积雪","desc":"雪沿随岛体的形状与停靠位置变化。","value":island}));
        for (key,label,desc,value) in [
            ("pause", "暂停下雪", "暂时收起桌面特效，保留现有积雪。", options.paused),
            ("accumulate", "地面与窗沿积雪", "关闭后雪花继续飘落，但不再累积。", options.accumulate),
            ("fullscreen", "全屏时自动隐藏", "对应屏幕进入全屏时隐藏桌面特效。", options.hide_fullscreen),
            ("high_fps", "高帧率", "随刷新率和绘制负载调节；关闭后最高 30 帧/秒。", options.high_fps),
            ("tree", "圣诞树", "在桌面摆放可以摇雪的树。", options.tree),
            ("lights", "圣诞灯串", "点亮桌面边缘。", options.lights),
            ("snowman", "戴帽雪人", "显示桌面自带的雪人。", options.snowman),
            ("plow_breaks", "铲雪车可撞散雪人", "开车经过雪人时把它撞成散雪。", options.plow_breaks),
        ] {
            items.push(json!({"kind":"switch","key":format!("{KEY_CHRISTMAS_OPTION}{id}:{key}"),"label":label,"desc":desc,"value":value}));
        }
        for (key,label,value,choices) in [
            ("snow","雪量",options.intensity,&["小雪","中雪","大雪","暴风雪"][..]),
            ("wind","风力",options.wind,&["无风","微风","阵风"][..]),
            ("depth","积雪厚度",options.depth,&["薄","标准","厚","特厚"][..]),
        ] {
            let options: Vec<Value> = choices.iter().enumerate()
                .map(|(index,label)| json!({"value":index.to_string(),"label":label})).collect();
            items.push(json!({"kind":"select","key":format!("{KEY_CHRISTMAS_LEVEL}{id}:{key}"),"label":label,"desc":"按档位调整并立即保存。","value":value.to_string(),"options":options}));
        }

        let mut actions: Vec<(&str,&str,SnowAction)> = vec![
            ("reset_tree","圣诞树靠右下角",SnowAction::ResetTree),
            ("move_tree","拖动圣诞树",SnowAction::MoveTree),
            ("move_decorations","挪动装饰",SnowAction::MoveDecorations),
            ("shake_tree","摇一摇树",SnowAction::ShakeTree),
            ("roll","滚一个雪球",SnowAction::Roll),
            ("start_plow","开铲雪车",SnowAction::StartPlow),
            ("clear_snow","清除积雪",SnowAction::ClearSnow),
            ("clear_snowmen","收起手堆的雪人",SnowAction::ClearSnowmen),
            ("cancel_play","取消当前互动",SnowAction::CancelPlay),
        ];
        if status.plow {
            actions.extend([
                ("left","向左铲",SnowAction::Left),
                ("right","向右铲",SnowAction::Right),
                ("stop_plow","收起铲雪车",SnowAction::StopPlow),
            ]);
        }
        for (name,label,snow_action) in actions {
            let allowed = christmas_action_allowed(effects, &options, status, snow_action);
            let mut item = action(format!("christmas_action:{id}:{name}"), label);
            if !allowed {
                item["disabled"] = json!(true);
                item["status"] = json!("当前不可用：需要插件启用、桌面落雪开启、渲染器就绪，并满足暂停/铲雪/互动状态条件。");
            }
            items.push(item);
        }
        items.push(note("清除积雪、清雪人和复位圣诞树可以重复执行；“取消互动”“收起铲雪车”只在对应状态出现。设置失败时不会显示成功提示。","info"));
        Some(section("plugin-glass-christmas","圣诞桌面",items))
    }

    fn glass_field_item(&self, id: &str, field: &Field, current: &str) -> Vec<Value> {
        let key = format!("plugin_field:{id}:{}", field.key);
        let label = field.label.as_str();
        let minmax = || (field.min.map(f64::from), field.max.map(f64::from));
        match field.kind.as_str() {
            "text" => vec![json!({"kind":"text","key":key,"label":label,"desc":if field.multiline.is_some_and(|v| v) {"最多 80 个字符，支持多行；修改后点击保存提交。"} else {"最多 80 个字符；离开输入框或按 Enter 保存。"},"value":current,"textarea":field.multiline.unwrap_or(false),"max_length":80})],
            "date" => vec![json!({"kind":"text","key":key,"label":label,"desc":"格式：年-月-日，例如 2026-12-31。","value":current,"placeholder":"2026-12-31","max_length":10})],
            "time" => vec![json!({"kind":"text","key":key,"label":label,"desc":"24 小时制，格式 时:分，例如 09:30。","value":current,"placeholder":"09:30","max_length":5})],
            "switch" => vec![json!({"kind":"switch","key":key,"label":label,"desc":"由插件宿主校验并应用。","value":current == "true"})],
            "choice" => {
                let mut options: Vec<Value> = field.choices.as_ref().into_iter().flatten().map(|c| json!({"value":c.value,"label":c.label})).collect();
                if id == "daozai.days" && field.key == "pinned_day" {
                    options = vec![json!({"value":"","label":"自动选择"}),json!({"value":"nearest","label":"最近的日子"})];
                    // 保留清单已经声明的具体日子选项，去重。
                    for c in field.choices.as_ref().into_iter().flatten() {
                        if !options.iter().any(|o| o["value"] == c.value) { options.push(json!({"value":c.value,"label":c.label})); }
                    }
                }
                vec![json!({"kind":"choice_cards","key":key,"label":label,"desc":"选择后由宿主校验并应用。","value":current,"options":options})]
            }
            "number" => {
                let (min, max) = minmax();
                let lo = min.unwrap_or(-1_000_000.0); let hi = max.unwrap_or(if lo >= 0.0 { lo + 100.0 } else { lo + 1_000_000.0 });
                let step = field.step.map(f64::from).filter(|v| *v > 0.0).unwrap_or(1.0);
                let mut item = json!({"kind":"number","key":key,"label":label,"desc":"按插件声明的范围、步进与精度校验；离开输入框或按 Enter 保存。","value":current.parse::<f64>().unwrap_or(lo),"min":lo,"max":hi,"step":step});
                if let Some(unit) = &field.unit { item["unit"] = json!(unit); }
                vec![item]
            }
            "timezone" => {
                let mut options: Vec<Value> = plugin_setting_catalog::timezone_cities("").map(|c| json!({"value":c.zone,"label":format!("{} · {}",c.city,c.region)})).collect();
                if !current.is_empty() && !options.iter().any(|o| o["value"] == current) { options.push(json!({"value":current,"label":current})); }
                dedup_options(&mut options);
                vec![json!({"kind":"select","key":key,"label":label,"desc":"IANA 时区；留空恢复默认。","value":current,"options":options})]
            }
            "icon" => vec![json!({"kind":"select","key":key,"label":label,"desc":"从应用提供的图标集中选择。","value":current,"options":plugin_setting_catalog::ICONS.iter().map(|i| json!({"value":i.name,"label":i.label})).collect::<Vec<_>>()})],
            "color" => vec![json!({"kind":"select","key":key,"label":label,"desc":"从应用提供的强调色中选择。","value":current,"options":plugin_setting_catalog::COLORS.iter().map(|c| json!({"value":c.name,"label":c.label})).collect::<Vec<_>>()})],
            "weekdays" => vec![json!({"kind":"weekdays","key":key,"label":label,"desc":"按星期选择；留空表示不限制星期。","value":current})],
            "list" => {
                let mut children = Vec::new();
                for child in field.item.as_deref().unwrap_or(&[]) {
                    let default = child.default.as_str();
                    let mut entry = json!({"key":child.key,"label":child.label,"kind":child.kind,"default":default,"options":[]});
                    match child.kind.as_str() {
                        "choice" => { entry["options"] = json!(child.choices.as_ref().into_iter().flatten().map(|c| json!({"value":c.value,"label":c.label})).collect::<Vec<_>>()); }
                        "timezone" => { entry["options"] = json!(plugin_setting_catalog::timezone_cities("").map(|c| json!({"value":c.zone,"label":format!("{} · {}",c.city,c.region)})).collect::<Vec<_>>()); }
                        "icon" => { entry["options"] = json!(plugin_setting_catalog::ICONS.iter().map(|i| json!({"value":i.name,"label":i.label})).collect::<Vec<_>>()); }
                        "color" => { entry["options"] = json!(plugin_setting_catalog::COLORS.iter().map(|c| json!({"value":c.name,"label":c.label})).collect::<Vec<_>>()); }
                        _ => {}
                    }
                    for name in ["min","max","step","unit","precision"] { if let Some(v) = child_json_value(child, name) { entry[name] = v; } }
                    children.push(entry);
                }
                let max_items = field.max_items.unwrap_or(1);
                vec![json!({"kind":"plugin_list","key":key,"label":label,"desc":format!("最多 {max_items} 项；逐项校验，增删与修改立即保存。"),"value":current,"fields":children,"max_items":max_items})]
            }
            _ => vec![note(format!("字段“{label}”声明了未知类型，宿主不会猜测或放宽校验；请让插件作者更新清单。"),"warn")],
        }
    }

    fn glass_local_sections(&self, sections: &mut Vec<Value>) {
        let mut items = vec![note("仅从你主动选择的本地 plugin.json 读取；安装前宿主会校验清单、资源、脚本/材质限制。网络包不能借此绕过集市无线设备限制。","info"), action("pick_local","选择本地 plugin.json…")];
        if let Some((path, package)) = &self.glass.local_candidate {
            let manifest = &package.manifest;
            let existing = self.records.get(&manifest.id).filter(|r| r.package.is_some());
            let mut review = vec![
                json!({"kind":"stats","items":[{"label":"插件","value":manifest.name},{"label":"ID","value":manifest.id},{"label":"版本","value":manifest.version},{"label":"作者","value":manifest.author}]}),
                note(format!("所选文件：{}",path.display()),"info"),
                note(format!("将获得的能力：\n{}",permissions(manifest)),"warn"),
            ];
            if let Some(old) = existing {
                review.push(note(format!("覆盖警告：已存在 {}（v{}，{}）。确认后将先停用并卸载旧版本、保留其私有数据与设置，再安装所选文件；若所选文件与旧插件不同、版本回退或校验失败，可能无法继续运行。仅从可信来源导入。",old.package.as_ref().unwrap().manifest.name,old.package.as_ref().unwrap().manifest.version,if old.enabled {"运行中"} else {"已停用"}),"danger"));
            }
            if manifest.is_material() { review.push(note("这是 GPU 材质插件：安装不会立即授权；启用时还必须明确同意读取岛体背后的屏幕画面。","warn")); }
            #[cfg(windows)]
            if !manifest.network.is_none() || !manifest.write_sources.is_empty() { review.push(note("网络/动作数据源授权不会随安装自动获得；请在安装后的设置中另行配置并授权。","info")); }
            review.push(with_confirm(action("confirm_local","确认安装所选插件"), format!("确认从本地文件 {} 安装 {} v{}？安装不等于启用；首次安装默认停用，覆盖已有版本会替换程序并保留数据结构。",path.display(),manifest.name,manifest.version)));
            review.push(action("cancel_local","取消并清除选择"));
            items.extend(review);
        } else if let Some((id, _)) = &self.glass.import_candidate {
            items.push(note(format!("已选择插件 {id} 的备份文件，请回到“已安装”点击“确认恢复数据”。"),"info"));
        }
        sections.push(section("plugin-glass-local","导入本地插件",items));
    }

    fn glass_market_sections(&self, sections: &mut Vec<Value>) {
        #[cfg(windows)]
        {
            let online = cfg!(test) && self.glass.market_official;
            let view = if online { market_state::MarketView::Online } else { market_state::MarketView::Local };
            let mut source_options = vec![json!({"value":"local","label":"本地集市目录"})];
            if cfg!(test) { source_options.insert(0, json!({"value":"official","label":"官方集市"})); }
            let source_desc = if cfg!(test) { "官方集市需要联网同步索引；本地集市读取你选择的 catalog.json，离线可用。" } else { "当前版本不接入在线插件集市；可加载自己信任的本地 catalog.json，离线管理插件。" };
            let mut controls = vec![json!({"kind":"choice_cards","key":KEY_SOURCE,"label":"集市来源","value":if online {"official"} else {"local"},"desc":source_desc,"options":source_options})];
            controls.extend([
                json!({"kind":"text","key":KEY_QUERY,"label":"搜索集市","desc":"按名称、作者、ID 或简介搜索，输入后失去焦点或按 Enter 应用。","value":self.glass.query,"placeholder":"搜索插件…","max_length":80}),
                json!({"kind":"select","key":KEY_SORT,"label":"排序","value":self.glass.sort,"options":[{"value":"featured","label":"推荐优先"},{"value":"downloads","label":"下载最多"},{"value":"favorites","label":"收藏最多"},{"value":"name","label":"按名称"}]}),
                json!({"kind":"choice_cards","key":"plugin_glass.filter","label":"筛选","value":self.glass.market_filter,"options":[{"value":"all","label":"全部"},{"value":"official","label":"官方推荐"},{"value":"favorites","label":"我的收藏"},{"value":"updatable","label":"可更新"}]}),
                action("refresh_market","刷新集市目录"),
                action("pick_refresh_catalog","选择新的本地 catalog.json"),
            ]);
            if online || self.market_catalog(false).is_some() {
                controls.push(action("sync_view","同步/重新读取当前集市"));
            }
            if self.market_busy() {
                controls.push(note("集市正在下载、校验或准备安装。切勿中途退出；可在下方取消当前任务。","info"));
                if let Some(id) = self.market_job_id() { controls.push(action(format!("cancel_market:{id}"), "取消当前安装/更新任务")); }
            }
            if self.market_view_syncing(view) { controls.push(note("正在后台同步集市索引…","info")); }
            if let Some(error) = self.market_view_error(view) { controls.push(note(format!("集市目录读取失败：{error}"),"danger")); }
            sections.push(section("plugin-glass-market-controls","发现与搜索",controls));
            let Some(catalog) = self.market_view_catalog(view) else {
                sections.push(section("plugin-glass-market-empty","集市目录",vec![note(if online {"尚未取得官方目录。请检查网络后点击“刷新集市目录”。"} else {"尚未加载本地集市目录。点击上方“选择新的本地 catalog.json”。"},"info")]));
                return;
            };
            let mut entries: Vec<&market::Entry> = catalog.entries.iter().filter(|entry| {
                let text = self.glass.query.trim().to_lowercase();
                if !text.is_empty() {
                    let desc = entry.presentation.as_ref().and_then(|p| p.description.as_deref()).unwrap_or("");
                    if !format!("{} {} {} {} {} {}",entry.name,entry.author,entry.id,entry.version,desc,entry.sha256).to_lowercase().contains(&text) { return false; }
                }
                match self.glass.market_filter.as_str() {
                    "official" => entry.presentation.as_ref().is_some_and(|p| p.official),
                    "favorites" => self.is_favorite(&entry.id),
                    "updatable" => self.market_status(&catalog,entry) == market_state::MarketStatus::Update,
                    _ => true,
                }
            }).collect();
            self.sort_market_entries(&catalog, &mut entries);
            let mut rows = Vec::new();
            for entry in entries.iter().take(300) {
                let status = self.market_status(&catalog,entry);
                let mut subtitle = entry.presentation.as_ref().and_then(|p| p.description.clone()).unwrap_or_else(|| format!("{} · {}",entry.author,entry.version));
                if subtitle.chars().count() > 160 { subtitle = subtitle.chars().take(159).collect::<String>() + "…"; }
                let mut meta = format!("v{} · {} · {}",entry.version,market_status_label(status),if self.is_favorite(&entry.id) {"已收藏"} else {"未收藏"});
                if let Some(p) = &entry.presentation {
                    if p.official { meta.push_str(" · 官方推荐"); }
                    if let Some(n) = p.downloads { meta.push_str(&format!(" · 下载 {n}")); }
                    if let Some(n) = p.favorites { meta.push_str(&format!(" · 收藏 {n}")); }
                }
                let tone = match status { market_state::MarketStatus::Revoked => "error", market_state::MarketStatus::Update => "warn", market_state::MarketStatus::Installed => "ok", _ => "info" };
                let mut actions = vec![json!({"action":ACTION,"value":format!("open_market:{}:{}",if self.glass.market_official {1} else {0},entry.id),"label":"详情"})];
                actions.push(json!({"action":ACTION,"value":format!("favorite:{}:{}",if self.glass.market_official {1} else {0},entry.id),"label":if self.is_favorite(&entry.id) {"取消收藏"} else {"收藏"}}));
                if matches!(status,market_state::MarketStatus::Install | market_state::MarketStatus::Update) {
                    actions.push(with_confirm(json!({"action":ACTION,"value":format!("install_market:{}:{}",if self.glass.market_official {1} else {0},entry.id),"label":if status == market_state::MarketStatus::Update {"更新"} else {"安装"},"tone":"primary"}), self.market_install_confirm(&catalog,entry,status)));
                }
                rows.push(json!({"id":entry.id,"title":entry.name,"subtitle":subtitle,"meta":meta,"tone":tone,"actions":actions}));
            }
            if rows.len() == 300 { rows.push(json!({"id":"__more","title":"仅显示前 300 项","subtitle":"请使用搜索缩小范围。","actions":[]})); }
            let empty = if self.glass.query.trim().is_empty() { "目录为空。" } else { "没有匹配搜索与筛选的插件。" };
            sections.push(section("plugin-glass-market-list","浏览插件",vec![json!({"kind":"list","key":"plugin-glass-market","rows":rows,"empty":empty})]));
            if let Some((official,id)) = &self.glass.selected_market {
                if *official == self.glass.market_official {
                    if let Some(entry) = catalog.entries.iter().find(|e| e.id == *id) {
                        let status = self.market_status(&catalog,entry);
                        let mut detail = vec![json!({"kind":"stats","items":[
                            {"label":"版本","value":entry.version},{"label":"作者","value":entry.author},{"label":"大小","value":format!("{} KiB",entry.size/1024)},{"label":"状态","value":market_status_label(status),"tone":if status==market_state::MarketStatus::Revoked {"error"} else {"info"}}
                        ]})];
                        if let Some(p)=&entry.presentation {
                            if let Some(d)=&p.description { detail.push(note(d.clone(),"info")); }
                            if let Some(date)=&p.updated_on { detail.push(note(format!("更新于 {date}"),"info")); }
                            if let Some(m)=&p.maintainer { detail.push(note(format!("维护者：{m}"),"info")); }
                        }
                        detail.push(note(format!("包校验摘要（SHA-256）：{}\n所有者：{}",entry.sha256,entry.owner().unwrap_or("未声明")),"info"));
                        detail.push(note("权限审阅：安装时宿主会下载插件包，并校验目录条目、SHA-256、清单与声明权限。安装不会自动授予任何权限；屏幕捕获、文件、网络数据源、本机动作、逐账号额度、设备状态、Codex 任务与本机应用启动均需在安装后单独授权。", "warn"));
                        if status == market_state::MarketStatus::Revoked { detail.push(note("这个版本已被集市撤回，宿主会停用对应版本。请勿继续使用；等待安全更新，如无更新请卸载。","danger")); }
                        if status == market_state::MarketStatus::OtherSource { detail.push(note("相同 ID 已从其他来源安装；集市不会覆盖非集市版本。如需接管请先在已安装中卸载。","warn")); }
                        if let Some((over,version)) = self.market_update(&entry.id) { if over == *official { detail.push(note(format!("已安装版本可更新到 v{version}。"),"info")); } }
                        let flag = if *official {1} else {0};
                        if matches!(status,market_state::MarketStatus::Install | market_state::MarketStatus::Update) {
                            detail.push(with_confirm(json!({"action":ACTION,"value":format!("install_market:{flag}:{}",entry.id),"label":if status == market_state::MarketStatus::Update {"确认更新"} else {"确认安装"},"tone":"primary"}),self.market_install_confirm(&catalog,entry,status)));
                        }
                        if status == market_state::MarketStatus::Installed || status == market_state::MarketStatus::OtherSource {
                            detail.push(action(format!("open_plugin:{}",entry.id),"管理已安装插件"));
                        }
                        detail.push(action(format!("favorite:{flag}:{}",entry.id),if self.is_favorite(&entry.id) {"取消收藏"} else {"收藏"}));
                        detail.push(action("close_market","关闭详情"));
                        sections.push(section("plugin-glass-market-detail",&format!("{} 详情",entry.name),detail));
                    }
                }
            }
        }
        #[cfg(not(windows))]
        {
            sections.push(section("plugin-glass-market-unavailable","插件集市",vec![note("当前平台不提供插件集市与脚本安装；已安装插件仍可查看设置。","info")]));
        }
    }

}

fn dedup_options(options: &mut Vec<Value>) {
    let mut seen = BTreeSet::new();
    options.retain(|option| seen.insert(String::from(option["value"].as_str().unwrap_or_default())));
}

/// 前端把 `kind:"list"` 当作行编辑器，要求 rows 一定是数组；插件声明与旧投影
/// 都可能漏字段。返回前统一补齐容器，避免单个坏 item 让整页空白。
fn normalize_schema(value: &mut Value) {
    match value {
        Value::Array(items) => { for item in items { normalize_schema(item); } }
        Value::Object(object) => {
            if object.get("kind").and_then(Value::as_str) == Some("list") && !object.get("rows").is_some_and(Value::is_array) {
                object.insert("rows".into(), Value::Array(Vec::new()));
            }
            if object.get("kind").and_then(Value::as_str) == Some("plugin_list") {
                if !object.get("fields").is_some_and(Value::is_array) { object.insert("fields".into(), Value::Array(Vec::new())); }
                if let Some(fields) = object.get_mut("fields").and_then(Value::as_array_mut) {
                    for field in fields {
                        if let Some(field) = field.as_object_mut() {
                            if !field.get("options").is_some_and(Value::is_array) { field.insert("options".into(), Value::Array(Vec::new())); }
                        }
                    }
                }
            }
            if matches!(object.get("kind").and_then(Value::as_str),Some("choice_cards"|"select"|"segmented")) && !object.get("options").is_some_and(Value::is_array) {
                object.insert("options".into(), Value::Array(Vec::new()));
            }
            if object.get("kind").and_then(Value::as_str) == Some("stats") && !object.get("items").is_some_and(Value::is_array) {
                object.insert("items".into(), Value::Array(Vec::new()));
            }
            if object.contains_key("sections") && !object.get("sections").is_some_and(Value::is_array) {
                object.insert("sections".into(), Value::Array(Vec::new()));
            }
            for child in object.values_mut() { normalize_schema(child); }
        }
        _ => {}
    }
}

#[cfg(windows)]
fn christmas_action_allowed(effects: bool, options: &SnowOptions, status: RendererStatus, action: SnowAction) -> bool {
    if !effects || !status.ready { return false; }
    match action {
        SnowAction::ClearSnow | SnowAction::ClearSnowmen | SnowAction::ResetTree => true,
        SnowAction::StopPlow => status.plow,
        SnowAction::CancelPlay => status.playing,
        _ if options.paused => false,
        SnowAction::ShakeTree | SnowAction::MoveTree => options.tree,
        SnowAction::Roll => options.accumulate && !status.plow,
        SnowAction::Left | SnowAction::Right => status.plow,
        _ => true,
    }
}

fn child_json_value(child: &Field, name: &str) -> Option<Value> {
    serde_json::to_value(child).ok()?.get(name).cloned().filter(|value| !value.is_null())
}

impl LocalPlugins {
    fn sort_market_entries(&self, _catalog: &market::Catalog, entries: &mut Vec<&market::Entry>) {
        fn downloads(entry: &market::Entry) -> u64 { entry.presentation.as_ref().and_then(|p| p.downloads).unwrap_or(0) }
        fn favorites(entry: &market::Entry) -> u64 { entry.presentation.as_ref().and_then(|p| p.favorites).unwrap_or(0) }
        fn featured(entry: &market::Entry) -> bool { entry.presentation.as_ref().is_some_and(|p| p.official) }
        match self.glass.sort.as_str() {
            "name" => entries.sort_by(|a,b| a.name.to_lowercase().cmp(&b.name.to_lowercase())),
            "downloads" => entries.sort_by(|a,b| downloads(b).cmp(&downloads(a))),
            "favorites" => entries.sort_by(|a,b| favorites(b).cmp(&favorites(a))),
            _ => entries.sort_by(|a,b| {
                featured(b).cmp(&featured(a))
                    .then_with(|| downloads(b).cmp(&downloads(a)))
                    .then_with(|| favorites(b).cmp(&favorites(a)))
                    .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            }),
        }
    }

    fn market_install_confirm(&self, catalog: &market::Catalog, entry: &market::Entry, status: market_state::MarketStatus) -> String {
        let verb = if status == market_state::MarketStatus::Update { "更新" } else { "安装" };
        let mut text = format!("确认从{}集市{verb}「{}」v{}？\n将从 {} 下载插件包，校验目录条目、SHA-256、清单和声明权限后{verb}；{verb}不等于启用。", if catalog.is_official() {"官方"} else {"本地测试"}, entry.name, entry.version, entry.author);
        text.push_str("\n\n权限不会因安装全部自动生效：屏幕捕获、文件、网络数据源、本机动作、逐账号额度、设备状态、Codex 任务与本机应用启动均需要在设置中单独授权。");
        if status == market_state::MarketStatus::Update { text.push_str("\n更新会替换当前程序；数据与设置按版本兼容规则保留。若新版本新增文件访问，将暂停并要求再次确认。"); }
        text
    }

    fn reset_glass_source(&mut self, id: &str) {
        self.glass.source_plugin = Some(String::from(id));
        self.glass.source_url.clear(); self.glass.source_ip.clear();
        self.glass.source_secrets.clear(); self.glass.source_clears.clear(); self.glass.source_file = None;
        if let Some(record) = self.records.get(id) {
            if let Some(grant) = record.source_grant() {
                match grant {
                    SourceGrant::File(_) => {}
                    SourceGrant::Loopback(url) => self.glass.source_url = url.clone(),
                    #[cfg(windows)]
                    SourceGrant::LoopbackActions { url, .. } => self.glass.source_url = url.clone(),
                    #[cfg(windows)]
                    SourceGrant::Https { url } | SourceGrant::HttpsPost { url } => self.glass.source_url = url.clone(),
                    #[cfg(windows)]
                    SourceGrant::HttpsPrivate { url, .. } => self.glass.source_url = url.clone(),
                    #[cfg(windows)]
                    SourceGrant::HttpsSources { .. } => {}
                }
            } else if let Some(network) = record.package.as_ref().and_then(|p| p.manifest.network.as_ref()) {
                if let Some(url) = &network.url { self.glass.source_url = url.clone(); }
            }
        }
    }

    #[cfg(windows)]
    fn glass_source_sections(&self, id: &str, record: &Record) -> Option<Vec<Value>> {
        let kind = record.source_kind()?;
        let manifest = &record.package.as_ref()?.manifest;
        let active = self.glass.source_plugin.as_deref() == Some(id);
        let granted = record.source_grant().is_some();
        let mut items = vec![note(match kind {
            SourceKind::File => "只读取你明确授权的一个普通本地 UTF-8 文件，每次最多 128 KiB；不支持网络路径、快捷方式或重解析点。撤销立即停止读取。",
            SourceKind::Loopback if !manifest.write_sources.is_empty() => "只可向你授权的本机回环 HTTP 接口发送清单列出的 POST 动作，不是任意网络写权限。授权绑定当前地址、路径与声明的凭据。",
            SourceKind::Loopback => "只可读取你授权的本机回环 HTTP 只读接口（127.0.0.1 / ::1 / localhost）。",
            SourceKind::Https => "从你授权的 HTTPS 数据源读取。请核对域名与凭据换票说明；撤销会清除保存的密钥并停止访问。",
        }, "info")];
        if granted { items.push(note("当前已有数据源授权。重新授权替换范围；撤销删除该数据源保存的密钥。","ok")); }
        match kind {
            SourceKind::File => {
                if let Some(SourceGrant::File(path)) = record.source_grant() { items.push(note(format!("已授权只读文件：{}",path.display()),"info")); }
                if active && self.glass.source_file.is_some() {
                    let path = self.glass.source_file.as_ref().unwrap();
                    items.push(note(format!("待授权文件：{}",path.display()),"warn"));
                    items.push(with_confirm(action(format!("confirm_source_file:{id}"),"确认只读授权此文件"), format!("允许 {id} 读取所选文件 {}？文件内容可能被插件发送到其声明允许的位置。仅选择你愿让该插件处理的数据。",path.display())));
                    items.push(action(format!("cancel_source_file:{id}"),"取消文件选择"));
                } else { items.push(action(format!("pick_source_file:{id}"),"选择要授权的本地文件…")); }
            }
            SourceKind::Loopback | SourceKind::Https => {
                let url = if active { self.glass.source_url.clone() } else { record.source_grant().and_then(|g| match g {
                    SourceGrant::Loopback(url) => Some(url.clone()),
                    #[cfg(windows)] SourceGrant::LoopbackActions { url, .. } | SourceGrant::Https { url } | SourceGrant::HttpsPost { url } | SourceGrant::HttpsPrivate { url, .. } => Some(url.clone()),
                    _ => None,
                }).unwrap_or_else(|| manifest.network.as_ref().and_then(|n| n.url.clone()).unwrap_or_default()) };
                items.push(json!({"kind":"text","key":KEY_SOURCE_URL,"label":if kind == SourceKind::Loopback {"本机接口地址"} else {"HTTPS 数据源地址"},"desc":"完整地址（<=2048 字符）；本机只允许回环 HTTP，HTTPS 只允许插件声明且宿主验证的主机。","value":url,"placeholder":if kind == SourceKind::Loopback {"http://127.0.0.1:端口/路径"} else {"https://example.invalid/path"},"max_length":2048}));
                if kind == SourceKind::Https {
                    let ip = if active { self.glass.source_ip.as_str() } else { "" };
                    items.push(text_item(KEY_SOURCE_IP,"内网 IP（仅在需要时填写）","留空用正常地址；私有 IPv4/IPv6 必须属于声明域名并经宿主解析验证，防 DNS 重绑定。",&ip));
                    if let Some(network) = &manifest.network {
                        let slots: Vec<(String,String,String)> = network.credential_slots().map(|(slot,c)| (String::from(slot),c.label.clone(),c.header.clone())).collect();
                        for (slot,label,header) in slots {
                            items.push(secret_item(&format!("{KEY_SOURCE_SECRET}{slot}"),&label,&format!("通过 {header} 发送；已存密钥不回显，留空沿用同目标授权。若声明 exchange，密钥还可能发往插件指定的换票地址，请先核对插件来源。")));
                            if granted {
                                items.push(json!({"kind":"switch","key":format!("{KEY_SOURCE_CLEAR}{slot}"),"label":format!("清除已保存的{label}"),"desc":"下次授权时删除系统凭据存储中的旧值；新填写的密钥优先于清除。","value":self.glass.source_clears.contains(&slot)}));
                            }
                        }
                        if manifest.attribution.is_some() { items.push(note("插件声明数据归属，宿主随数据展示来源标签；归属文本不是应用背书。","info")); }
                        if let Some(seconds) = record.source_refresh_seconds {
                            items.push(json!({"kind":"number","key":format!("{KEY_REFRESH}{id}"),"label":"数据源刷新间隔","desc":"分钟；宿主按插件声明范围再次校验。","value":f64::from(seconds)/60.0,"min":1.0,"max":10080.0,"step":1.0,"unit":"分钟"}));
                        }
                    }
                }
                if !manifest.write_sources.is_empty() {
                    items.push(note(format!("允许的本机动作：{}",manifest.write_sources.iter().map(|s| format!("{} → {}",s.key,s.path)).collect::<Vec<_>>().join("、")),"info"));
                    if manifest.loopback_bearer {
                        items.push(secret_item(&format!("{KEY_SOURCE_SECRET}{}",source_write::SECRET_SLOT),"本机配对凭据","仅发送到获授权的本机动作地址；留空沿用已保存凭据，不回显。"));
                        if granted {
                            items.push(json!({"kind":"switch","key":format!("{KEY_SOURCE_CLEAR}{}",source_write::SECRET_SLOT),"label":"清除已保存的本机配对凭据","desc":"下次授权时删除系统凭据存储中的旧值；清除后本机动作可能无法通过配对校验。","value":self.glass.source_clears.contains(source_write::SECRET_SLOT)}));
                        }
                    }
                }
                items.push(with_confirm(action(format!("grant_source:{id}"),if granted {"重新授权数据源"} else {"授权数据源访问"}), format!("授权 {id} 使用填写的{}？仅限清单声明范围；错误地址或范围会被宿主拒绝。新密钥将存入系统凭据存储且不回显。",if kind == SourceKind::Loopback {"本机动作/只读接口"} else {"HTTPS 主机"})));
            }
        }
        if granted { items.push(with_confirm(action(format!("revoke_source:{id}"),"撤销数据源授权"), format!("撤销 {id} 的数据源授权立即停止读取/动作并删除该数据源保存的密钥；历史私有数据不会自动清除。"))); }
        Some(vec![section("plugin-glass-source","数据源与授权",items)])
    }
    #[cfg(not(windows))]
    fn glass_source_sections(&self, _id: &str, _record: &Record) -> Option<Vec<Value>> { None }

    #[cfg(windows)]
    fn glass_capability_sections(&self, id: &str, record: &Record) -> Option<Vec<Value>> {
        let manifest = &record.package.as_ref()?.manifest;
        let mut items = Vec::new();
        if manifest.has_capability("island.pinned") {
            let on = self.pinned.order.iter().any(|item| item == id);
            items.push(note(format!("岛上常驻：{}。开启后参与岛体收起轮播，可能展示插件输出。",if on {"已开启"} else {"未开启"}),"info"));
            items.push(action(format!("pinned:{id}:{}",if on {"off"} else {"on"}),if on {"关闭岛上常驻"} else {"开启岛上常驻"}));
        }
        if manifest.owner == "status" && manifest.is_status_page() {
            items.push(note(format!("独立状态页：{}。关闭后不再展示该插件状态页。",if record.status_page_disabled {"已关闭"} else {"已开启"}),"info"));
            items.push(action(format!("status_page:{id}:{}",if record.status_page_disabled {"on"} else {"off"}),if record.status_page_disabled {"开启状态页"} else {"关闭状态页"}));
        }
        if manifest.has_capability("quota.read") {
            let mut rows = Vec::new();
            for account in &self.quota_accounts {
                let allowed = record.quota_accounts.contains(&account.id);
                rows.push(json!({"id":account.id,"title":account.name.clone(),"subtitle":if allowed {"已允许读取该账号的只读额度摘要（方案、窗口、重置时间与汇总，不含凭据与对话）"} else {"未共享；仅可授予只读摘要"},"tone":if allowed {"warn"} else {"info"},"actions":[if allowed {
                    with_confirm(json!({"action":ACTION,"value":format!("quota:{id}:revoke:{}",account.id),"label":"撤销共享"}),format!("撤销 {id} 对账号“{}”额度的读取？此后不再获得更新，插件已保存或展示的历史数据不会自动删除。",account.name))
                } else {
                    json!({"action":ACTION,"value":format!("quota:{id}:allow:{}",account.id),"label":"允许只读共享"})
                }]}));
            }
            items.push(note("AI 额度共享逐账号授权且只读；不交出登录凭据，不允许修改账号。账号管理在应用 AI 额度页完成，本页只做共享授权。","info"));
            if rows.is_empty() { items.push(note("当前没有可共享的 AI 额度账号。请在应用额度设置添加/启用账号后返回。","info")); }
            else { items.push(json!({"kind":"list","key":format!("plugin-quota-{id}"),"rows":rows,"empty":"没有可共享账号。"})); }
        }
        if manifest.has_capability("apps.launch") {
            let mut rows = Vec::new();
            for (key, grant) in &record.launch_apps {
                rows.push(json!({"id":key,"title":grant.name.clone(),"subtitle":format!("仅可无参数启动；目标：{}",grant.target.display()),"meta":"用户逐个选择的 EXE/无参快捷方式","tone":"warn","actions":[
                    json!({"action":ACTION,"value":format!("launch_app:{id}:{key}"),"label":"立即启动"}),
                    with_confirm(json!({"action":ACTION,"value":format!("remove_app:{id}:{key}"),"label":"撤销授权"}),format!("撤销 {id} 启动应用“{}”的权限？此后插件不能再用此授权启动它。",grant.name))
                ]}));
            }
            items.push(note("本机应用启动由你逐个选择并授权，每个插件最多 8 个；插件只能使用宿主随机 ID，不能指定任意路径或参数。","info"));
            if rows.is_empty() { items.push(note("尚未授权任何本机应用。","info")); }
            else { items.push(json!({"kind":"list","key":format!("plugin-apps-{id}"),"rows":rows,"empty":"尚未授权。"})); }
            if record.launch_apps.len() < 8 { items.push(action(format!("pick_app:{id}"),"选择并授权本机应用（EXE/无参快捷方式）…")); }
        }
        if manifest.has_capability("codex.tasks") {
            let on = record.codex_tasks_granted;
            items.push(note(format!("Codex 任务授权：{}。允许插件建议打开既有 Codex 任务/会话，不授予命令执行、账号或额外文件访问。",if on {"已授权"} else {"未授权"}),"info"));
            items.push(if on { with_confirm(action(format!("grant_codex:{id}:off"),"撤销 Codex 任务授权"),format!("撤销 {id} 打开 Codex 任务的授权？撤销后点击插件内任务将不再打开 Codex。")) } else { action(format!("grant_codex:{id}:on"),"授权打开 Codex 任务") });
        }
        if record.subscribes_to(EventName::DeviceUse) {
            let on = record.device_use_granted;
            items.push(note(format!("摄像头/麦克风占用状态授权：{}。仅读取是否占用，不读取画面或声音。",if on {"已授权"} else {"未授权"}),"info"));
            items.push(action(format!("grant_device:{id}:{}",if on {"off"} else {"on"}),if on {"撤销设备状态授权"} else {"授权读取摄像头/麦克风占用状态"}));
        }
        if manifest.has_capability("selection.read") {
            let current = match record.selection_shortcut { Some(plugin_selection::Shortcut::CtrlAltT) => "ctrl_alt_t", Some(plugin_selection::Shortcut::CtrlTab) => "ctrl_tab", None => "" };
            items.push(note("划词仅在按下授权快捷键后读取当前选中文本；同时只能一个插件持有。Ctrl+Tab 可能抢占应用切页，冲突时选择 Ctrl+Alt+T 或撤销。","warn"));
            items.push(json!({"kind":"choice_cards","key":format!("plugin_glass.shortcut:{id}"),"label":"划词快捷键授权","value":current,"options":[{"value":"","label":"不授权"},{"value":"ctrl_alt_t","label":"Ctrl+Alt+T"},{"value":"ctrl_tab","label":"Ctrl+Tab"}]}));
        }
        if manifest.has_capability("storage") {
            items.push(note("备份只含本插件数据与版本；恢复仅接受同 ID、同 dataVersion、合法且 <=256 KiB 的 JSON。恢复会整块替换当前私有数据，不可撤销。","warn"));
            items.push(action(format!("storage_export:{id}"),"导出私有数据备份…"));
            if self.glass.import_candidate.as_ref().is_some_and(|(pid,_)| pid == id) {
                let path = self.glass.import_candidate.as_ref().unwrap().1.clone();
                items.push(with_confirm(action(format!("confirm_storage_import:{id}"),"确认恢复并替换当前私有数据"),format!("将用备份 {} 整块替换 {id} 的当前私有数据；现有数据丢失且不可撤销。ID 与数据版本必须匹配，凭据与设置不在备份中。",path.display())));
                items.push(action(format!("cancel_storage_import:{id}"),"取消恢复"));
            } else { items.push(action(format!("storage_import:{id}"),"选择备份并恢复私有数据…")); }
        }
        if items.is_empty() { None } else { Some(vec![section("plugin-glass-grants","授权、共享与数据",items)]) }
    }
    #[cfg(not(windows))]
    fn glass_capability_sections(&self, _id: &str, _record: &Record) -> Option<Vec<Value>> { None }

    fn glass_settings_info_sections(&self, record: &Record) -> Option<Vec<Value>> {
        let package = record.package.as_ref()?;
        let sections = package.manifest.settings_info.as_ref()?;
        let rows = package.settings_info_rows().ok()?;
        let mut out = Vec::new();
        for (index,(meta,rows)) in sections.iter().zip(rows).enumerate() {
            let meta = serde_json::to_value(meta).ok()?;
            let title = meta["title"].as_str()?;
            let mut items = Vec::new();
            if let Some(description) = meta["description"].as_str() { items.push(note(String::from(description),"info")); }
            if rows.is_empty() { items.push(note("暂无条目。","info")); }
            for (label,value) in rows.iter().take(256) { items.push(readonly_item(label,value)); }
            out.push(section(&format!("plugin-glass-info-{index}"),title,items));
        }
        Some(out)
    }
}

impl LocalPlugins {
    pub(crate) fn glass_patch(&mut self, key: &str, value: &Value) -> Result<()> {
        match key {
            KEY_QUERY => {
                let text = value.as_str().ok_or_else(|| fail("搜索内容必须是文本"))?;
                self.glass.query = text.chars().take(80).collect();
                return Ok(());
            }
            KEY_PANE => {
                let pane = value.as_str().ok_or_else(|| fail("插件页位置无效"))?;
                if !matches!(pane,"installed"|"market"|"local") { return Err(fail("插件页位置无效")); }
                self.glass.pane = String::from(pane);
                return Ok(());
            }
            KEY_SOURCE => {
                let source = value.as_str().or_else(|| value.as_bool().map(|b| if b {"official"} else {"local"})).ok_or_else(|| fail("集市来源无效"))?;
                if matches!(source, "official" | "true") && !cfg!(test) {
                    return Err(fail("当前版本未接入在线插件集市，请使用本地集市目录。"));
                }
                self.glass.market_official = match source { "official"|"true"=>true, "local"|"false"=>false, _=>return Err(fail("集市来源无效")) };
                self.glass.selected_market = None;
                return Ok(());
            }
            KEY_SORT => {
                let sort = value.as_str().ok_or_else(|| fail("排序方式无效"))?;
                if !matches!(sort,"featured"|"downloads"|"favorites"|"name") { return Err(fail("排序方式无效")); }
                self.glass.sort = String::from(sort);
                return Ok(());
            }
            "plugin_glass.filter" => {
                let filter = value.as_str().ok_or_else(|| fail("筛选方式无效"))?;
                if !matches!(filter,"all"|"official"|"favorites"|"updatable") { return Err(fail("筛选方式无效")); }
                self.glass.market_filter = String::from(filter);
                return Ok(());
            }
            KEY_SOURCE_URL => {
                let text = value.as_str().ok_or_else(|| fail("数据源地址必须是文本"))?;
                self.glass.source_url = text.chars().take(2048).collect();
                return Ok(());
            }
            KEY_SOURCE_IP => {
                let text = value.as_str().ok_or_else(|| fail("内网地址必须是文本"))?;
                self.glass.source_ip = text.chars().take(64).collect();
                return Ok(());
            }
            _ => {}
        }
        if let Some(slot) = key.strip_prefix(KEY_SOURCE_SECRET) {
            let secret = value.as_str().ok_or_else(|| fail("数据源凭据必须是文本"))?;
            if secret.chars().count() > 2048 || secret.chars().any(char::is_control) { return Err(fail("数据源凭据过长或含控制字符")); }
            if secret.is_empty() { self.glass.source_secrets.remove(slot); }
            else {
                self.glass.source_secrets.insert(String::from(slot), String::from(secret));
                self.glass.source_clears.remove(slot);
            }
            return Ok(());
        }
        if let Some(slot) = key.strip_prefix(KEY_SOURCE_CLEAR) {
            let clear = value.as_bool().ok_or_else(|| fail("清除凭据开关必须是布尔值"))?;
            if clear {
                // 清除与“填写新值”互斥：用户选择清除时丢弃尚未提交的新值。
                self.glass.source_secrets.remove(slot);
                self.glass.source_clears.insert(String::from(slot));
            } else {
                self.glass.source_clears.remove(slot);
            }
            return Ok(());
        }
        if let Some(id) = key.strip_prefix(KEY_REFRESH) {
            let minutes = value.as_f64().or_else(|| value.as_str().and_then(|s| s.trim().parse::<f64>().ok())).ok_or_else(|| fail("刷新间隔必须是数字"))?;
            if !minutes.is_finite() || minutes < 1.0 || minutes > 10080.0 { return Err(fail("刷新间隔必须在 1 到 10080 分钟之间")); }
            let seconds = (minutes * 60.0).round() as u32;
            return self.web_save_field(id, source_https::REFRESH_FIELD, &Value::String(seconds.to_string()));
        }
        #[cfg(windows)]
        if let Some(rest) = key.strip_prefix(KEY_CHRISTMAS_SWITCH) {
            let (id,which) = rest.rsplit_once(':').ok_or_else(|| fail("圣诞桌面开关无效"))?;
            if id != christmas_desktop::PLUGIN_ID { return Err(fail("圣诞桌面开关只能用于内置圣诞插件")); }
            let on = value.as_bool().ok_or_else(|| fail("圣诞桌面开关必须是布尔值"))?;
            let (desktop,island) = self.christmas_switches();
            self.set_christmas_switches(
                if which == "desktop" { on } else { desktop },
                if which == "island" { on } else { island },
            )?;
            self.glass.notice = format!("已{}。",if on {"开启对应圣诞桌面效果"} else {"关闭对应圣诞桌面效果"});
            return Ok(());
        }
        #[cfg(windows)]
        if let Some(rest) = key.strip_prefix(KEY_CHRISTMAS_OPTION) {
            let (id,field) = rest.rsplit_once(':').ok_or_else(|| fail("圣诞桌面选项无效"))?;
            if id != christmas_desktop::PLUGIN_ID { return Err(fail("圣诞桌面选项只能用于内置圣诞插件")); }
            let on = value.as_bool().ok_or_else(|| fail("圣诞桌面选项必须是布尔值"))?;
            let mut options = christmas_desktop::external_options().unwrap_or_else(SnowOptions::load);
            match field {
                "pause" => options.paused = on,
                "accumulate" => options.accumulate = on,
                "fullscreen" => options.hide_fullscreen = on,
                "high_fps" => options.high_fps = on,
                "tree" => options.tree = on,
                "lights" => options.lights = on,
                "snowman" => options.snowman = on,
                "plow_breaks" => options.plow_breaks = on,
                _ => return Err(fail("未知的圣诞桌面选项")),
            }
            if !christmas_desktop::publish_external_options(options) { return Err(fail("圣诞桌面设置写入失败，未显示成功")); }
            self.glass.notice = "圣诞桌面选项已保存；渲染器会在下一帧读取。".into();
            return Ok(());
        }
        #[cfg(windows)]
        if let Some(rest) = key.strip_prefix(KEY_CHRISTMAS_LEVEL) {
            let (id,field) = rest.rsplit_once(':').ok_or_else(|| fail("圣诞桌面档位无效"))?;
            if id != christmas_desktop::PLUGIN_ID { return Err(fail("圣诞桌面档位只能用于内置圣诞插件")); }
            let level = value.as_u64().or_else(|| value.as_str().and_then(|s| s.parse().ok())).ok_or_else(|| fail("圣诞桌面档位必须是数字"))? as u8;
            let mut options = christmas_desktop::external_options().unwrap_or_else(SnowOptions::load);
            match field {
                "snow" if level <= 3 => options.intensity = level,
                "wind" if level <= 2 => options.wind = level,
                "depth" if level <= 3 => options.depth = level,
                "snow" | "wind" | "depth" => return Err(fail("圣诞桌面档位超出允许范围")),
                _ => return Err(fail("未知的圣诞桌面档位")),
            }
            if !christmas_desktop::publish_external_options(options) { return Err(fail("圣诞桌面档位保存失败，未显示成功")); }
            self.glass.notice = "圣诞桌面档位已保存；渲染器会在下一帧读取。".into();
            return Ok(());
        }
        if let Some(id) = key.strip_prefix("plugin_glass.shortcut:") {
            let shortcut = match value.as_str().unwrap_or("") {
                "" => None, "ctrl_alt_t" => Some(plugin_selection::Shortcut::CtrlAltT),
                "ctrl_tab" => Some(plugin_selection::Shortcut::CtrlTab), _ => return Err(fail("划词快捷键授权值无效")),
            };
            return self.set_selection_shortcut(id, shortcut);
        }
        if let Some(rest) = key.strip_prefix("plugin_field:") {
            let (id, field) = rest.split_once(':').ok_or_else(|| fail("插件设置键无效"))?;
            if !valid_id(id) { return Err(fail("插件 ID 无效")); }
            return self.web_save_field(id, field, value);
        }
        Err(fail("未知的插件玻璃设置键，没有回退到经典页"))
    }

    #[cfg(windows)]
    fn glass_pick_one(&self, title: &str) -> Result<Option<PathBuf>> {
        Ok(crate::system::pick_files_for(title,false)?.into_iter().next())
    }

    pub(crate) fn glass_action(&mut self, value: &str) -> Result<()> {
        let (op, rest) = value.split_once(':').unwrap_or((value, ""));
        match op {
            "nav" => {
                if !matches!(rest,"installed"|"market"|"local") { return Err(fail("插件页位置无效")); }
                self.glass.pane = String::from(rest);
                self.glass.notice.clear();
                if rest == "local" { self.glass.import_candidate = None; }
                #[cfg(windows)]
                if rest == "market" && !self.glass.market_official && self.market_catalog(false).is_none() {
                    self.glass.notice = "尚未选择测试集市，请点击“选择新的本地 catalog.json”。".into();
                }
                Ok(())
            }
            "close_market" => { self.glass.selected_market = None; Ok(()) }
            "forget_invalid" => {
                if rest.is_empty() || !valid_id(rest) { return Err(fail("失效插件 ID 无效")); }
                self.remove_invalid(rest)?;
                self.glass.notice = format!("已移除失效安装记录 {rest}；其他插件和其数据未受影响。请从可信来源重新安装。");
                Ok(())
            }
            "open_market" => {
                #[cfg(windows)]
                {
                    let (flag,id) = rest.split_once(':').ok_or_else(|| fail("集市条目无效"))?;
                    let official = match flag { "1"=>true, "0"=>false, _=>return Err(fail("集市来源无效")) };
                    if official && !cfg!(test) { return Err(fail("当前版本未接入在线插件集市")); }
                    let catalog = self.market_catalog(official).ok_or_else(|| fail("当前集市目录尚未加载"))?;
                    if !catalog.entries.iter().any(|e| e.id == id) { return Err(fail("该插件已不在当前集市目录中，请刷新后重试")); }
                    self.glass.market_official = official;
                    self.glass.selected_market = Some((official,String::from(id)));
                    Ok(())
                }
                #[cfg(not(windows))] { let _ = rest; Err(fail("当前平台不提供插件集市")) }
            }
            "refresh_market" | "sync_view" => {
                #[cfg(windows)]
                {
                    let online = cfg!(test) && self.glass.market_official;
                    let view = if online { market_state::MarketView::Online } else { market_state::MarketView::Local };
                    self.load_market_view(view,true)?;
                    self.poll_market();
                    self.glass.notice = if online {"已请求刷新官方集市目录；同步在后台完成。"} else {"已重新读取本地集市目录。"}.into();
                    Ok(())
                }
                #[cfg(not(windows))] { Err(fail("当前平台不提供插件集市")) }
            }
            "poll_market" => {
                #[cfg(windows)] { self.poll_market(); Ok(()) }
                #[cfg(not(windows))] { Ok(()) }
            }
            "pick_test_catalog" | "pick_refresh_catalog" => {
                #[cfg(windows)]
                {
                    if self.market_busy() { return Err(fail("请等待当前集市操作完成")); }
                    let Some(path) = self.glass_pick_one("选择集市 catalog.json")? else { return Ok(()); };
                    if !path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("json")) { return Err(fail("请选择集市目录的 catalog.json")); }
                    self.set_market_catalog(&path)?;
                    self.glass.market_official = false; self.glass.selected_market = None; self.glass.pane = "market".into();
                    self.glass.notice = format!("已切换并校验本地测试集市：{}",path.display());
                    Ok(())
                }
                #[cfg(not(windows))] { Err(fail("当前平台不提供插件集市")) }
            }
            "favorite" => {
                #[cfg(windows)]
                {
                    let (flag,id) = rest.split_once(':').ok_or_else(|| fail("收藏条目无效"))?;
                    let catalog = self.market_catalog(flag == "1").ok_or_else(|| fail("当前集市目录尚未加载"))?;
                    let entry = catalog.entries.iter().find(|e| e.id == id).ok_or_else(|| fail("该插件已不在当前集市目录中"))?;
                    let saved = !self.is_favorite(id);
                    self.set_favorite(entry,saved)?;
                    self.glass.notice = format!("已{}收藏：{}",if saved {"添加"} else {"取消"},entry.name);
                    Ok(())
                }
                #[cfg(not(windows))] { let _ = rest; Err(fail("当前平台不提供插件集市")) }
            }
            "install_market" => {
                #[cfg(windows)]
                {
                    let (flag,id) = rest.split_once(':').ok_or_else(|| fail("集市条目无效"))?;
                    let official = match flag { "1"=>true, "0"=>false, _=>return Err(fail("集市来源无效")) };
                    if official && !cfg!(test) { return Err(fail("当前版本未接入在线插件集市")); }
                    if self.market_busy() { return Err(fail("当前已有集市任务，请等待完成或先取消")); }
                    self.market_action(official,id)?;
                    self.poll_market();
                    self.glass.notice = "已开始下载、完整性与权限校验；完成后方可启用。".into();
                    Ok(())
                }
                #[cfg(not(windows))] { let _ = rest; Err(fail("当前平台不提供插件集市")) }
            }
            "cancel_market" => {
                #[cfg(windows)] { if rest.is_empty() { return Err(fail("缺少任务 ID")); } self.cancel_market(rest); self.poll_market(); self.glass.notice="已请求取消当前集市任务；不会据此清理已校验安装的插件。".into(); Ok(()) }
                #[cfg(not(windows))] { Ok(()) }
            }
            "pending_update" => {
                #[cfg(windows)]
                {
                    let accept = match rest { "accept"=>true, "decline"=>false, _=>return Err(fail("更新决定无效")) };
                    self.resolve_market_file_update(accept);
                    self.glass.notice = self.notice.clone();
                    Ok(())
                }
                #[cfg(not(windows))] { let _ = rest; Ok(()) }
            }
            "christmas_action" => {
                #[cfg(windows)]
                {
                    let (id,name) = rest.rsplit_once(':').ok_or_else(|| fail("圣诞桌面互动参数无效"))?;
                    if id != christmas_desktop::PLUGIN_ID { return Err(fail("圣诞桌面互动只能用于内置圣诞插件")); }
                    let action = match name {
                        "reset_tree" => SnowAction::ResetTree,
                        "move_tree" => SnowAction::MoveTree,
                        "move_decorations" => SnowAction::MoveDecorations,
                        "shake_tree" => SnowAction::ShakeTree,
                        "roll" => SnowAction::Roll,
                        "start_plow" => SnowAction::StartPlow,
                        "clear_snow" => SnowAction::ClearSnow,
                        "clear_snowmen" => SnowAction::ClearSnowmen,
                        "cancel_play" => SnowAction::CancelPlay,
                        "left" => SnowAction::Left,
                        "right" => SnowAction::Right,
                        "stop_plow" => SnowAction::StopPlow,
                        _ => return Err(fail("未知的圣诞桌面互动")),
                    };
                    let options = christmas_desktop::external_options().unwrap_or_else(SnowOptions::load);
                    let status = christmas_desktop::external_status();
                    if !christmas_action_allowed(self.christmas_effects().0,&options,status,action) { return Err(fail("当前状态不允许该圣诞桌面互动；请检查插件启用、桌面落雪、暂停、铲雪与渲染器状态")); }
                    if !christmas_desktop::queue_external_action(action) { return Err(fail("圣诞渲染器未接收动作，请稍后重试")); }
                    self.glass.notice = "已把互动请求交给圣诞渲染器；是否完成以桌面实际状态为准。".into();
                    Ok(())
                }
                #[cfg(not(windows))] { let _=rest; Err(fail("当前平台不支持圣诞桌面")) }
            }
            "open_plugin" => {
                if rest.is_empty() || !valid_id(rest) { return Err(fail("插件 ID 无效")); }
                self.installed(rest).map_err(|_| fail("插件未安装，无法打开设置"))?;
                self.glass.selected_plugin = Some(String::from(rest));
                self.glass.source_plugin = None; self.glass.import_candidate = None;
                self.reset_glass_source(rest);
                Ok(())
            }
            "close_plugin" => { self.glass.selected_plugin = None; self.glass.source_plugin = None; self.glass.source_file=None; self.glass.source_secrets.clear(); self.glass.source_clears.clear(); Ok(()) }
            "enable_plugin" | "disable_plugin" => {
                let on = op == "enable_plugin";
                let record = self.installed(rest)?;
                let material = record.package.as_ref().is_some_and(|p| p.manifest.is_material());
                if material && on {
                    #[cfg(feature="sdk-material")]
                    { self.activate_material(Some(rest),true)?; self.glass.notice="已明确授权屏幕捕获并启用 GPU 材质插件。".into(); }
                    #[cfg(not(feature="sdk-material"))]
                    { self.web_enable(rest,true)?; }
                } else {
                    self.web_enable(rest,on)?;
                    self.glass.notice = format!("插件已{}。",if on {"启用"} else {"停用"});
                }
                Ok(())
            }
            "update_plugin" => {
                #[cfg(windows)]
                {
                    let version = self.web_update(rest)?;
                    self.poll_market();
                    self.glass.notice = format!("已开始更新到 v{version}；若新增文件权限会暂停等待确认。");
                    Ok(())
                }
                #[cfg(not(windows))] { let _=rest; Err(fail("当前平台不支持插件更新")) }
            }
            "uninstall" => {
                let (id, mode) = rest.rsplit_once(':').ok_or_else(|| fail("卸载参数无效"))?;
                let keep = match mode { "keep"=>true, "purge"=>false, _=>return Err(fail("卸载参数无效")) };
                self.web_uninstall(id,keep)?;
                if self.glass.selected_plugin.as_deref() == Some(id) { self.glass.selected_plugin = None; }
                if self.glass.import_candidate.as_ref().is_some_and(|(pid,_)| pid == id) { self.glass.import_candidate = None; }
                self.glass.notice = if keep { format!("已卸载 {id} 并保留私有数据与设置；运行授权已失效。") } else { format!("已卸载 {id} 并永久删除程序、数据、设置与授权。") };
                Ok(())
            }
            "pick_local" => {
                let Some(path) = self.glass_pick_one("选择本地插件 plugin.json")? else { return Ok(()); };
                if !path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("json")) { return Err(fail("请选择插件目录中的 plugin.json")); }
                let canonical = path.canonicalize()?;
                let package = Package::read(&canonical)?;
                if package.manifest.id.is_empty() { return Err(fail("插件清单缺少 ID")); }
                self.glass.pane = "local".into();
                self.glass.local_candidate = Some((canonical,package));
                self.glass.notice.clear();
                Ok(())
            }
            "cancel_local" => { self.glass.local_candidate = None; Ok(()) }
            "confirm_local" => {
                let (path,package) = self.glass.local_candidate.take().ok_or_else(|| fail("没有待确认的本地插件"))?;
                let id = package.manifest.id.clone();
                let existing = self.records.get(&id).filter(|r| r.package.is_some()).map(|r| (r.origin.clone(),r.from_market));
                if let Some((_,true)) = &existing {
                    self.glass.local_candidate = Some((path,package));
                    return Err(fail("此 ID 已由集市安装。请先在集市或本页卸载该版本，确认数据是否保留后再安装本地版本；不能直接覆盖市场来源。"));
                }
                if existing.is_some() { self.web_uninstall(&id,true)?; }
                if let Err(error) = self.install(&path) {
                    let restored = existing.as_ref().map(|(origin,_)| self.install(origin));
                    let message = match restored {
                        Some(Ok(())) => "新版本安装失败，已尝试恢复原程序；原运行授权已清除，需要重新授权数据源、设备、Codex、本机应用等能力。",
                        Some(Err(_)) => "新版本安装失败，且原程序无法从原路径自动恢复；旧设置与私有数据仍在，请修复清单后按原路径重新安装。",
                        None => "安装失败；未改动其他插件。",
                    };
                    self.glass.local_candidate = Some((path,package));
                    return Err(fail(&format!("本地安装失败：{error}。{message}")));
                }
                self.glass.local_candidate = None;
                self.glass.pane = "installed".into();
                self.glass.selected_plugin = Some(id.clone());
                self.reset_glass_source(&id);
                self.glass.notice = format!("已通过宿主校验安装本地插件 {id}（首次安装默认停用；覆盖安装保留旧数据）。");
                Ok(())
            }
            "pick_source_file" => {
                let Some(path) = self.glass_pick_one("选择要只读授权的数据源文件")? else { return Ok(()); };
                let canonical = path.canonicalize()?;
                source_read::grant_file(&canonical).map_err(|e| fail(&e))?;
                self.glass.source_file = Some(canonical);
                Ok(())
            }
            "cancel_source_file" => { self.glass.source_file = None; Ok(()) }
            "confirm_source_file" => {
                let path = self.glass.source_file.take().ok_or_else(|| fail("没有待确认的数据源文件"))?;
                self.installed(rest)?;
                let grant = source_read::grant_file(&path).map_err(|e| fail(&e))?;
                self.set_source_grant(rest,Some(grant))?;
                self.glass.notice = format!("已授权 {rest} 只读访问所选本地文件；可随时撤销。");
                Ok(())
            }
            "grant_source" => {
                #[cfg(windows)]
                {
                    let record = self.installed(rest)?;
                    let manifest = record.package.as_ref().unwrap().manifest.clone();
                    let kind = record.source_kind().ok_or_else(|| fail("此插件未声明数据源"))?;
                    let mut changes = source_secrets::Changes::new();
                    let mut declared = BTreeSet::new();
                    if kind == SourceKind::Https {
                        if let Some(network) = record.network() {
                            for (slot,_) in network.credential_slots() { declared.insert(String::from(slot)); }
                        }
                    }
                    if kind == SourceKind::Loopback && manifest.loopback_bearer {
                        declared.insert(String::from(source_write::SECRET_SLOT));
                    }
                    for slot in &self.glass.source_clears {
                        if !declared.contains(slot) { return Err(fail("待清除的凭据槽位不属于当前数据源声明")); }
                        changes.insert(slot.clone(),None);
                    }
                    let raw = self.glass.source_url.trim();
                    let grant = match kind {
                        SourceKind::File => return Err(fail("本地文件数据源必须通过文件选择器授权")),
                        SourceKind::Loopback => {
                            if manifest.write_sources.is_empty() { source_read::grant_url(raw).map_err(|e| fail(&e))? }
                            else {
                                if manifest.loopback_bearer {
                                    let token = self.glass.source_secrets.get(source_write::SECRET_SLOT).cloned().filter(|v| !v.is_empty()).ok_or_else(|| fail("请输入有效的本机配对凭据"))?;
                                    if !source_write::valid_token(&token) { return Err(fail("本机配对凭据格式无效")); }
                                    changes.insert(String::from(source_write::SECRET_SLOT),Some(token));
                                } else if !self.glass.source_secrets.is_empty() { return Err(fail("此本机动作未声明配对凭据")); }
                                let (url,_) = source_read::loopback_url(raw).ok_or_else(|| fail("请输入合法的本机回环 HTTP 地址"))?;
                                SourceGrant::LoopbackActions { url: String::from(url.as_str()), sources: manifest.write_sources.clone(), bearer: manifest.loopback_bearer }
                            }
                        }
                        SourceKind::Https => {
                            let network = record.network().ok_or_else(|| fail("HTTPS 数据源声明无效"))?;
                            if self.glass.source_ip.trim().is_empty() { network.grant(raw)? }
                            else { network.private_grant(raw,&self.glass.source_ip)? }
                        }
                    };
                    for (slot,value) in &self.glass.source_secrets {
                        if !declared.contains(slot) { return Err(fail("填写的凭据槽位不属于当前数据源声明")); }
                        let value = value.trim();
                        if value.is_empty() { continue; }
                        if value.chars().count() > 2048 || value.chars().any(char::is_control) { return Err(fail("数据源凭据过长或含控制字符")); }
                        changes.insert(slot.clone(),Some(String::from(value)));
                    }
                    self.set_source_secrets(rest,Some(grant),changes)?;
                    self.glass.source_secrets.clear(); self.glass.source_clears.clear(); self.glass.source_ip.clear();
                    self.reset_glass_source(rest);
                    self.glass.notice = format!("已授权 {rest} 访问数据源；密钥已保存到系统凭据存储且不会回显。");
                    Ok(())
                }
                #[cfg(not(windows))] { let _=rest; Err(fail("当前平台不支持网络数据源")) }
            }
            "revoke_source" => {
                self.installed(rest)?;
                self.set_source_grant(rest,None)?;
                self.glass.source_secrets.clear(); self.glass.source_file=None; self.reset_glass_source(rest);
                self.glass.notice = format!("已撤销 {rest} 的数据源授权并删除该数据源保存的密钥。");
                Ok(())
            }
            "storage_export" | "storage_import" => {
                #[cfg(windows)]
                {
                    let record = self.installed(rest)?;
                    if !record.package.as_ref().unwrap().manifest.has_capability("storage") { return Err(fail("此插件没有私有存储备份")); }
                    if op == "storage_export" {
                        let Some(folder) = crate::system::pick_folder_for("选择私有数据备份文件夹")? else { return Ok(()); };
                        let path = self.export_storage(rest,&folder)?;
                        self.glass.notice = format!("已导出私有数据备份：{}",path.display());
                    } else {
                        let Some(path) = self.glass_pick_one("选择插件私有数据备份 JSON")? else { return Ok(()); };
                        let path = path.canonicalize()?;
                        self.glass.import_candidate = Some((String::from(rest),path));
                    }
                    Ok(())
                }
                #[cfg(not(windows))] { let _=rest; Err(fail("当前平台不支持私有存储备份")) }
            }
            "cancel_storage_import" => { self.glass.import_candidate = None; Ok(()) }
            "confirm_storage_import" => {
                #[cfg(windows)]
                {
                    let (id,path) = self.glass.import_candidate.take().ok_or_else(|| fail("没有待确认的数据恢复"))?;
                    if !rest.is_empty() && rest != id { return Err(fail("数据恢复目标已变化，请重新选择")); }
                    self.import_storage(&id,&path)?;
                    self.glass.notice = format!("已恢复 {id} 的私有数据；原有私有数据已被整块替换。");
                    Ok(())
                }
                #[cfg(not(windows))] { let _=rest; Err(fail("当前平台不支持私有存储恢复")) }
            }
            "pick_app" => {
                #[cfg(windows)]
                {
                    self.installed(rest)?;
                    let Some(path) = crate::system::pick_plugin_app()? else { return Ok(()); };
                    self.set_launch_app(rest,Some(&path),None)?;
                    self.glass.notice = format!("已授权 {rest} 无参数启动所选本机应用；可逐项撤销。");
                    Ok(())
                }
                #[cfg(not(windows))] { let _=rest; Err(fail("当前平台不支持本机应用启动")) }
            }
            "remove_app" | "launch_app" => {
                #[cfg(windows)]
                {
                    let (id,key) = rest.rsplit_once(':').ok_or_else(|| fail("本机应用授权参数无效"))?;
                    if key.is_empty() || !key.chars().all(|c| c.is_ascii_hexdigit()) { return Err(fail("本机应用授权 ID 无效")); }
                    if op == "remove_app" {
                        self.set_launch_app(id,None,Some(key))?;
                        self.glass.notice = format!("已撤销 {id} 启动该本机应用的授权。");
                    } else {
                        self.launch_granted_app(id,key)?;
                        self.glass.notice = format!("已启动 {id} 获授权的本机应用（无参数）。");
                    }
                    Ok(())
                }
                #[cfg(not(windows))] { let _=rest; Err(fail("当前平台不支持本机应用启动")) }
            }
            "grant_codex" => {
                #[cfg(windows)]
                {
                    let (id,state) = rest.rsplit_once(':').ok_or_else(|| fail("Codex 授权参数无效"))?;
                    let on = match state { "on"=>true, "off"=>false, _=>return Err(fail("Codex 授权参数无效")) };
                    self.set_codex_tasks_grant(id,on)?;
                    self.glass.notice = format!("已{} {id} 打开 Codex 任务的授权。",if on {"给予"} else {"撤销"});
                    Ok(())
                }
                #[cfg(not(windows))] { let _=rest; Err(fail("当前平台不支持 Codex 任务授权")) }
            }
            "grant_device" => {
                #[cfg(windows)]
                {
                    let (id,state) = rest.rsplit_once(':').ok_or_else(|| fail("设备状态授权参数无效"))?;
                    let on = match state { "on"=>true, "off"=>false, _=>return Err(fail("设备状态授权参数无效")) };
                    self.set_device_use_grant(id,on)?;
                    self.glass.notice = format!("已{} {id} 读取摄像头/麦克风占用状态（不含画面或声音）。",if on {"授权"} else {"撤销"});
                    Ok(())
                }
                #[cfg(not(windows))] { let _=rest; Err(fail("当前平台不支持设备状态授权")) }
            }
            "pinned" => {
                let (id,state) = rest.rsplit_once(':').ok_or_else(|| fail("常驻参数无效"))?;
                let on = match state { "on"=>true, "off"=>false, _=>return Err(fail("常驻参数无效")) };
                self.set_pinned(id,on)?;
                self.glass.notice = format!("已{} {id} 的岛上常驻显示。",if on {"开启"} else {"关闭"});
                Ok(())
            }
            "status_page" => {
                let (id,state) = rest.rsplit_once(':').ok_or_else(|| fail("状态页参数无效"))?;
                let on = match state { "on"=>true, "off"=>false, _=>return Err(fail("状态页参数无效")) };
                self.set_status_page_display(id,on,true)?;
                self.glass.notice = format!("已{} {id} 的独立状态页。",if on {"开启"} else {"关闭"});
                Ok(())
            }
            "quota" => {
                let mut parts = rest.splitn(3,':');
                let (Some(id),Some(allow),Some(account)) = (parts.next(),parts.next(),parts.next()) else { return Err(fail("额度共享参数无效")); };
                let allow = match allow { "allow"=>true, "revoke"=>false, _=>return Err(fail("额度共享参数无效")) };
                self.set_quota_share(id,account,allow)?;
                self.glass.notice = format!("已{} {id} 读取该 AI 额度账号的只读摘要。",if allow {"允许"} else {"撤销"});
                Ok(())
            }
            "clear_notice" => { self.glass.notice.clear(); Ok(()) }
            _ => Err(fail("未知的插件玻璃动作，没有回退到经典页")),
        }
    }
}
