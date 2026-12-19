//! 玻璃设置页的宿主侧页面描述与窄白名单写入口。
//!
//! 页面只是把 `App` 的真实状态投影成 JSON；写入仍由这里逐字段校验后调用
//! 原有 `App` / `Settings` 方法，不把持久化逻辑复制到 WebView。
use crate::app::{App, Cmd};
use crate::model::{Dock, IslandShape, Skin};
use serde_json::{json, Value};

/// 原业务入口仍以经典 tab 编号表达目标；玻璃宿主在入口处将它翻译成页面 id。
/// 这些编号是既有调用协议的兼容层，不表示仍会打开经典设置。
pub fn glass_page_for_tab(tab: usize) -> &'static str {
    match tab {
        0 => "general",
        1 => "music",
        2 | 3 => "focus",
        4 | 5 => "todo",
        6 => "notify",
        7 => "mail",
        8 => "schedule",
        9 => "about",
        10 => "pages",
        11 => "ai",
        12 => "weather",
        13 => "appearance",
        14 => "position",
        15 => "perf",
        16 => "wireless",
        17 | 18 => "plugins",
        19 => "time",
        _ => "general",
    }
}

fn options<T: Copy>(all: &[T], label: impl Fn(T) -> &'static str, key: impl Fn(T) -> &'static str) -> Vec<Value> {
    all.iter().map(|v| json!({"value": key(*v), "label": label(*v)})).collect()
}

fn is_true(v: &Value) -> Option<bool> { v.as_bool() }
fn as_i64(v: &Value) -> Option<i64> { v.as_i64().or_else(|| v.as_f64().map(|x| x.round() as i64)) }

const PAGE_NAMES: [&str; 12] = ["音乐","专注","健康","置物架","待办","邮箱","AI 额度","日程","天气","系统性能","无线设备","时光岛"];
const PAGE_DESCS: [&str; 12] = [
    "播放控制与同步歌词","番茄钟与休息计时","喝水与久坐提醒","临时收纳文件位置","任务清单与到期提醒",
    "邮件摘要与验证码","Agent 剩余额度和账号切换","月历、邮件邀请与工作日程","当地天气与七日预报",
    "处理器、显卡、内存、网络与磁盘","蓝牙设备连接状态与多来源电量","拖动时间轴，查看天气与安排",
];
const PAGE_TABS: [usize; 12] = [1,2,3,5,4,7,11,8,12,15,16,19];

fn resident_label(slot: usize) -> &'static str {
    match slot { 0 => "时间", 1 => "电脑电量", 2 => "AI 额度", 5 => "天气", 6 => "音乐", 7 => "专注", 9 => "吉祥物", 10 => "系统性能", 11 => "无线设备电量", _ => "常驻组件" }
}

fn resident_order(app: &App) -> Vec<crate::bar_layout::ResidentItem> {
    use crate::bar_layout::{ResidentItem, BATTERY, BLUETOOTH, CLOCK, FOCUS, MUSIC, PERFORMANCE, PET, QUOTA, WEATHER};
    if !app.settings.resident_order.is_empty() { return app.settings.resident_order.clone(); }
    let order = if app.settings.dock.is_side() {
        vec![CLOCK, WEATHER, BLUETOOTH, BATTERY, PERFORMANCE, MUSIC, FOCUS, QUOTA, PET]
    } else if app.settings.show_battery {
        vec![BATTERY, PET, CLOCK, WEATHER, QUOTA, MUSIC, FOCUS, PERFORMANCE, BLUETOOTH]
    } else {
        vec![QUOTA, PET, CLOCK, WEATHER, BATTERY, MUSIC, FOCUS, PERFORMANCE, BLUETOOTH]
    };
    order.into_iter().map(ResidentItem::Builtin).collect()
}

fn move_item<T>(items: &mut [T], from: usize, to: usize) {
    if from == to || from >= items.len() || to >= items.len() { return; }
    if from < to { items[from..=to].rotate_left(1); }
    else { items[to..=from].rotate_right(1); }
}

fn appearance_page(app: &App) -> Value {
    let s = &app.settings;
    let skin_options: Vec<Value> = Skin::ALL.iter().map(|x| json!({
        "value": x.key(), "label": x.label(), "desc": x.description()
    })).collect();
    let mut items = vec![
        json!({"kind":"choice_cards","key":"skin","label":"皮肤","desc":"选择汐屿在岛上的基础外观；插件提供的外观资源包可在「插件」页管理。","value":s.skin.key(),"options":skin_options,"columns":3}),
    ];
    if s.skin.is_glass() {
        items.push(json!({"kind":"switch","key":"glass_blur","label":"背景模糊","desc":"需要系统开启「透明效果」。关闭后使用烟熏半透明背景。","value":s.glass_blur}));
    }
    items.push(json!({"kind":"segmented","key":"island_shape","label":"形状","desc":"刘海贴顶；胶囊悬浮在顶边下方。","value":s.island_shape.key(),"options":options(&IslandShape::ALL, IslandShape::label, IslandShape::key)}));
    items.push(json!({"kind":"range","key":"island_size","label":"大小","desc":"只改变岛体大小，文字和图标仍保持清晰。","value":s.island_size,"min":80,"max":140,"step":5,"unit":"%"}));
    items.push(json!({"kind":"action","action":"reset_island_size","label":"恢复默认大小","desc":"把岛体缩放恢复为 100%。","button":"恢复 100%","disabled":s.island_size == 100}));
    json!({
        "id":"appearance","title":"外观","subtitle":"调一只只属于你的岛：颜色、形状与大小，都可以在这里慢慢试。",
        "sections":[
            {"id":"appearance-look","title":"岛体外观","items":items},
            {"id":"appearance-display","title":"岛体显示","items":[
                {"kind":"switch","key":"minimal","label":"极简刘海","desc":"收起时只显示一条细线。开启后会关闭汐屿吉祥物。","value":s.minimal},
                {"kind":"switch","key":"pet","label":"汐屿吉祥物","desc":"收起时常驻，播放音乐时一起唱歌。开启后会关闭极简刘海。","value":s.pet},
                {"kind":"switch","key":"oled_shift","label":"OLED 像素偏移","desc":"收起且没有悬停或拖拽时缓慢移动几个像素，减轻 OLED 烧屏。","value":s.oled_shift}
            ]}
        ]
    })
}

fn position_page(app: &App) -> Value {
    let s = &app.settings;
    let mut displays = vec![json!({"value":"","label":"跟随主屏 · Primary Display"})];
    for d in &app.displays {
        displays.push(json!({"value":d.id,"label":format!("{}{} · {}×{}", d.label, if d.primary { " · 主屏" } else { "" }, d.bounds.right-d.bounds.left, d.bounds.bottom-d.bounds.top)}));
    }
    let disconnected = !s.display_id.is_empty() && !app.displays.iter().any(|d| d.id == s.display_id);
    let side = s.dock.is_side();
    let offset_status = if s.island_offset == 0 { "居中".to_owned() }
        else if s.island_offset < 0 { format!("{} {}%", if side {"偏上"} else {"偏左"}, -s.island_offset) }
        else { format!("{} {}%", if side {"偏下"} else {"偏右"}, s.island_offset) };
    let mut items = vec![
        json!({"kind":"select","key":"display_id","label":"显示屏","desc":"岛体会居中停靠到所选屏幕；拔掉屏幕时暂时回到主屏。","value":s.display_id,"options":displays}),
        json!({"kind":"segmented","key":"dock","label":"停靠","desc":"左右停靠时组件竖向排列；吉祥物和岛上歌词只在顶部、底部显示。","value":s.dock.key(),"options":options(&Dock::ALL, Dock::label, Dock::key)}),
        json!({"kind":"range","key":"island_offset","label": if side {"上下位置"} else {"水平位置"},"desc":"也可以展开岛后按住日期时间直接拖动。","value":s.island_offset,"min":-100,"max":100,"step":1,"unit":"%"}),
        json!({"kind":"stats","items":[{"label":"当前偏移","value":offset_status,"tone":"muted"}]}),
        json!({"kind":"action","action":"recenter_island","label":"恢复居中","desc":"把当前位置恢复到所选停靠边的正中。","button":"恢复居中","disabled":s.island_offset == 0}),
        json!({"kind":"switch","key":"avoid_top_bar","label":"顶栏适配","desc":"顶部有菜单栏或任务栏时，让岛体自动避开它。","value":s.avoid_top_bar}),
    ];
    if s.avoid_top_bar {
        items.push(json!({"kind":"segmented","key":"top_bar_on_top","label":"显示方式","value":if s.top_bar_on_top {"above"} else {"below"},"options":[{"value":"below","label":"避开顶栏"},{"value":"above","label":"汐屿置顶"}]}));
    }
    if disconnected {
        items.insert(1, json!({"kind":"note","tone":"warn","text":"所选屏幕当前未连接，汐屿暂时显示在主屏，重新连接后会自动恢复。"}));
    }
    json!({"id":"position","title":"位置","subtitle":"决定汐屿停靠在屏幕的哪里，以及怎样避开顶栏。","sections":[{"id":"position-place","title":"屏幕上的汐屿","items":items}]})
}

fn pages_page(app: &App) -> Value {
    let s = &app.settings;
    let order = resident_order(app);
    let resident_rows: Vec<Value> = order.iter().enumerate().map(|(i,item)| {
        let (key,title) = match item {
            crate::bar_layout::ResidentItem::Builtin(slot) => (slot.to_string(), resident_label(*slot).to_owned()),
            crate::bar_layout::ResidentItem::Plugin(id) => (format!("plugin:{id}"), format!("插件组件 · {id}")),
        };
        let actions = vec![
            json!({"action":"resident_move_up","value":key,"label":"上移","disabled":i == 0}),
            json!({"action":"resident_move_down","value":key,"label":"下移","disabled":i + 1 == order.len()}),
        ];
        json!({"id":key,"title":title,"meta":format!("{} / {}", i + 1, order.len()),"actions":actions})
    }).collect();
    let display_items = vec![
        json!({"kind":"list","label":"常驻顺序","desc":"按顺序排在岛上；可用上移、下移调整位置。灰色或暂未启用的组件会保留位置。","rows":resident_rows,"empty":"还没有常驻组件"}),
        json!({"kind":"action","action":"reset_resident_order","label":"恢复默认常驻顺序","desc":"清空自定义顺序，跟随当前布局与电池开关重新排列。","button":"恢复默认"}),
        json!({"kind":"switch","key":"show_clock","label":"时间","desc":"关闭后时间仍会显示在展开顶栏；日期可在通用页单独设置。","value":s.show_clock}),
        json!({"kind":"switch","key":"show_battery","label":"电脑电量","desc":"显示电脑自带电池，没有电池时自动隐藏。","value":s.show_battery}),
        json!({"kind":"switch","key":"show_weather","label":"天气","desc":if app.module_on(8) {"图标和温度，点击打开天气页。"} else {"功能页已关闭；偏好会保留。"},"value":s.show_weather,"disabled":!app.module_on(8)}),
        json!({"kind":"switch","key":"show_bluetooth","label":"无线设备电量","desc":if app.module_on(10) {"收起时最多显示两台蓝牙设备。"} else {"功能页已关闭；偏好会保留。"},"value":s.show_bluetooth,"disabled":!app.module_on(10)}),
        json!({"kind":"switch","key":"show_performance","label":"系统性能","desc":if app.module_on(9) {"点击常驻指标打开性能页。"} else {"功能页已关闭；偏好会保留。"},"value":s.show_performance,"disabled":!app.module_on(9)}),
        json!({"kind":"switch","key":"quota_compact","label":"AI 额度常驻","desc":if app.module_on(6) {"常驻账号，WorkBuddy 积分在前，DeepSeek 余额在最后。"} else {"功能页已关闭；偏好会保留。"},"value":app.quota.config.compact,"disabled":!app.module_on(6)}),
    ];
    let visibility: Vec<Value> = s.page_order.iter().enumerate().map(|(pos,&page)| {
        let visible = s.visible_pages[page];
        let hidden = s.hidden_settings_pages[page];
        let mut actions = vec![
            json!({"action":"page_move_up","value":page,"label":"上移","disabled":pos == 0}),
            json!({"action":"page_move_down","value":page,"label":"下移","disabled":pos + 1 == s.page_order.len()}),
            json!({"action":"page_hide_toggle","value":page,"label":if hidden {"显示入口"} else if visible {"关闭并隐藏"} else {"隐藏入口"},"disabled":!hidden && !visible && false}),
        ];
        if visibility_allowed(app) { actions.push(json!({"action":"goto_tab","value":PAGE_TABS[page],"label":"设置 ›"})); }
        json!({
            "id":page.to_string(),"title":format!("{} · {}", pos + 1, PAGE_NAMES[page]),"subtitle":PAGE_DESCS[page],
            "meta":if visible {"运行中"} else if hidden {"入口已隐藏"} else {"已关闭"},"tone":if visible {"ok"} else {"muted"},"active":visible,
            "actions":actions
        })
    }).collect();
    let enabled_count = s.visible_pages.iter().filter(|x| **x).count();
    let hidden_count = s.hidden_settings_pages.iter().filter(|x| **x).count();
    json!({
        "id":"pages","title":"页面管理","subtitle":"选择需要的页面和状态组件。关闭功能页会暂停后台运行，但保留已有数据。",
        "sections":[
            {"id":"pages-resident","title":"岛上显示","items":display_items},
            {"id":"pages-builtins","title":"功能页面","hint":format!("已开启 {enabled_count} / 12 项 · {} 个入口被收进「显示入口」", hidden_count),"items":[
                {"kind":"note","text":"拖动排序已改为可键盘操作的上移、下移；页面启用、关闭和隐藏入口仍写回原来的设置项。"},
                {"kind":"switch","key":"show_page_shortcuts","label":"快捷切换图标","desc":"在展开后的底部与页码点同排显示。仅安装快捷切换插件后生效。","value":s.show_page_shortcuts},
                {"kind":"switch","key":"hide_page_arrows","label":"隐藏左右翻页箭头","desc":"仅在显示快捷图标时生效。","value":s.hide_page_arrows},
                {"kind":"list","label":"页面顺序与开关","desc":"至少保留一个启用页面。关闭并隐藏可收起左栏入口；合并入口需隐藏组内所有功能。","rows":visibility,"empty":"页面列表为空"}
            ]}
        ]
    })
}

fn visibility_allowed(_app: &App) -> bool { true }

fn about_page(app: &App) -> Value {
    json!({
        "id":"about","title":"关于","subtitle":"一只以潮线表达此刻的 Windows 桌面灵动岛。",
        "sections":[
            {"id":"about-version","title":"关于汐屿","items":[
                {"kind":"stats","items":[
                    {"label":"版本","value":env!("CARGO_PKG_VERSION"),"detail":"汐屿预览版"},
                    {"label":"界面","value":"液态玻璃设置 · WebView2","detail":"跟随系统或固定浅色／深色"}
                ]},
                {"kind":"note","text":"以潮线表达此刻的 Windows 桌面灵动岛；基于岛仔上游，保留上游署名与许可文本。"},
                {"kind":"action","action":"open_data_dir","label":"打开本地数据目录","desc":"在资源管理器中打开当前 DAOZAI_DATA_DIR 或默认数据目录。","button":"打开文件夹"},
                {"kind":"action","action":"collect_diagnostics","label":"收集诊断","desc":"另起诊断工具，把诊断压缩包写到桌面（取不到桌面时写到数据目录）。","button":"收集诊断"},
                {"kind":"action","action":"open_url","value":"https://creativecommons.org/licenses/by/4.0/","label":"设备图标署名","desc":"设备图标：Solar Icons · 480 Design，CC BY 4.0。","button":"CC BY 4.0"}
            ]},
            crate::update_glass::updates_section(app)
        ]
    })
}

fn page_switch(page: usize, label: &str, desc: &str, app: &App) -> Value {
    json!({"kind":"switch","key":format!("page_visible:{page}"),"label":label,"desc":desc,"value":app.module_on(page)})
}

fn music_page(app: &App) -> Value {
    use crate::app::MUSIC_PAGE;
    let s = &app.settings;
    let on = app.module_on(MUSIC_PAGE);
    let mut items = vec![
        page_switch(MUSIC_PAGE, "启用音乐页", "关闭后岛上的音乐入口暂时隐藏，歌词偏好仍会保留。", app),
        json!({"kind":"switch","key":"island_lyrics","label":"岛上歌词","desc":"在收起的岛上显示当前歌曲的歌词。","value":s.island_lyrics,"disabled":!on}),
        json!({"kind":"switch","key":"lyrics_enabled","label":"展开时显示歌词","desc":"展开音乐卡片时显示歌词区域。","value":s.lyrics_enabled,"disabled":!on}),
        json!({"kind":"range","key":"lyric_timing","label":"歌词时间偏移","desc":"正值让歌词提前出现，负值让歌词稍晚出现；调整会立即生效。","value":-s.lyric_delay_ms,"min":-5000,"max":5000,"step":50,"unit":" ms","disabled":!on}),
        json!({"kind":"stats","items":[{"label":"当前提前量","value":format!("{:+.2} 秒", -s.lyric_delay_ms as f32 / 1000.0),"tone":"muted"}]})
    ];
    if !on { items.push(json!({"kind":"note","tone":"warn","text":"音乐页已关闭，开启后才能调整歌词显示。"})); }
    json!({"id":"music","title":"音乐","subtitle":"让歌词跟着节奏，而不是反过来。这里只调整岛上与展开卡片的歌词显示。","sections":[{"id":"music-lyrics","title":"歌词显示","items":items}]})
}

fn focus_page(app: &App) -> Value {
    use crate::app::{FOCUS_PAGE, WATER_PAGE};
    let s = &app.settings;
    let focus_on = app.module_on(FOCUS_PAGE);
    let water_on = app.module_on(WATER_PAGE);
    json!({
        "id":"focus","title":"专注与健康","subtitle":"给专注留一段完整的时间，也给身体留一点起身的理由。",
        "sections":[
            {"id":"focus-timer","title":"专注模式","items":[
                page_switch(FOCUS_PAGE,"启用专注模式","关闭后番茄钟不会在后台计时，岛上的专注入口也会隐藏。",app),
                {"kind":"range","key":"focus_minutes","label":"专注时长","desc":"每一轮专注持续的时间。","value":s.focus_minutes,"min":1,"max":180,"step":1,"unit":" 分钟","disabled":!focus_on},
                {"kind":"range","key":"rest_minutes","label":"休息时长","desc":"专注结束后休息的时间。","value":s.rest_minutes,"min":1,"max":60,"step":1,"unit":" 分钟","disabled":!focus_on}
            ]},
            {"id":"focus-water","title":"喝水与久坐提醒","items":[
                page_switch(WATER_PAGE,"启用健康提醒","管理喝水与久坐提醒；关闭后不会计时或提醒，已有偏好保留。",app),
                {"kind":"switch","key":"water_remind","label":"喝水提醒","desc":"按设定间隔提醒补充水分，并重新开始本轮计时。","value":app.water.remind,"disabled":!water_on},
                {"kind":"range","key":"water_minutes","label":"提醒间隔","desc":"两次喝水提醒之间的时间。","value":s.water_minutes,"min":5,"max":180,"step":5,"unit":" 分钟","disabled":!water_on||!app.water.remind},
                {"kind":"range","key":"serving_ml","label":"每杯容量","desc":"记录一次喝水时的默认容量。","value":s.serving_ml,"min":50,"max":1000,"step":25,"unit":" ml","disabled":!water_on},
                {"kind":"range","key":"water_goal","label":"每日目标","desc":"达到目标后，当天不再提醒喝水；不会清空已记录的饮水量。","value":app.water.goal_ml,"min":500,"max":6000,"step":50,"unit":" ml","disabled":!water_on},
                {"kind":"switch","key":"sit_remind","label":"久坐提醒","desc":"按设定间隔提醒起身活动；切换会重新开始久坐计时。","value":s.sit_remind,"disabled":!water_on},
                {"kind":"range","key":"sit_minutes","label":"久坐提醒间隔","desc":"连续坐着的提醒间隔。","value":s.sit_minutes,"min":15,"max":180,"step":1,"unit":" 分钟","disabled":!water_on||!s.sit_remind},
                {"kind":"switch","key":"lunch_rest","label":"午休不提醒","desc":"午休时段暂停喝水与久坐提醒。","value":s.lunch_rest,"disabled":!water_on||(!app.water.remind&&!s.sit_remind)},
                {"kind":"range","key":"water_start","label":"开始提醒时刻","desc":"每天从这个整点开始提醒。","value":s.water_start,"min":0,"max":23,"step":1,"unit":" 时","disabled":!water_on||(!app.water.remind&&!s.sit_remind)},
                {"kind":"range","key":"water_end","label":"停止提醒时刻","desc":"到这个整点后不再提醒（24 表示当天结束）。","value":s.water_end,"min":0,"max":24,"step":1,"unit":" 时","disabled":!water_on||(!app.water.remind&&!s.sit_remind)},
                {"kind":"range","key":"lunch_start","label":"午休开始（0:00 起分钟数）","desc":"例如 720 分钟是 12:00。","value":s.lunch_start,"min":0,"max":1439,"step":15,"unit":" 分钟","disabled":!water_on||!s.lunch_rest||(!app.water.remind&&!s.sit_remind)},
                {"kind":"range","key":"lunch_end","label":"午休结束（0:00 起分钟数）","desc":"例如 810 分钟是 13:30。","value":s.lunch_end,"min":0,"max":1439,"step":15,"unit":" 分钟","disabled":!water_on||!s.lunch_rest||(!app.water.remind&&!s.sit_remind)},
                {"kind":"stats","items":[
                    {"label":"今日饮水","value":format!("{} / {} ml",app.water.drunk_ml,app.water.goal_ml),"tone":"muted"},
                    {"label":"喝水时段","value":format!("{:02}:00 – {:02}:00",s.water_start,s.water_end),"tone":"muted"},
                    {"label":"午休","value":if s.lunch_rest {format!("{:02}:{:02} – {:02}:{:02}",s.lunch_start/60,s.lunch_start%60,s.lunch_end/60,s.lunch_end%60)} else {"不暂停".into()},"tone":"muted"}
                ]}
            ]}
        ]
    })
}

fn todo_page(app: &App) -> Value {
    use crate::app::{SHELF_PAGE, TODO_PAGE};
    let s = &app.settings;
    let todo_on = app.module_on(TODO_PAGE);
    let shelf_on = app.module_on(SHELF_PAGE);
    let accounts = app.task_calendar_accounts().count();
    let account_rows = crate::glass_misc::todo_account_rows(app);
    let dedicated = app.task_calendar_is_dedicated();
    let busy = app.task_calendar_testing();
    let form_open = app.task_calendar.form.open;
    let mut todo_items = vec![
        page_switch(TODO_PAGE,"启用待办","关闭后待办提醒暂停，已有清单保留。",app),
        json!({"kind":"switch","key":"calendar_read_tasks","label":"同步待办","desc":"把兼容 CalDAV 的待办读成只读清单，在岛上查看；勾选只影响本机。","value":s.calendar_read_tasks,"disabled":!todo_on}),
    ];
    todo_items.push(json!({"kind":"switch","key":"calendar_tasks_auto_sync","label":"每 5 分钟自动同步","desc":if accounts>0 {format!("已连接 {accounts} 个待办账号。")} else {"连接待办日历账号后生效。".into()},"value":s.calendar_tasks_auto_sync,"disabled":!todo_on||!s.calendar_read_tasks||accounts==0}));
    let rows: Vec<Value> = account_rows.iter().map(|(title,meta,tone)| json!({"id":title,"title":title,"meta":meta,"tone":tone})).collect();
    let account_mode = if accounts == 0 { "尚未连接待办日历" } else if dedicated { "使用待办专用账号" } else { "复用已连接的日历账号" };
    todo_items.push(json!({"kind":"stats","items":[{"label":"待办日历账号","value":format!("{accounts} 个"),"detail":account_mode,"tone":if accounts>0 {"ok"} else {"muted"}},{"label":"账号来源","value":if dedicated {"专用"} else {"共享/未连接"},"tone":"muted"}]}));
    if !rows.is_empty() {
        todo_items.push(json!({"kind":"list","label":"已连接账号","desc":"只读同步；这里只显示平台、用户名和读取结果，凭据保存在 Windows 凭据管理器。","rows":rows,"empty":"尚未连接待办日历"}));
    }
    if !form_open && !app.task_calendar.note.is_empty() {
        todo_items.push(json!({"kind":"note","tone":if app.task_calendar.note_error {"danger"} else {"info"},"text":app.task_calendar.note}));
    }
    if accounts>0 {
        todo_items.push(json!({"kind":"action","action":"todo_sync","label":"立即同步待办","desc":"让已连接的账号重新读取兼容的待办事项。","button":"同步","disabled":!s.calendar_read_tasks||busy}));
    }
    if !form_open {
        todo_items.push(json!({"kind":"action","action":"todo_form_open","label":if dedicated {"更换待办账号"} else {"连接待办专用账号"},"desc":"单独连接 CalDAV、iCloud、飞书或钉钉账号读取待办；未设置专用账号时自动复用已连接的日历账号。密码只写不读。","button":if dedicated {"更换账号"} else {"连接账号"},"tone":"primary","disabled":!todo_on||busy}));
        if dedicated {
            todo_items.push(json!({"kind":"action","action":"todo_disconnect","label":"断开待办专用账号","desc":"从 Windows 凭据管理器删除专用账号密码，并停止单独使用该账号；不影响你的日历账号。","button":"断开账号","tone":"danger","disabled":busy,"confirm":"确定断开待办专用账号吗？这会删除该专用账号保存的密码，但不会删除日历账号或本机设置。","success":"待办专用账号已断开"}));
        }
    }
    if form_open {
        let form = &app.task_calendar.form;
        let custom = form.provider.custom_server();
        let configured = !form.password.is_empty();
        let username_ok = !form.username.trim().is_empty() && !form.username.chars().any(char::is_control) && form.username.trim().len() <= 512;
        let server_ok = !custom || crate::calendar::normalize_server(&form.server).is_some();
        let active = todo_on && !busy;
        let guide: Vec<String> = form.provider.guide().iter().enumerate().map(|(i,step)| format!("{}. {}",i+1,step)).collect();
        todo_items.push(json!({"kind":"note","tone":"info","text":format!("正在编辑待办账号：{}。连接成功后密码加密保存到 Windows 凭据管理器，本页不会回显。",form.provider.label())}));
        todo_items.push(json!({"kind":"choice_cards","key":"todo_form_provider","label":"账号平台","desc":"支持生成 CalDAV 应用密码的平台，以及自建 CalDAV。Exchange 仅用于日历，不在此处提供。","value":form.provider.key(),"columns":2,"disabled":!active,"options":[{"value":"custom","label":"CalDAV","desc":"Nextcloud、群晖、Fastmail、Radicale 等"},{"value":"icloud","label":"iCloud","desc":"Apple ID 与 App 专用密码"},{"value":"feishu","label":"飞书","desc":"日历 CalDAV 同步凭据"},{"value":"dingtalk","label":"钉钉","desc":"日历 CalDAV 同步凭据"}]}));
        if custom {
            todo_items.push(json!({"kind":"text","key":"todo_form_server","label":"服务器地址","desc":form.provider.guide()[0],"value":form.server,"placeholder":form.provider.server_hint(),"max_length":2048,"disabled":!active}));
        } else {
            todo_items.push(json!({"kind":"note","tone":"info","text":format!("同步服务：{}",form.provider.server())}));
        }
        todo_items.push(json!({"kind":"text","key":"todo_form_username","label":"用户名或账号信息","desc":"可粘贴平台生成的完整账号信息，会自动识别用户名和密码；普通用户名填写后离开输入框即保存。","value":form.username,"placeholder":"输入用户名，或粘贴平台生成的账号信息","max_length":2048,"disabled":!active}));
        todo_items.push(json!({"kind":"text","key":"todo_form_password","label":"密码或 App 专用密码","desc":"只提交一次；仅在当前表单内存中暂存，提交给验证流程后输入框清空。失败或取消需重新输入，不会回显已保存密码。","value":"","secret":true,"configured":configured,"placeholder":"输入平台生成的密码","max_length":2048,"disabled":!active}));
        todo_items.push(json!({"kind":"note","tone":"info","text":format!("如何获取凭据：{}",guide.join(" "))}));
        if !app.task_calendar.note.is_empty() {
            todo_items.push(json!({"kind":"note","tone":if app.task_calendar.note_error {"danger"} else {"info"},"text":app.task_calendar.note}));
        }
        if busy {
            todo_items.push(json!({"kind":"action","action":"todo_form_close","label":"连接测试进行中","desc":"正在验证账号并读取待办清单；取消后本次迟到结果不会保存密码或更改账号。","button":"取消连接","tone":"danger"}));
        } else {
            todo_items.push(json!({"kind":"action","action":"todo_form_test","label":"测试并保存","desc":"验证登录并读取待办清单；成功后保存账号并自动开启同步待办。","button":"测试并保存","tone":"primary","disabled":!active||!configured||!username_ok||!server_ok}));
            todo_items.push(json!({"kind":"action","action":"todo_form_reset","label":"清空表单","desc":"清空平台地址、用户名与尚未提交的凭据草稿，不更改当前已连接的账号。","button":"重置","variant":"subtle"}));
            todo_items.push(json!({"kind":"action","action":"todo_form_close","label":"收起表单","desc":"关闭表单并清除内存中的凭据草稿，不影响已连接账号。","button":"收起","variant":"subtle"}));
        }
    }
    let mut shelf_items = vec![
        page_switch(SHELF_PAGE,"启用置物架","关闭后岛上不再显示文件与剪贴板置物架，原文件不会删除。",app),
        json!({"kind":"switch","key":"clipboard_history","label":"剪贴板历史","desc":format!("本机保存最近 {} 条；密码管理器标记为敏感的内容不会记录。",crate::clipboard::MAX_RECENT),"value":s.clipboard_history,"disabled":!shelf_on}),
        json!({"kind":"stats","items":[{"label":"置物架文件","value":format!("{} 项",app.shelf.items.len()),"detail":"移除条目不会删除原文件","tone":"muted"},{"label":"剪贴板历史","value":if s.clipboard_history {"记录中"} else {"已关闭"},"tone":if s.clipboard_history {"ok"} else {"muted"}}]}),
        json!({"kind":"action","action":"open_shelf","label":"打开置物架","desc":"收起设置并切换到岛上的置物架，查看文件与剪贴板历史。","button":"打开置物架","disabled":!shelf_on})
    ];
    if !shelf_on { shelf_items.push(json!({"kind":"note","tone":"warn","text":"置物架已关闭。开启后才能在岛上打开；剪贴板偏好仍保留。"})); }
    json!({"id":"todo","title":"待办与置物","subtitle":"把要做的事记在岛上，也把刚刚复制或临时放下的东西留手边。",
        "sections":[{"id":"todo-settings","title":"待办提醒与显示","items":todo_items},{"id":"todo-shelf","title":"置物架","items":shelf_items}]})
}

fn notify_page(app: &App) -> Value {
    let s = &app.settings;
    let mode = if !s.system_notify {"island"} else if s.sound {"sound"} else {"system"};
    let system = vec![
        json!({"kind":"switch","key":"notifications","label":"消息提醒总开关","desc":"关闭后系统提醒、健康提醒与聊天预览都不再投递；各软件开关的值仍保留。","value":s.notifications}),
        json!({"kind":"segmented","key":"notify_mode","label":"提醒方式","desc":"选择仅岛上提醒、同时发送系统通知，或再追加提示音。","value":mode,"options":[{"value":"island","label":"仅岛上"},{"value":"system","label":"加系统通知"},{"value":"sound","label":"通知 + 声音"}],"disabled":!s.notifications}),
        json!({"kind":"switch","key":"system_hud","label":"系统状态提醒","desc":"在岛上显示音量、亮度、媒体等系统临时提示。","value":s.system_hud,"disabled":!s.notifications}),
        json!({"kind":"switch","key":"input_language_hud","label":"输入法语言提示","desc":"显示输入法与中英文切换提示；系统状态提醒关闭时暂不生效。","value":s.input_language_hud,"disabled":!s.notifications||!s.system_hud}),
        json!({"kind":"switch","key":"bluetooth_notifications","label":"蓝牙连接提醒","desc":"蓝牙设备连接或断开时提醒；无线设备模块关闭时不会触发。","value":s.bluetooth_notifications,"disabled":!s.notifications})
    ];
    let mut chat = vec![
        json!({"kind":"switch","key":"wechat_notifications","label":"微信通知","desc":"显示微信本地提醒，不读取聊天数据库。","value":s.wechat_notifications,"disabled":!s.notifications}),
    ];
    if s.wechat_notifications {
        chat.push(json!({"kind":"switch","key":"wechat_tray_open","label":"允许从托盘唤起微信","desc":"未找到可见窗口时尝试从系统托盘打开；兼容多账号。","value":s.wechat_tray_open,"disabled":!s.notifications}));
        if s.wechat_tray_open {
            let method = match s.wechat_wake_method { crate::model::WechatWakeMethod::Tray=>"tray", crate::model::WechatWakeMethod::Shortcut=>"shortcut" };
            chat.push(json!({"kind":"segmented","key":"wechat_wake_method","label":"微信唤起方式","desc":"快捷键失败时会自动回退托盘。","value":method,"options":[{"value":"tray","label":"系统托盘"},{"value":"shortcut","label":"快捷键优先"}],"disabled":!s.notifications}));
            if method=="shortcut" {
                let invalid = !s.wechat_wake_shortcut.trim().is_empty() && crate::model::KeyCombination::parse(&s.wechat_wake_shortcut).is_none();
                chat.push(json!({"kind":"text","key":"wechat_wake_shortcut","label":"微信唤醒快捷键","desc":"例如 Ctrl+Alt+W；至少包含一个修饰键。留空或格式错误时后端会回退到托盘。","value":s.wechat_wake_shortcut,"placeholder":"Ctrl+Alt+W","disabled":!s.notifications}));
                if invalid { chat.push(json!({"kind":"note","tone":"warn","text":"当前快捷键格式无法识别，唤起微信时将回退到系统托盘。"})); }
            }
        }
        let status = app.messenger_status(crate::app::Messenger::Wechat);
        if !status.is_empty() {
            chat.push(json!({"kind":"note","tone":"info","text":format!("微信监听状态：{status}")}));
        }
    } else if s.notifications {
        chat.push(json!({"kind":"note","text":"开启微信通知后，可在这里选择是否允许从托盘唤起，以及使用托盘还是快捷键优先。"}));
    }
    chat.extend([
        json!({"kind":"switch","key":"wecom_notifications","label":"企业微信","desc":"","value":s.wecom_notifications,"disabled":!s.notifications}),
        json!({"kind":"switch","key":"feishu_notifications","label":"飞书","desc":"","value":s.feishu_notifications,"disabled":!s.notifications}),
        json!({"kind":"switch","key":"dingtalk_notifications","label":"钉钉","desc":"","value":s.dingtalk_notifications,"disabled":!s.notifications}),
        json!({"kind":"switch","key":"notification_preview","label":"显示通知正文","desc":"开启后外部应用通知可显示标题与正文；关闭时仅显示来源与数量。","value":s.notification_preview,"disabled":!s.notifications}),
        json!({"kind":"note","text":"QQ 与其他 Windows 应用的监听需要授权读取系统通知；新应用会在发送通知后出现在下方列表中。"})
    ]);
    for (client, label) in [
        (crate::app::Messenger::WeCom, "企业微信"),
        (crate::app::Messenger::Feishu, "飞书"),
        (crate::app::Messenger::DingTalk, "钉钉"),
    ] {
        let enabled = match client {
            crate::app::Messenger::WeCom => s.wecom_notifications,
            crate::app::Messenger::Feishu => s.feishu_notifications,
            _ => s.dingtalk_notifications,
        };
        let status = app.messenger_status(client);
        if enabled && !status.is_empty() {
            chat.push(json!({"kind":"note","tone":"info","text":format!("{label}监听状态：{status}")}));
        }
    }
    let mut apps: Vec<Value> = app.notification_apps.items.iter().map(|(id,name,enabled)| {
        json!({"id":id,"title":name,"meta":if *enabled {"接收"} else {"已屏蔽"},"tone":if *enabled {"ok"} else {"muted"},"actions":[{"action":"notify_app_toggle","value":id,"label":if *enabled {"屏蔽"} else {"允许"},"disabled":!s.notifications}]})
    }).collect();
    if apps.is_empty() { apps.push(json!({"id":"none","title":"还没有记录到应用","meta":"收到外部通知后会出现在这里","tone":"muted"})); }
    chat.push(json!({"kind":"list","label":"按应用接收","desc":"只保存应用名称与开关，不保存通知内容。","rows":apps,"empty":"还没有记录到应用"}));
    if !s.notifications { chat.insert(0, json!({"kind":"note","tone":"warn","text":"消息提醒总开关已关闭。下面各项暂时不可调整，已有偏好不会丢失。"})); }
    let connected = s.read_notifications;
    let listener_title = if connected {
        if s.qq_only { "已连接 · 仅 QQ" } else { "已连接 · 所有应用" }
    } else { "尚未连接" };
    let mut listener = vec![
        json!({"kind":"stats","items":[
            {"label":"系统通知监听","value":listener_title,"tone":if connected {"ok"} else {"muted"}},
            {"label":"应用监听","value":format!("已允许 {} / 共 {} 个应用", app.notification_apps.items.iter().filter(|(_,_,on)| *on).count(), app.notification_apps.items.len()),"tone":"muted"}
        ]}),
        json!({"kind":"note","tone":if app.listener_status.contains("未允许")||app.listener_status.contains("无法")||app.listener_status.contains("拒绝") {"warn"} else {"info"},"text":format!("实时状态：{}",app.listener_status)}),
    ];
    if connected {
        listener.push(json!({"kind":"action","action":"notify_disconnect","label":if s.qq_only {"断开 QQ 通知"} else {"断开系统通知"},"desc":"停止读取 Windows 通知并释放监听连接。已经保存的聊天软件开关和按应用接收偏好都会保留。","button":"断开连接","tone":"danger","disabled":!s.notifications,"confirm":"确定断开系统通知读取吗？断开后不会再收到 QQ 与 Windows 通知中心的消息提醒，重新连接即可恢复。","success":"正在断开系统通知…"}));
    } else {
        listener.push(json!({"kind":"action","action":"notify_connect_qq","label":"仅连接 QQ","desc":"读取 QQ 通知并在岛上提醒，默认隐藏正文。首次连接时 Windows 可能请求授权。","button":"仅连接 QQ","tone":"primary","disabled":!s.notifications,"success":"正在请求连接 QQ 通知…"}));
        listener.push(json!({"kind":"action","action":"notify_connect_all","label":"连接所有应用通知","desc":"读取 Windows 通知中心可见的内容；应用在发送通知后会逐项出现在按应用列表中，可单独屏蔽。首次连接时 Windows 可能请求授权。","button":"连接所有应用","disabled":!s.notifications,"success":"正在请求连接系统通知…"}));
    }
    json!({"id":"notify","title":"消息提醒","subtitle":"让重要的消息找到你，也让不重要的消息安静地留在原处。",
        "sections":[{"id":"notify-system","title":"系统提醒","items":system},{"id":"notify-apps","title":"聊天与应用通知","items":chat},{"id":"notify-listener","title":"系统通知与应用监听","hint":"连接状态直接来自本机的通知读取服务；凭据与通知正文不会出现在这里。","items":listener},{"id":"notify-bridges","title":"本机通知接入","hint":"给本机工具与自动化脚本授权通知来源，由汐屿的岛屿卡片统一显示和确认。","items":crate::notice_glass::notice_items(app)}]})
}

fn performance_page(app: &App) -> Value {
    use crate::performance::{BarStyle, Metric, View};
    let s = &app.settings;
    let on = app.module_on(crate::app::PERFORMANCE_PAGE);
    let active = on && s.show_performance;
    let styles: Vec<Value> = BarStyle::ALL.iter().map(|b| json!({"value":b.key(),"label":b.label(),"desc":b.summary()})).collect();
    let mut resident = vec![
        page_switch(crate::app::PERFORMANCE_PAGE,"启用系统性能","开启后才会采样硬件读数并显示性能页；关闭后释放采样工作线程。",app),
        json!({"kind":"switch","key":"performance_temperature","label":"温度监测","desc":"读取 CPU 与显卡温度；具体读数取决于硬件、驱动与系统权限。缺失的读数会显示为 —。","value":s.performance_temperature,"disabled":!on}),
        json!({"kind":"action","action":"start_cpu_probe","label":"硬件采集","desc":"请求本机 CPU 温度／功耗采集；只触发采样，不修改设置文件。","button":"启动采集","variant":"subtle","disabled":!on}),
        json!({"kind":"switch","key":"show_performance","label":"显示在岛上","desc":"点击指标可展开系统性能。关闭只隐藏常驻条，不停止模块采样。","value":s.show_performance,"disabled":!on}),
        json!({"kind":"choice_cards","key":"performance_bar","label":"常驻样式","desc":"选择收起时显示在岛上的性能条样式。","value":s.performance_bar.key(),"options":styles,"columns":2,"disabled":!active}),
    ];
    if s.performance_bar == BarStyle::Custom {
        let order: Vec<Metric> = Metric::ordered(&s.performance_metric_order).collect();
        let rows: Vec<Value> = order.iter().enumerate().map(|(i,m)| {
            let shown = s.performance_visible_metrics() & m.bit() != 0;
            let mut actions = vec![
                json!({"action":"perf_metric_up","value":m.bit().to_string(),"label":"上移","disabled":!active||i==0}),
                json!({"action":"perf_metric_down","value":m.bit().to_string(),"label":"下移","disabled":!active||i+1==order.len()})
            ];
            let _ = &mut actions;
            json!({"id":m.bit().to_string(),"title":m.label(),"meta":if shown {"已显示"} else {"未显示"},"tone":if shown {"ok"} else {"muted"},"actions":actions})
        }).collect();
        resident.push(json!({"kind":"list","label":"自由搭配的指标顺序","desc":"打开下方所需指标，再用上移、下移调整常驻条中的顺序。温度关闭时，温度指标即使保留选择也不会显示。","rows":rows,"empty":"没有指标"}));
        for m in Metric::ALL {
            let is_temp = matches!(m, Metric::GpuTemp | Metric::CpuTemp);
            resident.push(json!({"kind":"switch","key":format!("perf_metric:{}",m.bit()),"label":m.label(),"desc":"在自由搭配的性能条中显示。","value":s.performance_metrics & m.bit()!=0,"disabled":!active||(is_temp&&!s.performance_temperature)}));
        }
        resident.push(json!({"kind":"action","action":"reset_perf_order","label":"恢复默认顺序","desc":"恢复 CPU、GPU、内存等十二项指标的标准排列；不改变已选指标。","button":"恢复默认顺序","variant":"subtle","disabled":!active||s.performance_metric_order.is_empty()}));
    }
    let views: Vec<Value> = View::ALL.iter().map(|v| json!({"value":v.key(),"label":v.label()})).collect();
    json!({"id":"perf","title":"系统性能","subtitle":"把处理器的呼吸、网络的脉搏和磁盘的忙碌，收进岛的一条细线里。",
        "sections":[
            {"id":"perf-resident","title":"温度与常驻显示","items":resident},
            {"id":"perf-expanded","title":"展开页","items":[
                {"kind":"segmented","key":"performance_view","label":"默认展开页面","value":s.performance_view.key(),"options":views,"disabled":!active},
                {"kind":"note","text":"展开时先显示这一页。在总览里点卡片可进入详情，返回键回到总览；程序排行和分区容量只在展开性能页时统计，收起后停止。"}
            ]}
        ]})
}

fn wireless_page(app: &App) -> Value {
    let s = &app.settings;
    let on = app.module_on(crate::app::BLUETOOTH_PAGE);
    let active = on && s.show_bluetooth;
    let mut items = vec![
        page_switch(crate::app::BLUETOOTH_PAGE,"启用无线设备","查看蓝牙电量和 2.4G 接收器状态；关闭后停止读取设备电量。",app),
        json!({"kind":"switch","key":"show_bluetooth","label":"无线设备电量","desc":"收起时显示耳机、鼠标等设备的电量，最多两台。台式机也可用。","value":s.show_bluetooth,"disabled":!on}),
        json!({"kind":"segmented","key":"bluetooth_resident_style","label":"常驻样式","value":if s.bluetooth_resident_style==0 {"ring"} else {"minimal"},"options":[{"value":"ring","label":"环 + 读数"},{"value":"minimal","label":"只显示环"}],"desc":if s.bluetooth_resident_style==0 {"显示电量环和读数。"} else {"电量偏低或充电时显示读数。"},"disabled":!active}),
        json!({"kind":"segmented","key":"bluetooth_resident_custom","label":"常驻设备","value":if s.bluetooth_resident_custom {"custom"} else {"auto"},"options":[{"value":"auto","label":"自动"},{"value":"custom","label":"自定义"}],"desc":if s.bluetooth_resident_custom {"优先显示所选设备中电量较低的设备。"} else {"自动挑电量最低的设备常驻。"},"disabled":!active})
    ];
    if active && s.bluetooth_resident_custom {
        let eligible: Vec<_> = app.wireless_devices.iter().filter(|d| crate::bluetooth_ui::wireless_resident_eligible(d)).collect();
        if eligible.is_empty() {
            items.push(json!({"kind":"note","text":"连接可常驻的无线设备后，可以在这里勾选希望显示在岛上的设备。"}));
        } else {
            let rows: Vec<Value> = eligible.iter().map(|d| {
                let pinned = s.bluetooth_pinned.contains(&d.id);
                json!({"id":d.id,"title":d.summary(),"subtitle":"自定义常驻设备","meta":if pinned {"已固定"} else {"未固定"},"tone":if pinned {"ok"} else {"muted"},"actions":[{"action":"wireless_pin_toggle","value":d.id,"label":if pinned {"取消常驻"} else {"常驻显示"}}]})
            }).collect();
            items.push(json!({"kind":"list","label":"可常驻的无线设备","desc":"仅列出当前可显示电量的设备。","rows":rows,"empty":"连接可常驻的无线设备后可以在这里勾选"}));
        }
    }
    items.push(json!({"kind":"stats","items":[{"label":"当前设备","value":format!("{} 台",app.wireless_devices.len()),"tone":"muted"}]}));
    items.push(json!({"kind":"switch","key":"bluetooth_battery_notifications","label":"岛上提示","desc":"接上电源、充满或电量偏低时提醒。","value":s.bluetooth_battery_notifications,"disabled":!on}));
    items.push(json!({"kind":"action","action":"open_wireless_page","label":"打开无线设备页","desc":"收起设置并在岛上查看当前无线设备及电量详情。","button":"打开","disabled":!on}));
    if !on { items.push(json!({"kind":"note","tone":"warn","text":"无线设备模块已关闭。开启后才会读取设备并显示电量。"})); }
    json!({"id":"wireless","title":"无线设备","subtitle":"看看耳机、鼠标和接收器的电量，不必把每件外设都点开一遍。","sections":[{"id":"wireless-battery","title":"无线设备电量","items":items}]})
}

fn time_page(app: &App) -> Value {
    use crate::app::{FOCUS_PAGE, TIME_ISLAND_PAGE, TODO_PAGE};
    let s = &app.settings;
    let on = app.module_on(TIME_ISLAND_PAGE);
    let mut opts = vec![json!({"value":"none","label":"不显示快捷入口"})];
    for &page in &s.page_order {
        if page==TIME_ISLAND_PAGE || page==TODO_PAGE || !app.module_on(page) { continue; }
        if let Some(name)=PAGE_NAMES.get(page) { opts.push(json!({"value":page.to_string(),"label":name})); }
    }
    let value = s.time_island_shortcut.map(|p| p.to_string()).unwrap_or_else(||"none".into());
    let name = s.time_island_shortcut.and_then(|p| PAGE_NAMES.get(p).copied()).unwrap_or("不显示快捷入口");
    let _ = FOCUS_PAGE;
    json!({"id":"time","title":"时光岛","subtitle":"拖动时间轴，查看天气与安排；在底部放一个最常用的去向。",
        "sections":[{"id":"time-shortcut","title":"快捷入口","items":[
            page_switch(TIME_ISLAND_PAGE,"启用时光岛","关闭后岛上不再显示时光岛入口；快捷入口偏好仍保留。",app),
            {"kind":"select","key":"time_island_shortcut","label":"底部快捷入口","desc":"选择时光岛底部的快捷入口。所选页面关闭后，入口自动隐藏；待办与时光岛自身不能作为这里的快捷入口。","value":value,"options":opts,"disabled":!on},
            {"kind":"stats","items":[{"label":"当前快捷入口","value":name,"tone":"muted"}]}
        ]},
        {"id":"time-about","title":"关于这一页","items":[
            {"kind":"note","text":"这里的设置只决定时光岛底部的快捷入口。时间轴上的天气来自天气模块，日程来自日历，待办来自待办模块；对应模块关闭后，相关内容不会显示。"},
            {"kind":"action","action":"open_time_page","label":"打开时光岛","desc":"收起设置并切换到岛上的时光岛页面。","button":"打开","disabled":!on}
        ]}]})
}

fn mail_page(app: &App) -> Value {
    use crate::app::{MAIL_PAGE, QUOTA_PAGE};
    let s = &app.settings;
    let on = app.module_on(MAIL_PAGE);
    let account_rows = crate::notice_glass::mail_account_items(app);
    let mut account_controls = Vec::new();
    for index in 0..app.mail.accounts.len() {
        account_controls.push(crate::notice_glass::mail_account_enabled_item(app, index));
        if let Some(proxy) = crate::notice_glass::mail_account_proxy_item(app, index) {
            account_controls.push(proxy);
        }
    }
    let mut sections = vec![
        json!({"id":"mail-notify","title":"邮件提醒","items":[
            {"kind":"switch","key":"mail_code_only_notifications","label":"仅提醒验证码邮件","desc":"所有邮箱共用。其他邮件静默收进列表，可随时查看。","value":s.mail_code_only_notifications,"disabled":!on},
            {"kind":"switch","key":"mail_code","label":"验证码高亮","desc":"识别到验证码时在岛上放大显示，点击即复制。","value":s.mail_code,"disabled":!on},
            {"kind":"switch","key":"mail_code_popup","label":"避让时弹出验证码","desc":"自动避让时短暂显示新收到的验证码，点击即可复制。","value":s.mail_code_popup,"disabled":!on || !s.mail_code},
            {"kind":"switch","key":"mail_sync_operations","label":"同步邮件操作到邮箱","desc":"已读、删除和恢复同步到邮箱；关闭时只整理汐屿里的记录。","value":s.mail_sync_operations,"disabled":!on},
            {"kind":"choice_cards","key":"mail_code_hide_seconds","label":"验证码隐藏","desc":"明确有效时长更短时提前隐藏；主动查看后 15 秒再次隐藏。","value":s.mail_code_hide_seconds.to_string(),
                "options":[{"value":"30","label":"30 秒"},{"value":"60","label":"60 秒"},{"value":"300","label":"5 分钟"}],"disabled":!on},
            {"kind":"choice_cards","key":"mail_interval","label":"检查间隔","desc":"支持推送的邮箱实时收信；间隔只用于不支持推送的邮箱。","value":s.mail_interval.to_string(),
                "options":[{"value":"60","label":"60 秒"},{"value":"120","label":"120 秒"},{"value":"300","label":"5 分钟"}],"disabled":!on}
        ]}),
        json!({"id":"mail-meeting","title":"会议提醒","items":[
            {"kind":"choice_cards","key":"mail_ics","label":"会议提前","desc":"与邮件中的会议邀请共用提醒，同一场会议只提醒一次。","value":s.mail_ics.to_string(),
                "options":[{"value":"5","label":"5 分钟"},{"value":"15","label":"15 分钟"},{"value":"30","label":"30 分钟"}],"disabled":!on}
        ]}),
    ];
    if !app.mail.note.is_empty() {
        sections[0]["items"].as_array_mut().unwrap().push(json!({"kind":"note","text":app.mail.note,"tone":if app.mail.testing.is_some() {"info"} else {"muted"}}));
    }
    let form = &app.mail.form;
    let mut form_items = vec![
        json!({"kind":"select","key":"mail_form_provider","label":"邮箱服务","desc":"选择服务商会自动使用对应的 IMAP 服务器；Outlook / Hotmail 需要 OAuth，当前不支持。","value":form.provider.key(),
            "options":crate::mail::Provider::ALL.iter().map(|p| json!({"value":p.key(),"label":p.label()})).collect::<Vec<_>>(),"disabled":!on || app.mail.testing.is_some()}),
        json!({"kind":"note","text":form.provider.hint(),"tone":if form.provider==crate::mail::Provider::Microsoft {"warn"} else {"muted"}}),
    ];
    if form.provider == crate::mail::Provider::Custom {
        form_items.push(json!({"kind":"text","key":"mail_form_host","label":"IMAP 主机","desc":"只填域名或 IPv4 地址，不带网址、端口或路径；仅支持 TLS 连接。","value":form.custom.host,"placeholder":"例如 imap.example.com","max_length":253,"disabled":!on || app.mail.testing.is_some()}));
        form_items.push(json!({"kind":"text","key":"mail_form_port","label":"TLS 端口","desc":"通常为 993；不支持 143 / STARTTLS 或明文。","value":form.custom.port.to_string(),"placeholder":"993","max_length":5,"disabled":!on || app.mail.testing.is_some()}));
        form_items.push(json!({"kind":"text","key":"mail_form_username","label":"登录用户名","desc":"留空使用上面的邮箱地址。修改服务器或用户名后需要重新填写授权码。","value":form.custom.username,"placeholder":"留空使用邮箱地址","max_length":256,"disabled":!on || app.mail.testing.is_some()}));
    }
    if form.provider != crate::mail::Provider::Microsoft {
        form_items.push(json!({"kind":"text","key":"mail_form_email","label":"邮箱地址","desc":"完整邮箱地址，例如 name@example.com。","value":form.email,"placeholder":"name@example.com","max_length":320,"disabled":!on || app.mail.testing.is_some()}));
        if form.provider == crate::mail::Provider::Gmail {
            form_items.push(json!({"kind":"switch","key":"mail_form_proxy","label":"使用 Windows 代理连接 Gmail","desc":"Gmail 通常需要系统代理才能稳定连接；关闭时直接连接 imap.gmail.com。","value":form.use_windows_proxy,"disabled":!on || app.mail.testing.is_some()}));
        }
        form_items.push(json!({"kind":"text","key":"mail_form_password","label":"授权码 / 应用专用密码","desc":"不是邮箱登录密码。授权码只写入 Windows 凭据管理器；输入后点「保存凭据」，页面不会回显。","value":"","secret":true,"configured":!form.password.is_empty(),"placeholder":"输入邮箱授权码","max_length":1024,"disabled":!on || app.mail.testing.is_some()}));
        form_items.push(json!({"kind":"note","text":"填写完成后先测试连接，再保存并开始监控。授权码只保存在 Windows 凭据管理器，不会写入设置文件或显示在快照中。","tone":"muted"}));
        form_items.push(json!({"kind":"action","action":"mail_form_test","label":"测试连接","desc":"用当前表单中的服务器、账号和授权码进行一次只读登录验证。","button":"测试连接","disabled":!on || app.mail.testing.is_some(),"busy":app.mail.testing.is_some()}));
        form_items.push(json!({"kind":"action","action":"mail_form_save","label":"保存并开始监控","desc":"先写入 Windows 凭据管理器，再把账号加入监控列表并连接。","button":"保存并开始监控","tone":"primary","disabled":!on || app.mail.testing.is_some()}));
        form_items.push(json!({"kind":"action","action":"mail_form_reset","label":"清空表单","desc":"清空正在填写的地址、授权码和自定义服务器草稿；不会影响已经保存的账号。","button":"清空","disabled":app.mail.testing.is_some()}));
    }
    sections.push(json!({"id":"mail-form","title":"添加邮箱","hint":"填写服务商、邮箱地址与授权码即可直接添加；测试与保存都在玻璃设置页内完成。","items":form_items}));
    let mut account_items = vec![json!({"kind":"list","key":"mail-accounts-list","rows":account_rows,"empty":"还没有邮箱账号。可在上方「添加邮箱」填写服务商、邮箱与授权码。"})];
    account_items.extend(account_controls);
    sections.push(json!({"id":"mail-accounts","title":"邮箱账号",
        "hint":"测试、暂停、代理与移除直接作用于真实账号；凭据只保存在 Windows 凭据管理器，不送到设置页。",
        "items":account_items}));
    let _ = QUOTA_PAGE;
    json!({"id":"mail","title":"邮箱","subtitle":"验证码、提醒节奏与邮箱账号，都在一个安静的地方。","sections":sections})
}

fn quota_page(app: &App) -> Value {
    crate::quota_glass_page::quota_page(app)
}

fn calendar_page(app: &App) -> Value {
    use crate::app::CALENDAR_PAGE;
    let s = &app.settings;
    let on = app.module_on(CALENDAR_PAGE);
    let mut account_items = Vec::new();
    if let Some(cfg) = app.calendar.config.as_ref() {
        let count = app.calendar.events.len();
        let status = if app.calendar.connected {
            if count == 0 && !app.calendar.warning.is_empty() { "已连接 · 日程同步不完整".to_owned() }
            else { format!("已连接 · 未来 24 小时 {count} 个日程") }
        } else if app.calendar.failures == 0 { "正在连接…".to_owned() }
        else { format!("上次连接失败 · 已知 {count} 个日程") };
        account_items.push(json!({"kind":"stats","items":[
            {"label":"平台","value":cfg.provider.label(),"tone":"muted"},
            {"label":"账号","value":cfg.username,"tone":"muted"},
            {"label":"最后同步","value":if app.calendar.last_sync.is_empty() {"—"} else {app.calendar.last_sync.as_str()},"tone":"muted"},
            {"label":"连接状态","value":status,"tone":if app.calendar.connected {"ok"} else {"warn"}}
        ]}));
        account_items.push(json!({"kind":"list","key":"calendar-account-actions","rows":[{"id":"calendar","title":cfg.provider.label(),"subtitle":status,
            "meta":format!("{count} 个日程"),"actions":[
                {"action":"calendar_sync","value":cfg.provider.label(),"label":"立即同步","busy":app.calendar.testing},
                {"action":"calendar_forget","value":cfg.provider.label(),"label":"断开","tone":"danger"}
            ]}],"desc":"只读同步。断开连接会清除保存的凭据。"}));
        if !app.calendar.warning.is_empty() { account_items.push(json!({"kind":"note","text":format!("同步提示：{}",app.calendar.warning),"tone":"warn"})); }
        if !app.calendar.error.is_empty() { account_items.push(json!({"kind":"note","text":app.calendar.error,"tone":"danger"})); }
    } else {
        account_items.push(json!({"kind":"note","text":"还没有连接日历。添加飞书、钉钉、企业微信、iCloud、CalDAV 或 Exchange 日历，或导入 .ics 文件。"}));
    }
    if !app.calendar.note.is_empty() { account_items.push(json!({"kind":"note","text":app.calendar.note,"tone":if app.calendar.note_error {"danger"} else {"info"}})); }
    if !app.calendar.import_note.is_empty() { account_items.push(json!({"kind":"note","text":app.calendar.import_note,"tone":"muted"})); }
    account_items.push(json!({"kind":"action","action":"calendar_import","label":"导入 .ics 文件","desc":"从本地日历文件导入只读日程，文件选择由系统窗口完成。","button":"选择文件","disabled":app.calendar.testing}));
    let form = &app.calendar.form;
    let mut form_items = vec![
        json!({"kind":"select","key":"calendar_form_provider","label":"日历平台","desc":"飞书、钉钉、企业微信使用平台提供的账号凭据；iCloud 使用 Apple ID 与 App 专用密码；也可连接自建 CalDAV 或 Exchange。","value":form.provider.key(),
            "options":crate::calendar::Provider::ALL.iter().map(|p| json!({"value":p.key(),"label":p.label()})).collect::<Vec<_>>(),"disabled":!on || app.calendar.testing}),
    ];
    if form.provider.custom_server() {
        form_items.push(json!({"kind":"text","key":"calendar_form_server","label":"服务器地址","desc":"填写 https:// 开头的 CalDAV 或 ActiveSync 服务器地址。","value":form.server,"placeholder":form.provider.server_hint(),"max_length":512,"disabled":!on || app.calendar.testing}));
    } else {
        form_items.push(json!({"kind":"note","text":format!("服务器：{}",form.provider.server()),"tone":"muted"}));
    }
    form_items.extend(vec![
        json!({"kind":"text","key":"calendar_form_username","label":"用户名 / 账号","desc":"填写平台提供的登录账号；也可以粘贴平台生成的「用户名 + 密码」文本，会自动识别。","value":form.username,"placeholder":"输入用户名或粘贴账号信息","max_length":512,"disabled":!on || app.calendar.testing}),
        json!({"kind":"text","key":"calendar_form_password","label":"密码","desc":"只用于本次连接测试；测试成功后存入 Windows 凭据管理器，页面不会回显。","value":"","secret":true,"configured":!form.password.is_empty(),"placeholder":"输入平台生成的密码","max_length":1024,"disabled":!on || app.calendar.testing}),
        json!({"kind":"note","text":"连接成功后自动保存，密码只保存在 Windows 凭据管理器。也可以在下方「导入 .ics 文件」导入本地只读日程。","tone":"muted"}),
        json!({"kind":"action","action":"calendar_form_test","label":"测试并保存","desc":"先验证平台与账号，成功后保存连接；失败不会写入设置。","button":"测试并保存","tone":"primary","disabled":!on || app.calendar.testing,"busy":app.calendar.testing}),
        json!({"kind":"action","action":"calendar_form_reset","label":"清空表单","desc":"清空账号、服务器和密码草稿，不影响已保存的连接。","button":"清空","disabled":app.calendar.testing}),
    ]);
    json!({"id":"schedule","title":"日程","subtitle":"月历、邮件邀请与工作日程，只在需要时安静提醒。","sections":[
        {"id":"calendar-sync","title":"同步与提醒","items":[
            {"kind":"switch","key":"calendar_auto_sync","label":"自动同步","desc":"每 5 分钟更新日程；关闭后可点「立即同步」。","value":s.calendar_auto_sync,"disabled":!on},
            {"kind":"choice_cards","key":"mail_ics","label":"会议提前","desc":"与邮件里的会议邀请共用提醒，同一场会议只提醒一次。","value":s.mail_ics.to_string(),
                "options":[{"value":"5","label":"5 分钟"},{"value":"15","label":"15 分钟"},{"value":"30","label":"30 分钟"}],"disabled":!on}
        ]},
        {"id":"calendar-accounts","title":"日历账号","items":account_items},
        {"id":"calendar-form","title":"添加或更换日历账号","hint":"在玻璃设置内直接选择平台、填写账号并测试连接；凭据不会回显。","items":form_items}
    ]})
}

fn weather_page(app: &App) -> Value {
    use crate::app::WEATHER_PAGE;
    let s = &app.settings;
    let on = app.module_on(WEATHER_PAGE);
    let source = &app.weather_source;
    use crate::qweather::Provider;
    let mut rows = Vec::new();
    for (index, place) in s.weather_saved.iter().enumerate() {
        let current = s.weather_position.as_ref() == Some(place);
        rows.push(json!({"id":index.to_string(),"title":place.label,"subtitle":place.region,"meta":if current {"当前城市"} else {"已保存"},
            "tone":if current {"ok"} else {"muted"},"active":current,"actions":[
                {"action":"weather_select","value":index.to_string(),"label":if current {"刷新天气"} else {"设为当前"}},
                {"action":"weather_remove","value":index.to_string(),"label":"移除","tone":"danger"}
            ]}));
    }
    let mut source_items = vec![
        json!({"kind":"choice_cards","key":"weather_provider","label":"天气来源","desc":"Open-Meteo 免密钥即可使用；和风天气需要自备官方 API Host 与 Key。切换来源在点「应用并保存」后生效。",
            "value":match source.selected { Provider::OpenMeteo=>"open-meteo", Provider::Qweather=>"qweather" },"disabled":!on,
            "options":[
                {"value":"open-meteo","label":"Open-Meteo","desc":"自动定位与全球预报，不需要账号或密钥。"},
                {"value":"qweather","label":"和风天气","desc":"使用你自己的 GeoAPI 与天气预报凭据，本机每月最多 5,000 次请求。"}
            ]}),
    ];
    if source.selected == Provider::Qweather {
        let state = if source.glass_testing() { "正在测试连接…" }
            else if source.glass_tested() { "连接测试通过，可以搜索并选择城市。" }
            else if source.glass_test_error().is_some() { "连接测试未通过，请检查后重试。" }
            else if source.glass_ready() { "已配置和风连接；修改 Host 或 Key 后需要重新测试。" }
            else { "尚未测试连接。先填写官方 Host 与 Key，再测试连接。" };
        source_items.push(json!({"kind":"text","key":"weather_host","label":"API Host","desc":"和风控制台为 Key 分配的官方 API Host，例如 abc.re.qweatherapi.com；不要填写网页地址。","value":source.host,"placeholder":"你的和风 API Host","max_length":512,"disabled":!on || source.glass_testing()}));
        source_items.push(json!({"kind":"text","key":"weather_key","label":"API Key","desc":"仅用于本次测试与保存。Key 只进入宿主内存和 Windows 凭据管理器，不会写入设置文件或回显到玻璃页面。","value":"","secret":true,"configured":!source.key.is_empty() || !source.config.credential.is_empty(),"placeholder":"输入和风 API Key","max_length":512,"disabled":!on || source.glass_testing()}));
        source_items.push(json!({"kind":"note","text":state,"tone":if source.glass_test_error().is_some() {"warn"} else if source.glass_tested() {"info"} else {"muted"}}));
        if let Some(error) = source.glass_test_error() {
            source_items.push(json!({"kind":"note","tone":"warn","text":error}));
        }
        source_items.push(json!({"kind":"action","action":"weather_test","label":"测试连接","desc":"检查凭据是否有效，以及城市搜索、实况和七日预报是否可用。","button":"测试连接","disabled":!on || source.glass_testing(),"busy":source.glass_testing()}));
        if !source.key.is_empty() {
            source_items.push(json!({"kind":"action","action":"weather_clear_key","label":"丢弃刚输入的 API Key","desc":"只清除本次草稿，不影响已保存的和风凭据。","button":"清除草稿","disabled":source.glass_testing()}));
        }
        if source.glass_ready() || source.glass_tested() {
            source_items.push(json!({"kind":"text","key":"weather_query","label":"搜索城市","desc":"输入中文名称或拼音；至少两个英文字母或一个汉字即可匹配城市、县和区。","value":source.query,"placeholder":"例如 杭州 / hangzhou","max_length":120,"disabled":!on}));
            source_items.push(json!({"kind":"text","key":"weather_province","label":"省份（可选）","desc":"同名城市较多时填写省份或上级行政区，帮助缩小搜索范围。","value":source.province,"placeholder":"例如 浙江","max_length":80,"disabled":!on}));
            source_items.push(json!({"kind":"action","action":"weather_search","label":"搜索候选城市","desc":"使用当前连接搜索；搜索和刷新都会计入本机每月请求额度。","button":"搜索","disabled":!on || source.query.trim().is_empty(),"busy":source.glass_search_pending()}));
            if source.glass_search_pending() {
                source_items.push(json!({"kind":"note","text":"正在匹配城市…","tone":"info"}));
            }
            if let Some(error) = source.glass_search_error() {
                source_items.push(json!({"kind":"note","tone":"warn","text":error}));
            }
            let choices: Vec<Value> = source.glass_results().into_iter().enumerate().map(|(index,(name,region))| json!({
                "id":index.to_string(),"title":name,"subtitle":if region.is_empty() {"搜索候选"} else {region.as_str()},"meta":"候选","tone":"muted","active":source.glass_choice()==Some(index),
                "actions":[{"action":"weather_choose","value":index.to_string(),"label":"选择"}]
            })).collect();
            if !choices.is_empty() {
                source_items.push(json!({"kind":"list","key":"weather-search-results","label":"搜索结果","desc":"点击「选择」确定要应用的城市。","rows":choices}));
            }
            let selected_name = source.glass_choice().and_then(|i|source.glass_results().get(i).map(|(name,_)|name.clone())).or_else(||source.picked.as_ref().map(|p|p.position.label.clone()));
            if let Some(name) = selected_name {
                source_items.push(json!({"kind":"note","text":format!("将要应用的城市：{name}。点击「应用并保存」后生效。"),"tone":"info"}));
            }
            source_items.push(json!({"kind":"action","action":"weather_apply","label":"应用并保存来源与城市","desc":"保存后切换到所选天气来源；和风凭据仅写入 Windows 凭据管理器，并替换旧的已保存凭据。","button":"应用并保存","tone":"primary","disabled":!on || source.glass_testing()}));
        }
        if source.glass_test_error().is_none() {
            if let Some((message, error)) = source.glass_message() {
                source_items.push(json!({"kind":"note","text":message,"tone":if error {"warn"} else {"info"}}));
            }
        }
        source_items.push(json!({"kind":"note","text":"汐屿限制本机每自然月最多 5,000 次请求，包含搜索、测试、刷新和失败尝试；不能限制同账号其他设备、应用或项目的用量。","tone":"muted"}));
    } else {
        source_items.push(json!({"kind":"note","text":"Open-Meteo 不需要密钥。选择后点「应用并保存」，即可切回免密钥天气来源。","tone":"muted"}));
        source_items.push(json!({"kind":"action","action":"weather_apply","label":"应用并保存天气来源","desc":"保存后天气会使用 Open-Meteo，自动定位继续工作。","button":"应用并保存","tone":"primary","disabled":!on}));
        if let Some((message, error)) = source.glass_message() {
            source_items.push(json!({"kind":"note","text":message,"tone":if error {"warn"} else {"info"}}));
        }
    }
    json!({"id":"weather","title":"天气","subtitle":"当地天气、降雨与七日预报；来源、凭据和城市都在这里设置。","sections":[
        {"id":"weather-source","title":"天气来源","hint":"和风连接测试和城市搜索直接在当前页面完成；密钥不回显。","items":source_items},
        {"id":"weather-cities","title":"已保存的城市","items":[
            {"kind":"stats","items":[
                {"label":"当前城市","value":if s.weather_city.is_empty() {"自动定位"} else {s.weather_city.as_str()},"tone":"ok"},
                {"label":"已保存","value":format!("{} 个城市",s.weather_saved.len()),"tone":"muted"}
            ]},
            {"kind":"list","key":"weather-city-list","rows":rows,"empty":"还没有保存的城市。自动定位会继续工作；可在上方搜索并应用和风城市。","disabled":!on}
        ]}
    ]})
}

#[cfg(feature = "sdk-js")]
fn plugin_field_options(field: &Value, current: &str) -> Vec<Value> {
    match field["type"].as_str().unwrap_or_default() {
        "choice" => field["choices"].as_array().into_iter().flatten().filter_map(|choice| {
            Some(json!({"value":choice["value"].as_str()?,"label":choice["label"].as_str()?}))
        }).collect(),
        "timezone" => {
            let mut zones: std::collections::BTreeSet<String> = crate::plugin_setting_catalog::timezone_cities("").map(|c| String::from(c.zone)).collect();
            if !current.is_empty() { zones.insert(String::from(current)); }
            zones.into_iter().map(|zone| { let label = zone.clone(); json!({"value":zone,"label":label}) }).collect()
        }
        "icon" => crate::plugin_setting_catalog::ICONS.iter().map(|icon| json!({"value":icon.name,"label":icon.label})).collect(),
        "color" => crate::plugin_setting_catalog::COLORS.iter().map(|color| json!({"value":color.name,"label":color.label})).collect(),
        _ => Vec::new(),
    }
}

#[cfg(feature = "sdk-js")]
fn plugin_glass_fields(id: &str, detail: &Value) -> (Vec<Value>, Vec<String>) {
    let mut items = Vec::new();
    let mut unsupported = Vec::new();
    let Some(fields) = detail["fields"].as_array() else { return (items, unsupported) };
    for field in fields {
        let Some(raw_key) = field["key"].as_str() else { continue };
        let key = format!("plugin_field:{id}:{raw_key}");
        let label = field["label"].as_str().unwrap_or(raw_key);
        let value = field["value"].as_str().unwrap_or_default();
        match field["type"].as_str().unwrap_or_default() {
            "text" => {
                let multiline = field["multiline"].as_bool().unwrap_or(false);
                items.push(json!({"kind":"text","key":key,"label":label,
                    "desc":if multiline {"最多 80 个字符，支持多行；修改后点击保存提交。"} else {"最多 80 个字符；离开输入框或按 Enter 保存。"},
                    "value":value,"textarea":multiline,"max_length":80}));
            }
            "date" => items.push(json!({"kind":"text","key":key,"label":label,"desc":"格式：年-月-日，例如 2026-12-19。","value":value,"placeholder":"2026-12-19","max_length":10})),
            "time" => items.push(json!({"kind":"text","key":key,"label":label,"desc":"24 小时制；格式：时:分，例如 09:30。","value":value,"placeholder":"09:30","max_length":5})),
            "switch" => items.push(json!({"kind":"switch","key":key,"label":label,"desc":"插件宿主会校验并应用这项设置。","value":value == "true"})),
            "choice" => {
                let options = plugin_field_options(field, value);
                items.push(json!({"kind":"choice_cards","key":key,"label":label,"desc":"选择后由插件宿主校验并应用。","value":value,"options":options}));
            }
            "number" => {
                let min = field["min"].as_f64().unwrap_or(0.0);
                let max = field["max"].as_f64().unwrap_or(min + 100.0);
                let step = field["step"].as_f64().filter(|v| *v > 0.0).unwrap_or(1.0);
                let mut item = json!({"kind":"number","key":key,"label":label,"desc":"步进与范围由插件声明；离开输入框或按 Enter 保存。",
                    "value":value.parse::<f64>().unwrap_or(min),"min":min,"max":max,"step":step});
                if let Some(unit) = field["unit"].as_str() { item["unit"] = json!(unit); }
                items.push(item);
            }
            "timezone" => {
                let options = plugin_field_options(field, value);
                items.push(json!({"kind":"select","key":key,"label":label,"desc":"IANA 时区；由插件宿主校验。","value":value,"options":options}));
            }
            "icon" => {
                let options = plugin_field_options(field, value);
                items.push(json!({"kind":"select","key":key,"label":label,"desc":"从汐屿提供的图标集中选择。","value":value,"options":options}));
            }
            "color" => {
                let options = plugin_field_options(field, value);
                items.push(json!({"kind":"select","key":key,"label":label,"desc":"从汐屿提供的强调色中选择。","value":value,"options":options}));
            }
            "weekdays" => items.push(json!({"kind":"weekdays","key":key,"label":label,"desc":"按星期选择；留空表示不限制星期。","value":value})),
            "list" => {
                let mut children = Vec::new();
                for child in field["item"].as_array().into_iter().flatten() {
                    let current = child["default"].as_str().unwrap_or_default();
                    let kind = child["type"].as_str().unwrap_or_default();
                    let options = plugin_field_options(child, current);
                    let mut entry = json!({"key":child["key"],"label":child["label"],"kind":kind,"default":current,"options":options});
                    for key in ["min", "max", "step", "unit", "precision"] {
                        if !child[key].is_null() { entry[key] = child[key].clone(); }
                    }
                    children.push(entry);
                }
                // Field 的序列化清单使用 maxItems 键；旧快照兼容下也接受 snake_case。
                let max_items = field["maxItems"].as_u64().or_else(|| field["max_items"].as_u64()).unwrap_or(1);
                items.push(json!({"kind":"plugin_list","key":key,"label":label,"desc":format!("最多 {max_items} 项；修改字段后离开输入框或切换选项即可保存，增删条目会立即保存。"),"value":value,"fields":children,"max_items":max_items}));
            }
            _ => unsupported.push(String::from(label)),
        }
    }
    (items, unsupported)
}

#[cfg(feature = "sdk-js")]
fn plugin_field_patch(app: &mut App, key: &str, value: &Value) -> Result<bool, String> {
    let rest = key.strip_prefix("plugin_field:").ok_or_else(|| String::from("插件设置键无效"))?;
    let (id, field) = rest.split_once(':').ok_or_else(|| String::from("插件设置键无效"))?;
    if id.is_empty() || field.is_empty() { return Err(String::from("插件设置键无效")); }
    app.plugins.web_save_field(id, field, value).map_err(|e| format!("{e}"))?;
    Ok(false)
}

#[cfg(feature = "sdk-js")]
fn plugins_page(app: &App, _selected: Option<&str>) -> Value {
    app.plugins.glass_page()
}

#[cfg(not(feature = "sdk-js"))]
fn plugins_page(_app: &App, _selected: Option<&str>) -> Value {
    json!({"id":"plugins","title":"插件","subtitle":"当前构建没有包含插件运行时。","sections":[
        {"id":"plugin-list","title":"插件","items":[{"kind":"note","text":"插件页面需要启用 sdk-js 特性构建的汐屿。其他设置不受影响。"}]}
    ]})
}

/// 返回给 WebView 的页面集合。未知或尚未迁移的页不在数组里，前端保留明确的占位与旧版入口。
pub fn pages(app: &App) -> Value { pages_scoped(app, None) }

/// 与 `pages` 相同；插件详情属于瞬态导航，只由宿主传入，不写入用户配置。
pub fn pages_scoped(app: &App, plugin_detail: Option<&str>) -> Value {
    json!([appearance_page(app), position_page(app), pages_page(app), music_page(app), focus_page(app), todo_page(app), notify_page(app),
        mail_page(app), calendar_page(app), quota_page(app), weather_page(app), performance_page(app), wireless_page(app), time_page(app), plugins_page(app, plugin_detail), about_page(app)])
}

/// 为非经典设置窗推进插件市场下载任务；返回是否仍有任务需要继续轮询。
pub fn poll_plugins(app: &mut App) -> bool {
    #[cfg(feature = "sdk-js")]
    { app.plugins.web_poll_market(); app.plugins.web_market_active() }
    #[cfg(not(feature = "sdk-js"))]
    { let _ = app; false }
}

/// 在任何写入发生前检查字段名和值域，避免未知字段或拼写错误的枚举被静默当成默认值。
fn validate_patch(app: &App, key: &str, value: &Value) -> Result<(), String> {
    let flags = [
        "glass_blur", "oled_shift", "minimal", "pet", "avoid_top_bar", "show_clock",
        "show_battery", "show_weather", "show_bluetooth", "show_performance", "quota_compact",
        "show_page_shortcuts", "hide_page_arrows", "island_lyrics", "lyrics_enabled",
        "water_remind", "sit_remind", "lunch_rest", "clipboard_history", "calendar_read_tasks",
        "calendar_tasks_auto_sync", "notifications", "system_hud", "input_language_hud",
        "bluetooth_notifications", "notification_preview", "wechat_notifications", "wechat_tray_open",
        "wecom_notifications", "feishu_notifications", "dingtalk_notifications",
        "performance_temperature", "bluetooth_battery_notifications", "mail_code_only_notifications",
        "mail_code", "mail_code_popup", "mail_sync_operations", "calendar_auto_sync", "mail_form_proxy",
    ];
    let numbers = [
        "island_size", "island_offset", "lyric_timing", "focus_minutes", "rest_minutes", "water_goal",
        "water_minutes", "serving_ml", "water_start", "water_end", "sit_minutes", "lunch_start",
        "lunch_end", "mail_code_hide_seconds", "mail_interval", "mail_ics",
    ];
    let texts = [
        "skin", "island_shape", "display_id", "dock", "notify_mode", "wechat_wake_method",
        "wechat_wake_shortcut", "performance_bar", "performance_view", "bluetooth_resident_style",
        "bluetooth_resident_custom", "time_island_shortcut", "mail_form_provider", "mail_form_email",
        "mail_form_host", "mail_form_username", "mail_form_password", "calendar_form_provider",
        "calendar_form_server", "calendar_form_username", "calendar_form_password",
        "weather_provider", "weather_host", "weather_key", "weather_query", "weather_province",
        "quota_form_provider", "quota_form_relay_mode", "quota_form_region", "quota_form_source",
        "quota_form_alias", "quota_form_user_id", "quota_form_secret",
    ];
    if flags.contains(&key) {
        if value.as_bool().is_none() { return Err("这个设置项需要一个开关值".into()); }
        return Ok(());
    }
    if numbers.contains(&key) {
        if as_i64(value).is_none() { return Err("这个设置项需要一个数字".into()); }
        return Ok(());
    }
    if key == "top_bar_on_top" {
        if value.as_bool().is_none() && !matches!(value.as_str(), Some("above" | "below")) {
            return Err("置顶方式无效".into());
        }
        return Ok(());
    }
    if let Some(rest) = key.strip_prefix("page_visible:") {
        match rest.parse::<usize>() { Ok(page) if page < 12 => {}, _ => return Err("页面编号无效".into()) }
        if value.as_bool().is_none() { return Err("页面开关值无效".into()); }
        return Ok(());
    }
    if let Some(rest) = key.strip_prefix("perf_metric:") {
        let bit: u16 = rest.parse().map_err(|_| "指标编号无效")?;
        if crate::performance::Metric::ALL.into_iter().all(|m| m.bit() != bit) {
            return Err("指标编号无效".into());
        }
        if value.as_bool().is_none() { return Err("指标开关值无效".into()); }
        return Ok(());
    }
    if let Some(rest) = key.strip_prefix("mail_account_enabled:") {
        if rest.is_empty() { return Err("邮箱账号无效".into()); }
        if value.as_bool().is_none() { return Err("账号开关值无效".into()); }
        return Ok(());
    }
    if key == "mail_form_port" {
        let valid = match value {
            Value::Number(n) => n.as_u64().and_then(|n| u16::try_from(n).ok()),
            Value::String(s) => s.trim().parse::<u16>().ok(),
            _ => None,
        }.is_some_and(|p| p > 0 && p != 143);
        return if valid { Ok(()) } else { Err("TLS 端口必须是 1–65535 之间的数字，且不能是 143".into()) };
    }
    if !texts.contains(&key) { return Err("这个设置项不支持从玻璃页修改".into()); }
    let Some(v) = value.as_str() else { return Err("这个设置项需要文本值".into()); };
    let enum_ok = match key {
        "skin" => matches!(v, "classic" | "fluid" | "star_rain" | "glass_lens" | "deep_sea" | "tide" | "cream" | "glass_light" | "glass" | "glass_dark"),
        "island_shape" => matches!(v, "notch" | "pill"),
        "dock" => matches!(v, "top" | "bottom" | "left" | "right"),
        "performance_bar" => matches!(v, "gauges" | "pulse" | "network" | "dashboard" | "custom" | "cores"),
        "performance_view" => matches!(v, "overview" | "cpu" | "gpu" | "memory" | "disk" | "network"),
        "weather_provider" => matches!(v, "open-meteo" | "qweather"),
        "quota_form_provider" => crate::quota_glass::provider_from_key(v).is_some(),
        "quota_form_relay_mode" => matches!(v, "auto" | "newapi" | "oneapi" | "sub2api" | "general" | "user_token"),
        "quota_form_region" => matches!(v, "cn" | "global"),
        _ => true,
    };
    if !enum_ok { return Err("这个外观选项无效".into()); }
    let _ = app;
    Ok(())
}

pub fn apply_patch(app: &mut App, key: &str, value: &Value) -> Result<bool, String> {
    if key.starts_with("plugin_field:") || key.starts_with("plugin_glass.") {
        #[cfg(feature = "sdk-js")]
        { return app.plugins.glass_patch(key, value).map(|_| false).map_err(|error| format!("{error}")); }
        #[cfg(not(feature = "sdk-js"))]
        { let _ = (app, key, value); return Err(String::from("当前构建没有包含插件运行时")); }
    }
    if key.starts_with("todo_form_") {
        return app.glass_todo_patch(key, value);
    }
    if key.starts_with("quota_form_") || key == "quota_form_provider" {
        return crate::quota_glass_page::glass_patch(app, key, value);
    }
    if crate::notice_glass::mail_account_patch_key(key) {
        return crate::notice_glass::mail_account_patch(app, key, value);
    }
    if crate::notice_glass::notice_patch_key(key) {
        return crate::notice_glass::notice_patch(app, key, value);
    }
    validate_patch(app, key, value)?;
    let mut changed = false;
    let mut mail_accounts_dirty = false;
    let mut mail_manage_dirty = false;
    let weather_on = app.module_on(8);
    let bluetooth_on = app.module_on(10);
    let performance_on = app.module_on(9);
    let music_on = app.module_on(0);
    let focus_on = app.module_on(1);
    let health_on = app.module_on(2);
    let time_on = app.module_on(11);
    let mail_on = app.module_on(5);
    let calendar_on = app.module_on(7);
    let mail_pending = !app.mail.manage.pending.is_empty();
    let task_accounts = app.task_calendar_accounts().count();
    // 额度连接表单只在玻璃宿主里保存内存草稿，不触碰 settings.txt。
    if key.starts_with("quota_form_") {
        if !app.module_on(crate::app::QUOTA_PAGE) { return Err("AI 额度模块已关闭".into()); }
        if !app.quota.glass.open { return Err("请先打开账号连接表单".into()); }
        if app.quota.glass.is_busy() { return Err("正在验证凭据，请等待完成或先取消连接".into()); }
        let form = &mut app.quota.glass;
        let mut changed = false;
        let Some(text) = value.as_str() else { return Err("表单需要文本值".into()); };
        match key {
            "quota_form_provider" => {
                if form.reconnect_target() { return Err("重连时不能更换服务类型；请收起表单后重新添加".into()); }
                let Some(provider) = crate::quota_glass::provider_from_key(text) else { return Err("不支持这个服务类型".into()); };
                if form.provider != provider {
                    form.provider = provider;
                    form.relay_mode = "auto".into();
                    form.region = "cn".into();
                    form.source.clear();
                    form.user_id.clear();
                    form.clear_secret();
                    form.status = None;
                    changed = true;
                }
            }
            "quota_form_relay_mode" => {
                if form.provider != crate::quota::Provider::NewApi { return Err("只有中转站账号需要选择认证方式".into()); }
                if form.reconnect_target() { return Err("重连沿用已识别的方式；其他方式请重新添加账号".into()); }
                if form.relay_mode != text {
                    form.relay_mode = text.to_string();
                    form.clear_secret();
                    form.status = None;
                    changed = true;
                }
            }
            "quota_form_region" => {
                if !matches!(form.provider, crate::quota::Provider::MiniMax | crate::quota::Provider::Glm) {
                    return Err("只有 MiniMax 和智谱账号需要选择区域".into());
                }
                if form.region != text {
                    form.region = text.to_string();
                    form.clear_secret();
                    form.status = None;
                    changed = true;
                }
            }
            "quota_form_source" => {
                if form.provider != crate::quota::Provider::NewApi { return Err("只有中转站账号需要站点地址".into()); }
                let clean = text.trim();
                if clean.chars().count() > 2048 { return Err("站点地址不能超过 2048 个字符".into()); }
                if clean.chars().any(|c| c.is_whitespace() || c.is_control()) { return Err("站点地址不能包含空白或控制字符".into()); }
                if form.source != clean {
                    form.source = clean.to_string();
                    form.status = None;
                    changed = true;
                }
            }
            "quota_form_user_id" => {
                if form.provider != crate::quota::Provider::NewApi || form.relay_mode != "user_token" { return Err("只有访问令牌方式需要填写用户 ID".into()); }
                let clean = text.trim();
                if clean.len() > 32 || !clean.bytes().all(|b| b.is_ascii_digit()) { return Err("用户 ID 应为不超过 32 位的纯数字".into()); }
                if form.user_id != clean {
                    form.user_id = clean.to_string();
                    form.status = None;
                    changed = true;
                }
            }
            "quota_form_alias" => {
                let clean = text.trim();
                if clean.chars().count() > 48 { return Err("账号别名不能超过 48 个字符".into()); }
                if clean.chars().any(|c| c.is_control()) { return Err("账号别名不能包含控制字符".into()); }
                if form.alias != clean {
                    form.alias = clean.to_string();
                    form.status = None;
                    changed = true;
                }
            }
            "quota_form_secret" => {
                if text.is_empty() { return Err("请填写 API Key 或访问令牌".into()); }
                if text.chars().count() > 8192 || text.chars().any(|c| c.is_whitespace() || c.is_control()) {
                    return Err("凭据格式无效，请检查是否包含空白或控制字符".into());
                }
                form.secret = text.to_string();
                form.status = Some("凭据已暂存；点击「验证并连接」后才会提交。".into());
                form.status_tone = "info".into();
                changed = true;
            }
            _ => return Err("不支持这个额度表单字段".into()),
        }
        return Ok(changed);
    }
    let s = &mut app.settings;
    match key {
        "skin" => if let Some(v) = value.as_str() { let skin = Skin::parse(v); if s.skin != skin { s.skin = skin; changed = true; } },
        "glass_blur" => if let Some(v) = is_true(value) { if s.glass_blur != v { s.glass_blur = v; changed = true; } },
        "island_shape" => if let Some(v) = value.as_str() { let shape = IslandShape::parse(v); if s.island_shape != shape { s.island_shape = shape; changed = true; } },
        "island_size" => if let Some(v) = as_i64(value) { let v = crate::model::island_size_value(v.clamp(80, 140) as u32); if s.island_size != v { s.island_size = v; changed = true; } },
        "oled_shift" => if let Some(v) = is_true(value) { if s.oled_shift != v { s.oled_shift = v; changed = true; } },
        "minimal" => if let Some(v) = is_true(value) { if s.minimal != v { app.set_minimal(v); changed = true; } },
        "pet" => if let Some(v) = is_true(value) { if s.pet != v { app.set_pet(v); changed = true; } },
        "display_id" => if let Some(v) = value.as_str() { if s.display_id != v { s.display_id = v.to_owned(); changed = true; } },
        "dock" => if let Some(v) = value.as_str() { let dock = Dock::parse(v); if s.dock != dock { s.dock = dock; s.island_offset = 0; changed = true; } },
        "island_offset" => if let Some(v) = as_i64(value) { let v = v.clamp(-100, 100) as i32; if s.island_offset != v { s.island_offset = v; changed = true; } },
        "avoid_top_bar" => if let Some(v) = is_true(value) { if s.avoid_top_bar != v { s.avoid_top_bar = v; changed = true; } },
        "top_bar_on_top" => if let Some(v) = value.as_bool() { if s.top_bar_on_top != v { s.top_bar_on_top = v; changed = true; } }
            else if let Some(v) = value.as_str() { let on = v == "above"; if s.top_bar_on_top != on { s.top_bar_on_top = on; changed = true; } },
        "show_clock" => if let Some(v) = is_true(value) { if s.show_clock != v { s.show_clock = v; changed = true; } },
        "show_battery" => if let Some(v) = is_true(value) { if s.show_battery != v { s.show_battery = v; changed = true; } },
        "show_weather" => if let Some(v) = is_true(value) { if weather_on && s.show_weather != v { s.show_weather = v; changed = true; } },
        "show_bluetooth" => if let Some(v) = is_true(value) { if bluetooth_on && s.show_bluetooth != v { s.show_bluetooth = v; changed = true; } },
        "show_performance" => if let Some(v) = is_true(value) { if performance_on && s.show_performance != v { s.show_performance = v; changed = true; } },
        "quota_compact" => if let Some(v) = is_true(value) { if app.quota.config.compact != v { app.quota.config.compact = v; app.quota.config.save(); changed = true; } },
        "show_page_shortcuts" => if let Some(v) = is_true(value) { if s.show_page_shortcuts != v { s.show_page_shortcuts = v; changed = true; } },
        "hide_page_arrows" => if let Some(v) = is_true(value) { if s.hide_page_arrows != v { s.hide_page_arrows = v; changed = true; } },
        _ if key.starts_with("page_visible:") => {
            let page: usize = key["page_visible:".len()..].parse().map_err(|_| "页面编号无效".to_owned())?;
            if page >= 12 { return Err("页面编号无效".into()); }
            if let Some(v) = is_true(value) {
                let before = app.settings.visible_pages[page];
                app.set_page_visible(page, v);
                changed = before != app.settings.visible_pages[page];
            }
        }
        "island_lyrics" | "lyrics_enabled" => if let Some(v) = is_true(value) {
            if !music_on { return Err("音乐页已关闭".into()); }
            let slot = if key == "island_lyrics" { &mut s.island_lyrics } else { &mut s.lyrics_enabled };
            if *slot != v { *slot = v; changed = true; }
        },
        "lyric_timing" => if let Some(v) = as_i64(value) {
            if !music_on { return Err("音乐页已关闭".into()); }
            let delay = -(v.clamp(-5000, 5000) as i32);
            if s.lyric_delay_ms != delay { s.lyric_delay_ms = delay; changed = true; }
        },
        "focus_minutes" | "rest_minutes" => if let Some(v) = as_i64(value) {
            if !focus_on { return Err("专注模式已关闭".into()); }
            if key == "focus_minutes" {
                let v = v.clamp(1, 180) as u32;
                if s.focus_minutes != v { s.focus_minutes = v; changed = true; }
            } else {
                let v = v.clamp(1, 60) as u32;
                if s.rest_minutes != v { s.rest_minutes = v; changed = true; }
            }
        },
        "water_remind" => if let Some(v) = is_true(value) {
            if !health_on { return Err("健康提醒已关闭".into()); }
            if app.water.remind != v {
                app.water.remind = v;
                app.water.save();
                app.confirm_health_reminder(crate::extras::HealthReminder::Water);
                changed = true;
            }
        },
        "water_goal" => if let Some(v) = as_i64(value) {
            if !health_on { return Err("健康提醒已关闭".into()); }
            let next = v.clamp(500, 6000) as u32;
            if app.water.goal_ml != next { app.water.goal_ml = next; app.water.save(); changed = true; }
        },
        "water_minutes" | "serving_ml" | "water_start" | "water_end" | "sit_minutes" | "lunch_start" | "lunch_end" => if let Some(v) = as_i64(value) {
            if !health_on { return Err("健康提醒已关闭".into()); }
            match key {
                "water_minutes" => { let v = v.clamp(5, 180) as u32; if s.water_minutes != v { s.water_minutes = v; changed = true; } }
                "serving_ml" => { let v = v.clamp(50, 1000) as u32; if s.serving_ml != v { s.serving_ml = v; changed = true; } }
                "water_start" => { let v = v.clamp(0, 23) as u32; if s.water_start != v { s.water_start = v; changed = true; } }
                "water_end" => { let v = v.clamp(0, 24) as u32; if s.water_end != v { s.water_end = v; changed = true; } }
                "sit_minutes" => { let v = v.clamp(15, 180) as u32; if s.sit_minutes != v { s.sit_minutes = v; changed = true; } }
                "lunch_start" => { let v = v.clamp(0, 1439) as u32; if s.lunch_start != v { s.lunch_start = v; changed = true; } }
                "lunch_end" => { let v = v.clamp(0, 1439) as u32; if s.lunch_end != v { s.lunch_end = v; changed = true; } }
                _ => {}
            }
        },
        "sit_remind" => if let Some(v) = is_true(value) {
            if !health_on { return Err("健康提醒已关闭".into()); }
            if app.settings.sit_remind != v {
                app.settings.sit_remind = v;
                app.confirm_health_reminder(crate::extras::HealthReminder::Sit);
                changed = true;
            }
        },
        "lunch_rest" => if let Some(v) = is_true(value) {
            if !health_on { return Err("健康提醒已关闭".into()); }
            if s.lunch_rest != v { s.lunch_rest = v; changed = true; }
        },
        "clipboard_history" | "calendar_read_tasks" | "calendar_tasks_auto_sync" => if let Some(v) = is_true(value) {
            match key {
                "clipboard_history" => { if s.clipboard_history != v { s.clipboard_history = v; changed = true; } }
                "calendar_read_tasks" => { if s.calendar_read_tasks != v { s.calendar_read_tasks = v; changed = true; } }
                "calendar_tasks_auto_sync" => {
                    if task_accounts == 0 { return Err("还没有连接待办日历账号".into()); }
                    if s.calendar_tasks_auto_sync != v { s.calendar_tasks_auto_sync = v; changed = true; }
                }
                _ => {}
            }
        },
        "notify_mode" => if let Some(mode) = value.as_str() {
            if !s.notifications { return Err("消息提醒总开关已关闭".into()); }
            let (system, sound) = match mode { "island" => (false, false), "system" => (true, false), "sound" => (true, true), _ => return Err("提醒方式无效".into()) };
            if s.system_notify != system || s.sound != sound {
                s.system_notify = system; s.sound = sound; changed = true;
            }
        },
        "notifications" | "system_hud" | "input_language_hud" | "bluetooth_notifications" | "notification_preview" => if let Some(v) = is_true(value) {
            if key == "bluetooth_notifications" && !bluetooth_on { return Err("无线设备已关闭".into()); }
            if key != "notifications" && !s.notifications { return Err("消息提醒总开关已关闭".into()); }
            let changed_now = match key {
                "notifications" => { if s.notifications != v { s.notifications = v; true } else { false } }
                "system_hud" => { if s.system_hud != v { s.system_hud = v; true } else { false } }
                "input_language_hud" => { if s.input_language_hud != v { s.input_language_hud = v; true } else { false } }
                "bluetooth_notifications" => { if s.bluetooth_notifications != v { s.bluetooth_notifications = v; true } else { false } }
                "notification_preview" => { if s.notification_preview != v { s.notification_preview = v; true } else { false } }
                _ => false,
            };
            changed = changed_now;
        },
        "wechat_notifications" | "wechat_tray_open" | "wecom_notifications" | "feishu_notifications" | "dingtalk_notifications" => if let Some(v) = is_true(value) {
            if !s.notifications { return Err("消息提醒总开关已关闭".into()); }
            if key != "wechat_notifications" && !s.wechat_notifications { return Err("微信通知已关闭".into()); }
            if key == "wechat_tray_open" && !v { s.wechat_tray_open = false; }
            let changed_now = match key {
                "wechat_notifications" => { if s.wechat_notifications != v { if !v { s.wechat_tray_open = false; } s.wechat_notifications = v; true } else { false } }
                "wechat_tray_open" => { if s.wechat_tray_open != v { s.wechat_tray_open = v; true } else { false } }
                "wecom_notifications" => { if s.wecom_notifications != v { s.wecom_notifications = v; true } else { false } }
                "feishu_notifications" => { if s.feishu_notifications != v { s.feishu_notifications = v; true } else { false } }
                "dingtalk_notifications" => { if s.dingtalk_notifications != v { s.dingtalk_notifications = v; true } else { false } }
                _ => false,
            };
            changed = changed_now;
        },
        "wechat_wake_method" => if let Some(v) = value.as_str() {
            if !s.notifications || !s.wechat_notifications { return Err("微信通知已关闭".into()); }
            let next = match v { "tray" => crate::model::WechatWakeMethod::Tray, "shortcut" => crate::model::WechatWakeMethod::Shortcut, _ => return Err("微信唤起方式无效".into()) };
            if s.wechat_wake_method != next { s.wechat_wake_method = next; changed = true; }
        },
        "wechat_wake_shortcut" => if let Some(v) = value.as_str() {
            if !s.notifications || !s.wechat_notifications { return Err("微信通知已关闭".into()); }
            let v = v.trim();
            if v.len() > 80 { return Err("快捷键太长".into()); }
            if s.wechat_wake_shortcut != v { s.wechat_wake_shortcut = v.to_owned(); changed = true; }
        },
        "performance_temperature" => if let Some(v) = is_true(value) {
            if !performance_on { return Err("系统性能已关闭".into()); }
            if s.performance_temperature != v { s.performance_temperature = v; changed = true; }
        },
        "performance_bar" => if let Some(v) = value.as_str() {
            if !performance_on || !s.show_performance { return Err("系统性能常驻条未启用".into()); }
            let next = crate::performance::BarStyle::parse(v);
            if s.performance_bar != next { s.performance_bar = next; changed = true; }
        },
        "performance_view" => if let Some(v) = value.as_str() {
            if !performance_on || !s.show_performance { return Err("系统性能未显示".into()); }
            let next = crate::performance::View::parse(v);
            if s.performance_view != next { s.performance_view = next; changed = true; }
        },
        _ if key.starts_with("perf_metric:") => {
            if !performance_on || !app.settings.show_performance || app.settings.performance_bar != crate::performance::BarStyle::Custom {
                return Err("只有以「自由搭配」显示性能条时才能选择指标".into());
            }
            let bit: u16 = key["perf_metric:".len()..].parse().map_err(|_| "指标编号无效".to_owned())?;
            let Some(metric) = crate::performance::Metric::ALL.into_iter().find(|m| m.bit() == bit) else { return Err("指标编号无效".into()); };
            if metric.bit() & crate::performance::Metric::TEMPERATURE_MASK != 0 && !app.settings.performance_temperature {
                return Err("请先开启温度监测".into());
            }
            let Some(v) = is_true(value) else { return Err("设置值无效".into()); };
            let before = app.settings.performance_metrics;
            if v { app.settings.performance_metrics |= bit; } else { app.settings.performance_metrics &= !bit; }
            changed = before != app.settings.performance_metrics;
        }
        "bluetooth_resident_style" | "bluetooth_resident_custom" => if let Some(v) = value.as_str() {
            if !bluetooth_on || !app.settings.show_bluetooth { return Err("无线设备电量显示未启用".into()); }
            if key == "bluetooth_resident_style" {
                let next = match v { "ring" => 0u8, "minimal" => 1u8, _ => return Err("常驻样式无效".into()) };
                if app.settings.bluetooth_resident_style != next { app.settings.bluetooth_resident_style = next; changed = true; }
            } else {
                let next = match v { "auto" => false, "custom" => true, _ => return Err("常驻设备模式无效".into()) };
                if app.settings.bluetooth_resident_custom != next { app.settings.bluetooth_resident_custom = next; changed = true; }
            }
        },
        "bluetooth_battery_notifications" => if let Some(v) = is_true(value) {
            if !bluetooth_on { return Err("无线设备已关闭".into()); }
            if s.bluetooth_battery_notifications != v { s.bluetooth_battery_notifications = v; changed = true; }
        },
        "time_island_shortcut" => if let Some(v) = value.as_str() {
            if !time_on { return Err("时光岛已关闭".into()); }
            let next = if v == "none" { None } else {
                let page: usize = v.parse().map_err(|_| "快捷入口无效".to_owned())?;
                if page == 11 || page == 4 || page >= 12 || !app.settings.page_order.contains(&page) || !app.module_on(page) {
                    return Err("这个页面不能设为时光岛快捷入口".into());
                }
                Some(page)
            };
            if app.settings.time_island_shortcut != next { app.settings.time_island_shortcut = next; changed = true; }
        },
        "mail_code_only_notifications" | "mail_code" | "mail_code_popup" | "mail_sync_operations" => if let Some(v) = is_true(value) {
            if !mail_on { return Err("邮箱模块已关闭".into()); }
            if key == "mail_sync_operations" && mail_pending && s.mail_sync_operations != v {
                return Err("还有邮件操作正在同步，请稍后再切换".into());
            }
            let changed_now = match key {
                "mail_code_only_notifications" => { if s.mail_code_only_notifications != v { s.mail_code_only_notifications = v; true } else { false } }
                "mail_code" => { if s.mail_code != v { s.mail_code = v; true } else { false } }
                "mail_code_popup" => { if s.mail_code_popup != v { s.mail_code_popup = v; true } else { false } }
                "mail_sync_operations" => { if s.mail_sync_operations != v { s.mail_sync_operations = v; mail_manage_dirty = true; true } else { false } }
                _ => false,
            };
            changed = changed_now;
        },
        "mail_code_hide_seconds" | "mail_interval" | "mail_ics" => if let Some(v) = as_i64(value) {
            if !mail_on { return Err("邮箱模块已关闭".into()); }
            let v = v as u32;
            if key == "mail_ics" {
                if ![5, 15, 30].contains(&v) { return Err("会议提前量只能是 5、15 或 30 分钟".into()); }
                if s.mail_ics != v { s.mail_ics = v; changed = true; }
            } else {
                let choices: &[u32] = if key == "mail_interval" { &[60, 120, 300] } else { &[30, 60, 300] };
                if !choices.contains(&v) { return Err("这个时间选项无效".into()); }
                if key == "mail_interval" {
                    if s.mail_interval != v { s.mail_interval = v; changed = true; }
                } else if s.mail_code_hide_seconds != v { s.mail_code_hide_seconds = v; changed = true; }
            }
        },
        "calendar_auto_sync" => if let Some(v) = is_true(value) {
            if !calendar_on { return Err("日程模块已关闭".into()); }
            if s.calendar_auto_sync != v { s.calendar_auto_sync = v; changed = true; }
        },
        _ if key.starts_with("mail_account_enabled:") => {
            let email = &key["mail_account_enabled:".len()..];
            let Some(v) = is_true(value) else { return Err("账号开关值无效".into()); };
            let Some(account) = app.mail.accounts.iter_mut().find(|a| a.email.eq_ignore_ascii_case(email)) else { return Err("这个邮箱账号已不存在".into()); };
            if account.enabled != v { account.enabled = v; mail_accounts_dirty = true; changed = true; }
        },
        "mail_form_provider" => if let Some(v) = value.as_str() {
            if !mail_on { return Err("邮箱模块已关闭".into()); }
            if app.mail.testing.is_some() { return Err("连接测试正在进行，请稍候".into()); }
            let provider = crate::mail::Provider::ALL.iter().copied().find(|p| p.key() == v).ok_or_else(|| "未知的邮箱服务商".to_owned())?;
            if app.mail.form.provider != provider { app.mail.form.provider = provider; changed = true; }
        },
        "mail_form_proxy" => if let Some(v) = is_true(value) {
            if !mail_on { return Err("邮箱模块已关闭".into()); }
            if app.mail.testing.is_some() { return Err("连接测试正在进行，请稍候".into()); }
            if app.mail.form.use_windows_proxy != v { app.mail.form.use_windows_proxy = v; changed = true; }
        },
        "mail_form_email" | "mail_form_host" | "mail_form_username" => if let Some(v) = value.as_str() {
            if !mail_on { return Err("邮箱模块已关闭".into()); }
            if app.mail.testing.is_some() { return Err("连接测试正在进行，请稍候".into()); }
            let (slot, max_len) = match key {
                "mail_form_email" => (&mut app.mail.form.email, 320usize),
                "mail_form_host" => (&mut app.mail.form.custom.host, 253),
                _ => (&mut app.mail.form.custom.username, 256),
            };
            if v.chars().count() > max_len { return Err("输入内容过长".into()); }
            if slot != v { *slot = v.to_owned(); changed = true; }
        },
        "mail_form_password" => if let Some(v) = value.as_str() {
            if !mail_on { return Err("邮箱模块已关闭".into()); }
            if app.mail.testing.is_some() { return Err("连接测试正在进行，请稍候".into()); }
            if v.is_empty() { return Err("请填写授权码或应用专用密码".to_string()); }
            if v.len() > 1024 || v.chars().any(char::is_control) { return Err("授权码格式无效".into()); }
            if app.mail.form.password != v { app.mail.form.password = v.to_owned(); changed = true; }
        },
        "mail_form_port" => {
            if !mail_on { return Err("邮箱模块已关闭".into()); }
            if app.mail.testing.is_some() { return Err("连接测试正在进行，请稍候".into()); }
            let port = match value {
                Value::Number(n) => n.as_u64().and_then(|n| u16::try_from(n).ok()),
                Value::String(s) => s.trim().parse::<u16>().ok(),
                _ => None,
            }.filter(|p| *p > 0 && *p != 143).ok_or_else(|| "TLS 端口必须是 1–65535 之间的数字，且不能是 143".to_owned())?;
            if app.mail.form.custom.port != port { app.mail.form.custom.port = port; changed = true; }
        },
        "calendar_form_provider" => if let Some(v) = value.as_str() {
            if !calendar_on { return Err("日程模块已关闭".into()); }
            if app.calendar.testing { return Err("日历连接还在处理中，请稍候".into()); }
            let provider = crate::calendar::Provider::ALL.iter().copied().find(|p| p.key() == v).ok_or_else(|| "未知的日历平台".to_owned())?;
            let before = app.calendar.form.provider;
            app.select_calendar_provider(provider);
            if app.calendar.note_error { return Err(app.calendar.note.clone()); }
            changed = app.calendar.form.provider != before;
        },
        "calendar_form_server" | "calendar_form_username" => if let Some(v) = value.as_str() {
            if !calendar_on { return Err("日程模块已关闭".into()); }
            if app.calendar.testing { return Err("日历连接还在处理中，请稍候".into()); }
            if key == "calendar_form_server" {
                if !app.calendar.form.provider.custom_server() { return Err("当前平台使用固定服务器，不需要填写地址".into()); }
                if v.chars().count() > 512 { return Err("服务器地址过长".into()); }
                if app.calendar.form.server != v { app.calendar.form.server = v.to_owned(); changed = true; }
            } else {
                if v.chars().count() > 512 { return Err("用户名或账号信息过长".into()); }
                let mut next = v.to_owned();
                if let Some((user, secret)) = crate::calendar::parse_paste(&next) {
                    next = user;
                    app.calendar.form.password = secret;
                    app.calendar.note = "已从粘贴内容中填入用户名和密码".into();
                    app.calendar.note_error = false;
                    changed = true;
                }
                if app.calendar.form.username != next { app.calendar.form.username = next; changed = true; }
            }
        },
        "calendar_form_password" => if let Some(v) = value.as_str() {
            if !calendar_on { return Err("日程模块已关闭".into()); }
            if app.calendar.testing { return Err("日历连接还在处理中，请稍候".into()); }
            if v.is_empty() { return Err(String::from("请填写平台生成的密码")); }
            if v.len() > 1024 { return Err("密码内容过长".into()); }
            if app.calendar.form.password != v { app.calendar.form.password = v.to_owned(); changed = true; }
        },
        "weather_provider" => if let Some(v) = value.as_str() {
            if !weather_on { return Err("天气模块已关闭".into()); }
            let provider = match v { "open-meteo" => crate::qweather::Provider::OpenMeteo, "qweather" => crate::qweather::Provider::Qweather, _ => return Err("天气来源无效".into()) };
            let before = app.weather_source.selected;
            app.weather_source.glass_select_provider(provider);
            changed = before != app.weather_source.selected;
        },
        "weather_host" | "weather_key" | "weather_query" | "weather_province" => if let Some(v) = value.as_str() {
            if !weather_on { return Err("天气模块已关闭".into()); }
            if key == "weather_key" {
                if v.len() > 512 || v.chars().any(char::is_control) { return Err("API Key 格式无效".into()); }
                changed = app.weather_source.glass_set_secret(v.trim().to_string());
            } else if key == "weather_host" {
                if v.chars().count() > 512 { return Err("API Host 过长".into()); }
                changed = app.weather_source.glass_set_host(v.trim().to_string());
            } else if key == "weather_query" {
                if v.chars().count() > 120 { return Err("城市关键词过长".into()); }
                changed = app.weather_source.glass_set_query(v.to_owned());
            } else {
                if v.chars().count() > 80 { return Err("省份名称过长".into()); }
                changed = app.weather_source.glass_set_province(v.to_owned());
            }
        },
        _ => return Err("这个设置项不支持从玻璃页修改".into()),
    }
    if mail_accounts_dirty { app.mail_accounts_changed(); }
    if mail_manage_dirty { app.mail_manage_mode_changed(); }
    Ok(changed)
}

/// 动作返回 `Ok(Some(message))` 表示成功提示；`Ok(None)` 表示静默生效。
fn web_mail_form_target(app: &App) -> Result<crate::mail::Account, String> {
    let form = &app.mail.form;
    let email = form.email.trim();
    let (local, domain) = email.rsplit_once('@').ok_or_else(|| "请先填写完整的邮箱地址，例如 name@example.com".to_owned())?;
    if local.is_empty() || domain.is_empty() || domain.contains('@') || email.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("请检查邮箱地址格式，例如 name@example.com".into());
    }
    let target = crate::mail::Account {
        email: email.to_owned(),
        provider: form.provider,
        custom: (form.provider == crate::mail::Provider::Custom).then(|| form.custom.clone()),
        enabled: true,
        use_windows_proxy: form.provider == crate::mail::Provider::Gmail && form.use_windows_proxy,
    };
    target.endpoint()?;
    Ok(target)
}

pub fn apply_action(app: &mut App, ctx: &eframe::egui::Context, action: &str, value: Option<&str>) -> Result<Option<String>, String> {
    if action.starts_with("todo_form_") || action == "todo_disconnect" {
        return app.glass_todo_action(action, value);
    }
    if action.starts_with("quota_") {
        return crate::quota_glass_page::glass_action(app, action, value);
    }
    if matches!(action, "mail_test" | "mail_remove" | "mail_account_enable" | "mail_account_disable" | "mail_account_toggle") {
        return crate::notice_glass::mail_account_action(app, action, value);
    }
    if matches!(action, "notice_authorize_source" | "notice_revoke_source" | "notice_copy_path") {
        return crate::notice_glass::notice_action(app, ctx, action, value);
    }
    if matches!(action, "update_check" | "update_install" | "update_cancel" | "update_dismiss" | "update_open_link") {
        return crate::update_glass::apply_action(app, ctx, action, value);
    }
    if action == "plugin_glass_action" {
        #[cfg(feature = "sdk-js")]
        { return app.plugins.glass_action(value.unwrap_or("")).map(|_| None).map_err(|error| format!("{error}")); }
        #[cfg(not(feature = "sdk-js"))]
        { let _ = (app, ctx, value); return Err(String::from("当前构建没有包含插件运行时")); }
    }
    if action == "goto_tab" {
        #[cfg(feature = "settings-web")]
        {
            let _ = ctx;
            let tab = value.and_then(|raw| raw.parse::<usize>().ok())
                .ok_or_else(|| String::from("缺少设置页面编号"))?;
            app.navigate_glass_page(glass_page_for_tab(tab));
            return Ok(None);
        }
        #[cfg(not(feature = "settings-web"))]
        { let _ = (app, ctx, value); return Err(String::from("当前构建没有包含玻璃设置界面")); }
    }
    match action {
        "notify_connect_qq" | "notify_connect_all" => {
            if !app.settings.notifications { return Err("消息提醒总开关已关闭，请先开启消息提醒".into()); }
            if app.settings.read_notifications { return Err("系统通知已连接；如需切换监听范围，请先断开当前连接".into()); }
            let qq = action == "notify_connect_qq";
            app.pending.push(if qq { Cmd::RequestQqNotifications } else { Cmd::RequestNotifications });
            return Ok(Some(if qq { String::from("正在请求连接 QQ 通知…") } else { String::from("正在请求连接系统通知…") }));
        }
        "notify_disconnect" => {
            if !app.settings.read_notifications { return Err("当前没有连接系统通知".into()); }
            app.pending.push(Cmd::DisconnectNotifications);
            return Ok(Some(String::from("正在断开系统通知…")));
        }
        _ => {}
    }
    match action {
        "reset_island_size" => { app.settings.island_size = 100; Ok(Some("岛体大小已恢复为 100%".into())) }
        "recenter_island" => { app.settings.island_offset = 0; Ok(Some("汐屿已恢复居中".into())) }
        "reset_resident_order" => { app.settings.resident_order.clear(); Ok(Some("已恢复默认常驻顺序".into())) }
        "resident_move_up" | "resident_move_down" => {
            let key = value.ok_or_else(|| "缺少常驻组件".to_owned())?;
            let mut order = resident_order(app);
            let Some(from) = order.iter().position(|item| item.key() == key) else { return Err("这个常驻组件已不在列表中".into()); };
            let to = if action.ends_with("up") { from.checked_sub(1).ok_or_else(|| "已经排在最前面".to_owned())? } else { from + 1 };
            if to >= order.len() { return Err("已经排在最后面".into()); }
            move_item(&mut order, from, to);
            app.settings.resident_order = order;
            Ok(None)
        }
        "page_move_up" | "page_move_down" => {
            let page: usize = value.ok_or_else(|| "缺少页面编号".to_owned())?.parse().map_err(|_| "页面编号无效".to_owned())?;
            let from = app.settings.page_order.iter().position(|p| *p == page).ok_or_else(|| "页面不在当前顺序中".to_owned())?;
            let to = if action.ends_with("up") { from.checked_sub(1).ok_or_else(|| "已经是第一个页面".to_owned())? } else { from + 1 };
            if to >= app.settings.page_order.len() { return Err("已经是最后一个页面".to_owned()); }
            move_item(&mut app.settings.page_order, from, to);
            Ok(None)
        }
        "page_hide_toggle" => {
            let page: usize = value.ok_or_else(|| "缺少页面编号".to_owned())?.parse().map_err(|_| "页面编号无效".to_owned())?;
            if page >= 12 { return Err("页面编号无效".into()); }
            let hide = !app.settings.hidden_settings_pages[page];
            app.set_page_settings_hidden(page, hide);
            Ok(None)
        }
        "open_data_dir" => { app.pending.push(Cmd::Open(crate::model::config_dir())); Ok(None) }
        "collect_diagnostics" => match crate::diagnostics_tool::launch() {
            Ok(()) => Ok(Some("正在收集诊断，完成后会打开保存位置".into())),
            Err(_) => Err("无法启动诊断收集，请从开始菜单打开「收集汐屿诊断」".into()),
        },
        "open_url" => {
            let url = value.unwrap_or_default();
            if !url.starts_with("https://creativecommons.org/") { return Err("不支持的外部链接".into()); }
            app.pending.push(Cmd::OpenUrl(url.to_owned()));
            Ok(None)
        }
        "todo_sync" => app.glass_todo_action(action, value),
        "open_shelf" => {
            if !app.module_on(3) { return Err("置物架已关闭".into()); }
            app.shelf_tab = 1;
            app.finish_settings();
            app.show_page(3);
            Ok(None)
        }
        "open_wireless_page" => {
            if !app.module_on(10) { return Err("无线设备已关闭".into()); }
            app.finish_settings();
            app.show_page(10);
            Ok(None)
        }
        "open_time_page" => {
            if !app.module_on(11) { return Err("时光岛已关闭".into()); }
            app.finish_settings();
            app.show_page(11);
            Ok(None)
        }
        "wireless_pin_toggle" => {
            if !app.module_on(10) || !app.settings.show_bluetooth || !app.settings.bluetooth_resident_custom { return Err("请先开启自定义常驻设备".into()); }
            let id = value.ok_or_else(|| "缺少无线设备".to_owned())?;
            let Some(device) = app.wireless_devices.iter().find(|d| d.id == id && crate::bluetooth_ui::wireless_resident_eligible(d)) else {
                return Err("这个无线设备当前不可常驻显示".into());
            };
            let name = device.summary();
            if let Some(pos) = app.settings.bluetooth_pinned.iter().position(|p| p == id) {
                app.settings.bluetooth_pinned.remove(pos);
                Ok(Some(format!("已取消「{name}」的常驻显示")))
            } else {
                app.settings.bluetooth_pinned.push(id.to_owned());
                Ok(Some(format!("已将「{name}」设为常驻显示")))
            }
        }
        "notify_app_toggle" => {
            if !app.settings.notifications { return Err("消息提醒总开关已关闭，请先开启消息提醒".into()); }
            let id = value.ok_or_else(|| "缺少应用标识".to_owned())?;
            let Some((_, name, enabled)) = app.notification_apps.items.iter_mut().find(|(key, _, _)| key == id) else {
                return Err("这个应用已不在通知列表中".into());
            };
            *enabled = !*enabled;
            let message = format!("已{}「{}」的通知", if *enabled { "允许" } else { "屏蔽" }, name);
            app.notification_apps.save();
            Ok(Some(message))
        }
        "reset_perf_order" => {
            if !app.module_on(9) || !app.settings.show_performance || app.settings.performance_bar != crate::performance::BarStyle::Custom { return Err("当前没有使用自由搭配的性能条".into()); }
            app.settings.performance_metric_order.clear();
            Ok(Some("已恢复默认指标顺序".into()))
        }
        "perf_metric_up" | "perf_metric_down" => {
            if !app.module_on(9) || !app.settings.show_performance || app.settings.performance_bar != crate::performance::BarStyle::Custom { return Err("当前没有使用自由搭配的性能条".into()); }
            let bit: u16 = value.ok_or_else(|| "缺少指标".to_owned())?.parse().map_err(|_| "指标编号无效".to_owned())?;
            let mut order: Vec<crate::performance::Metric> = crate::performance::Metric::ordered(&app.settings.performance_metric_order).collect();
            let from = order.iter().position(|m| m.bit() == bit).ok_or_else(|| "指标不在列表中".to_owned())?;
            let to = if action.ends_with("up") { from.checked_sub(1).ok_or_else(|| "已经排在最前面".to_owned())? } else { from + 1 };
            if to >= order.len() { return Err("已经排在最后面".into()); }
            order.swap(from, to);
            app.settings.performance_metric_order = order;
            Ok(None)
        }
        "start_cpu_probe" => {
            if !app.module_on(9) { return Err("系统性能已关闭".into()); }
            match crate::performance::start_cpu_probe() {
                Ok(()) => Ok(Some("已请求启动 CPU 温度与功耗采集".into())),
                Err(message) => Err(message.to_string()),
            }
        }
        "mail_form_reset" => {
            if app.mail.testing.is_some() { return Err("连接测试正在进行，请稍候".into()); }
            app.mail.form = Default::default();
            app.mail.note.clear();
            Ok(Some("已清空添加邮箱表单".into()))
        }
        "mail_form_test" | "mail_form_save" => {
            if !app.module_on(5) { return Err("邮箱模块已关闭".into()); }
            if app.mail.testing.is_some() { return Err("连接测试正在进行，请稍候".into()); }
            let target = web_mail_form_target(app)?;
            let secret = app.mail.form.password.clone();
            if secret.is_empty() { return Err("请先填写邮箱授权码或应用专用密码".to_owned()); }
            if action == "mail_form_test" {
                app.mail.testing = Some(target.email.clone());
                app.mail.note = format!("{}：正在测试连接…", target.email);
                app.pending.push(Cmd::MailTest(target, secret));
                Ok(None)
            } else {
                crate::mail::secrets::save(&target.credential_key(), &secret)?;
                let email = target.email.clone();
                if let Some(slot) = app.mail.accounts.iter_mut().find(|a| a.email.eq_ignore_ascii_case(&email)) {
                    *slot = target;
                } else {
                    app.mail.accounts.push(target);
                }
                app.mail.form.password.clear();
                app.mail.note = format!("{email}：已保存，正在连接…");
                app.mail_accounts_changed();
                Ok(Some(format!("{email} 已保存，开始监控收件箱")))
            }
        }
        "mail_test" => {
            let email = value.ok_or_else(|| "缺少邮箱地址".to_owned())?.trim();
            let account = app.mail.accounts.iter().find(|a| a.email.eq_ignore_ascii_case(email)).cloned().ok_or_else(|| "这个邮箱账号已不存在".to_owned())?;
            if let Err(error) = account.endpoint() { return Err(error); }
            let password = crate::mail::secrets::load(&account.credential_key()).map_err(|e| format!("{}：{e}", account.email))?;
            app.mail.testing = Some(account.email.clone());
            app.mail.note = format!("{}：正在测试连接…", account.email);
            app.pending.push(Cmd::MailTest(account, password));
            Ok(None)
        }
        "mail_remove" => {
            let email = value.ok_or_else(|| "缺少邮箱地址".to_owned())?.trim();
            let index = app.mail.accounts.iter().position(|a| a.email.eq_ignore_ascii_case(email)).ok_or_else(|| "这个邮箱账号已不存在".to_owned())?;
            let account = app.mail.accounts.remove(index);
            let credential_cleanup = crate::mail::secrets::delete_checked(&account.credential_key());
            app.mail.status.remove(&email.to_ascii_lowercase());
            app.mail.testing = None;
            app.mail_accounts_changed();
            match credential_cleanup {
                Ok(()) => {
                    app.mail.note = format!("{}：已移除，凭据已从系统凭据管理器删除", account.email);
                    Ok(Some(format!("已移除 {}", account.email)))
                }
                Err(error) => {
                    let message = format!("{}：账号已从汐屿移除，但{}。请在 Windows 凭据管理器中手动清理其授权码", account.email, error);
                    app.mail.note = message.clone();
                    Err(message)
                }
            }
        }
        "quota_connect_open" => {
            app.glass_quota_open(value.map(str::trim).filter(|v| !v.is_empty()))?;
            Ok(None)
        }
        "quota_connect_close" => {
            app.glass_quota_close()?;
            Ok(None)
        }
        "quota_connect_reset" => {
            if app.quota.glass.is_busy() { return Err("正在验证凭据，请先取消连接".into()); }
            app.glass_quota_reset_form();
            Ok(None)
        }
        "quota_connect_start" => app.glass_quota_start().map(Some),
        "quota_connect_cancel" => {
            app.glass_quota_cancel()?;
            Ok(None)
        }
        "quota_refresh" => {
            if !app.module_on(6) { return Err("AI 额度已关闭".into()); }
            if app.quota.glass.is_busy() { return Err("正在验证凭据，请等待连接完成或先取消".into()); }
            if !app.quota.busy.is_empty() { return Err("额度正在更新，请稍候".into()); }
            #[cfg(feature = "sdk-js")]
            app.plugins.refresh_quota();
            app.pending.push(Cmd::QuotaRefresh);
            Ok(Some("正在刷新额度…".into()))
        }
        "quota_discover" => {
            if !app.module_on(6) { return Err("AI 额度已关闭".into()); }
            if app.quota.glass.is_busy() { return Err("正在验证凭据，请等待连接完成或先取消".into()); }
            let mut next = app.quota.config.clone();
            let message = next.discover().message();
            next.save_checked()?;
            app.quota.config = next;
            app.quota.note = message.clone();
            Ok(Some(message))
        }
        "quota_enable" | "quota_pin" => {
            if app.quota.glass.is_busy() { return Err("正在验证凭据，请等待连接完成或先取消".into()); }
            let id = value.ok_or_else(|| "缺少额度账号".to_owned())?;
            let mut next = app.quota.config.clone();
            let Some(account) = next.accounts.iter_mut().find(|a| a.id == id) else { return Err("这个额度账号已不存在".into()); };
            let enabled = if action == "quota_enable" { account.enabled = !account.enabled; account.enabled } else { account.pinned = !account.pinned; account.enabled };
            let name = if account.alias.trim().is_empty() { account.provider.display_name().to_owned() } else { account.alias.clone() };
            next.save_checked()?;
            app.quota.config = next;
            Ok(Some(format!("{}：{}", name, if action == "quota_enable" { if enabled {"已恢复监控"} else {"已暂停监控"} } else if enabled {"已常驻岛上"} else {"已取消常驻"})))
        }
        "quota_select" => {
            if app.quota.glass.is_busy() { return Err("正在验证凭据，请等待连接完成或先取消".into()); }
            let id = value.ok_or_else(|| "缺少额度账号".to_owned())?;
            let Some(account) = app.quota.config.accounts.iter().find(|a| a.id == id && a.enabled) else { return Err("只能选择已启用且存在的账号".into()); };
            let mut next = app.quota.config.clone();
            let name = if account.alias.trim().is_empty() { account.provider.display_name().to_owned() } else { account.alias.clone() };             let selected = account.id.clone();             next.selected = selected;
            next.save_checked()?;
            app.quota.config = next;
            Ok(Some(format!("当前额度账号已切换为 {name}")))
        }
        "quota_remove" => {
            let id = value.ok_or_else(|| "缺少额度账号".to_owned())?;
            if app.quota.glass.is_busy() { return Err("正在验证凭据，请等待连接完成或先取消".into()); }
            if !app.quota.config.accounts.iter().any(|a| a.id == id) { return Err("这个额度账号已不存在".into()); }
            let message = app.glass_quota_remove(id)?;
            Ok(Some(message))
        }
        "calendar_form_reset" => {
            if app.calendar.testing { return Err("日历连接还在处理中，请稍候".into()); }
            let provider = app.calendar.form.provider;
            app.calendar.form = crate::app::CalendarForm { provider, ..Default::default() };
            app.calendar.note.clear();
            app.calendar.note_error = false;
            Ok(Some("已清空日历账号表单".into()))
        }
        "calendar_form_test" => {
            if !app.module_on(7) { return Err("日程模块已关闭".into()); }
            if app.calendar.testing { return Err("日历连接还在处理中，请稍候".into()); }
            let form = &app.calendar.form;
            let server = if form.provider.custom_server() {
                Some(crate::calendar::normalize_server(&form.server).ok_or_else(|| "请填写以 https:// 开头的服务器地址".to_owned())?)
            } else { None };
            let username = form.username.trim();
            if username.is_empty() { return Err("请先填写用户名或账号".to_owned()); }
            let secret = form.password.clone();
            if secret.is_empty() { return Err("请先填写平台提供的密码".to_owned()); }
            let config = crate::calendar::Config { provider: form.provider, username: username.to_owned(), href: None, server };
            app.calendar.testing = true;
            app.calendar.form.close_after_save = true;
            app.calendar.test_password = secret.clone();
            app.calendar.note = "正在连接日历…".into();
            app.calendar.note_error = false;
            app.pending.push(Cmd::CalendarTest(config, secret));
            Ok(None)
        }
        "calendar_sync" | "calendar_forget" | "calendar_import" => {
            if !app.module_on(7) { return Err("日程模块已关闭".into()); }
            match action {
                "calendar_sync" => {
                    if app.calendar.config.is_none() { return Err("还没有连接日历".into()); }
                    app.calendar.note = "正在同步…".into();
                    app.calendar.note_error = false;
                    app.pending.push(Cmd::CalendarSync);
                    Ok(Some("正在同步日程…".into()))
                }
                "calendar_forget" => {
                    if app.calendar.testing { return Err("日历连接还在处理中，请稍候".into()); }
                    if app.calendar.config.is_none() { return Err("还没有连接日历".into()); }
                    app.pending.push(Cmd::CalendarForget);
                    Ok(Some("正在断开日历…".into()))
                }
                _ => {
                    if app.calendar.testing { return Err("日历正在连接，请稍候".into()); }
                    app.pending.push(Cmd::CalendarImport);
                    Ok(None)
                }
            }
        }
        "weather_test" | "weather_search" | "weather_choose" | "weather_apply" | "weather_clear_key" => {
            if !app.module_on(8) { return Err("天气模块已关闭".into()); }
            match action {
                "weather_test" => {
                    if app.weather_source.glass_testing() { return Err("连接测试正在进行，请稍候".into()); }
                    app.weather_source.glass_test();
                    Ok(Some("正在测试天气连接…".into()))
                }
                "weather_search" => {
                    if app.weather_source.query.trim().is_empty() { return Err("请先输入城市名称或拼音".into()); }
                    if !app.weather_source.glass_ready() { return Err("请先测试并确认天气连接".into()); }
                    app.weather_source.glass_search();
                    Ok(Some("正在搜索城市…".into()))
                }
                "weather_choose" => {
                    let index: usize = value.ok_or_else(|| "缺少城市候选".to_owned())?.parse().map_err(|_| "城市候选编号无效".to_owned())?;
                    if !app.weather_source.glass_choose(index) { return Err("这个城市候选已失效，请重新搜索".into()); }
                    Ok(None)
                }
                "weather_apply" => {
                    if app.weather_source.selected == crate::qweather::Provider::Qweather {
                        if !app.weather_source.glass_tested() && !app.weather_source.glass_ready() { return Err("请先测试并确认天气连接".into()); }
                        if app.weather_source.glass_choice().is_none() && app.weather_source.picked.is_none() { return Err("请先搜索并选择一个城市".into()); }
                    }
                    app.weather_glass_apply()
                }
                _ => { app.weather_source.glass_clear_secret(); Ok(None) }
            }
        }
        "weather_select" | "weather_remove" => {
            if !app.module_on(8) { return Err("天气模块已关闭".into()); }
            let index: usize = value.ok_or_else(|| "缺少城市".to_owned())?.parse().map_err(|_| "城市编号无效".to_owned())?;
            let place = app.settings.weather_saved.get(index).cloned().ok_or_else(|| "这个城市已不在保存列表中".to_owned())?;
            if action == "weather_select" {
                let name = place.label.clone();
                app.switch_weather_city(Some(place));
                Ok(Some(format!("已切换到 {name}")))
            } else {
                let name = place.label.clone();
                app.remove_weather_city(&place);
                Ok(Some(format!("已移除 {name}")))
            }
        }
        "plugin_toggle" => {
            #[cfg(feature = "sdk-js")]
            {
                let id = value.ok_or_else(|| "缺少插件标识".to_owned())?;
                let enabled = app.plugins.web_catalog().into_iter().find(|p| p.0 == id).map(|p| p.4).ok_or_else(|| "这个插件已不在列表中".to_owned())?;
                app.plugins.web_enable(id, !enabled).map_err(|e| format!("{e}"))?;
                Ok(Some(if enabled { "插件已停用" } else { "插件已启用" }.into()))
            }
            #[cfg(not(feature = "sdk-js"))]
            {
                let _ = value;
                Err("当前构建没有包含插件运行时".into())
            }
        }
        "plugin_update" => {
            #[cfg(feature = "sdk-js")]
            {
                let id = value.filter(|id| !id.is_empty()).ok_or_else(|| String::from("缺少插件标识"))?;
                let version = app.plugins.web_update(id).map_err(|e| format!("{e}"))?;
                Ok(Some(format!("正在下载并更新到 v{version}…")))
            }
            #[cfg(not(feature = "sdk-js"))]
            { let _ = value; Err(String::from("当前构建没有包含插件运行时")) }
        }
        "plugin_uninstall_keep" | "plugin_uninstall_purge" => {
            #[cfg(feature = "sdk-js")]
            {
                let id = value.filter(|id| !id.is_empty()).ok_or_else(|| String::from("缺少插件标识"))?;
                let keep = action == "plugin_uninstall_keep";
                app.plugins.web_uninstall(id, keep).map_err(|e| format!("{e}"))?;
                Ok(Some(if keep { "插件已卸载，设置与私有数据已保留" } else { "插件与数据已删除" }.into()))
            }
            #[cfg(not(feature = "sdk-js"))]
            { let _ = (action, value); Err(String::from("当前构建没有包含插件运行时")) }
        }
        _ => Err("这个动作不支持从玻璃页执行".into()),
    }
}
