//! 农历换算、中国法定假日与天气解析（密码页日历/天气的数据层）。
//!
//! 农历采用查表法（1900–2100），位表取自 jjonline/calendar.js
//! （数据源：香港天文台；含 2057/1996 年修正）。全部为纯函数，便于单测。

use std::sync::Arc;

/// 农历 1900–2100 年闰月/大小月位表（每年一项）。
/// 编码：低 4 位=闰月月份（0=无闰月）；0x10000 位=闰月天数（1=30 天）；
/// 位 15..4 依次为正月至腊月，1=大月 30 天、0=小月 29 天。
#[rustfmt::skip]
pub const LUNAR_INFO: [u32; 200] = [
    0x04bd8,0x04ae0,0x0a570,0x054d5,0x0d260,0x0d950,0x16554,0x056a0,0x09ad0,0x055d2, //1900-1909
    0x04ae0,0x0a5b6,0x0a4d0,0x0d250,0x1d255,0x0b540,0x0d6a0,0x0ada2,0x095b0,0x14977, //1910-1919
    0x04970,0x0a4b0,0x0b4b5,0x06a50,0x06d40,0x1ab54,0x02b60,0x09570,0x052f2,0x04970, //1920-1929
    0x06566,0x0d4a0,0x0ea50,0x16a95,0x05ad0,0x02b60,0x186e3,0x092e0,0x1c8d7,0x0c950, //1930-1939
    0x0d4a0,0x1d8a6,0x0b550,0x056a0,0x1a5b4,0x025d0,0x092d0,0x0d2b2,0x0a950,0x0b557, //1940-1949
    0x06ca0,0x0b550,0x15355,0x04da0,0x0a5b0,0x14573,0x052b0,0x0a9a8,0x0e950,0x06aa0, //1950-1959
    0x0aea6,0x0ab50,0x04b60,0x0aae4,0x0a570,0x05260,0x0f263,0x0d950,0x05b57,0x056a0, //1960-1969
    0x096d0,0x04dd5,0x04ad0,0x0a4d0,0x0d4d4,0x0d250,0x0d558,0x0b540,0x0b6a0,0x195a6, //1970-1979
    0x095b0,0x049b0,0x0a974,0x0a4b0,0x0b27a,0x06a50,0x06d40,0x0af46,0x0ab60,0x09570, //1980-1989
    0x04af5,0x04970,0x064b0,0x074a3,0x0ea50,0x06b58,0x05ac0,0x0ab60,0x096d5,0x092e0, //1990-1999
    0x0c960,0x0d954,0x0d4a0,0x0da50,0x07552,0x056a0,0x0abb7,0x025d0,0x092d0,0x0cab5, //2000-2009
    0x0a950,0x0b4a0,0x0baa4,0x0ad50,0x055d9,0x04ba0,0x0a5b0,0x15176,0x052b0,0x0a930, //2010-2019
    0x07954,0x06aa0,0x0ad50,0x05b52,0x04b60,0x0a6e6,0x0a4e0,0x0d260,0x0ea65,0x0d530, //2020-2029
    0x05aa0,0x076a3,0x096d0,0x04afb,0x04ad0,0x0a4d0,0x1d0b6,0x0d250,0x0d520,0x0dd45, //2030-2039
    0x0b5a0,0x056d0,0x055b2,0x049b0,0x0a577,0x0a4b0,0x0aa50,0x1b255,0x06d20,0x0ada0, //2040-2049
    0x14b63,0x09370,0x049f8,0x04970,0x064b0,0x168a6,0x0ea50,0x06aa0,0x1a6c4,0x0aae0, //2050-2059
    0x092e0,0x0d2e3,0x0c960,0x0d557,0x0d4a0,0x0da50,0x05d55,0x056a0,0x0a6d0,0x055d4, //2060-2069
    0x052d0,0x0a9b8,0x0a950,0x0b4a0,0x0b6a6,0x0ad50,0x055a0,0x0aba4,0x0a5b0,0x052b0, //2070-2079
    0x0b273,0x06930,0x07337,0x06aa0,0x0ad50,0x14b55,0x04b60,0x0a570,0x054e4,0x0d160, //2080-2089
    0x0e968,0x0d520,0x0daa0,0x16aa6,0x056d0,0x04ae0,0x0a9d4,0x0a2d0,0x0d150,0x0f252, //2090-2099
];

/// 天数（自 1970-01-01，proleptic Gregorian）→（年，月，日）。
pub fn civil_from_days(days_since_epoch: i64) -> (i64, u32, u32) {
    let z = days_since_epoch + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64; // [0, 146096]
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; // [0, 399]
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
    let mp = (5 * doy + 2) / 153; // [0, 11]
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32; // [1, 31]
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32; // [1, 12]
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// （年，月，日）→ 天数（自 1970-01-01）。Howard Hinnant 算法。
pub fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64; // [0, 399]
    let mp = if m > 2 { m - 3 } else { m + 9 } as u64; // [0, 11]
    let doy = (153 * mp + 2) / 5 + u64::from(d) - 1; // [0, 365]
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy; // [0, 146096]
    era * 146_097 + doe as i64 - 719_468
}

/// 公历闰年。
pub fn is_leap_solar(y: i64) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}

/// 公历 y 年 m 月的天数。
pub fn solar_days_in_month(y: i64, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_solar(y) => 29,
        2 => 28,
        _ => 30,
    }
}

/// 星期（0=周日 … 6=周六）：纪元日 1970-01-01 是周四。
pub fn weekday_sunday_first(days_since_epoch: i64) -> u32 {
    (days_since_epoch.rem_euclid(7) as u32 + 4) % 7
}

/// 农历 y 年的位表项；超出范围返回 None。
fn info(y: i64) -> Option<u32> {
    LUNAR_INFO.get((y - 1900) as usize).copied()
}

/// 农历 y 年的闰月月份（0 = 无闰月）。
pub fn leap_month(y: i64) -> u32 {
    info(y).map_or(0, |v| v & 0xf)
}

/// 农历 y 年闰月的天数（无闰月为 0）。
pub fn leap_days(y: i64) -> u32 {
    match info(y) {
        Some(v) if v & 0xf != 0 => {
            if v & 0x10000 != 0 {
                30
            } else {
                29
            }
        }
        _ => 0,
    }
}

/// 农历 y 年 m 月（1–12，普通月）的天数。
pub fn lunar_month_days(y: i64, m: u32) -> Option<u32> {
    let v = info(y)?;
    Some(if v & (0x10000 >> m) != 0 { 30 } else { 29 })
}

/// 农历 y 年全年总天数。
pub fn lunar_year_days(y: i64) -> Option<u32> {
    let v = info(y)?;
    let mut sum = 348u32;
    let mut mask = 0x8000u32;
    while mask >= 0x10 {
        if v & mask != 0 {
            sum += 1;
        }
        mask >>= 1;
    }
    Some(sum + leap_days(y))
}

/// 农历日期。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LunarDate {
    pub year: i64,
    pub month: u32,
    pub day: u32,
    /// 是否闰月。
    pub leap: bool,
}

/// 公历 → 农历（1900-01-31 起查表；超出范围返回 None）。
pub fn solar_to_lunar(y: i64, m: u32, d: u32) -> Option<LunarDate> {
    let mut offset = days_from_civil(y, m, d) - days_from_civil(1900, 1, 31);
    if offset < 0 {
        return None;
    }
    let mut lunar_year: i64 = 1900;
    loop {
        let days = i64::from(lunar_year_days(lunar_year)?);
        if offset < days {
            break;
        }
        offset -= days;
        lunar_year += 1;
        if lunar_year > 2100 {
            return None;
        }
    }
    let leap = leap_month(lunar_year);
    let mut is_leap = false;
    let mut month: u32 = 1;
    let mut temp: i64 = 0;
    while month < 13 && offset > 0 {
        if leap > 0 && month == leap + 1 && !is_leap {
            month -= 1;
            is_leap = true;
            temp = i64::from(leap_days(lunar_year));
        } else {
            temp = i64::from(lunar_month_days(lunar_year, month)?);
        }
        if is_leap && month == leap + 1 {
            is_leap = false;
        }
        offset -= temp;
        month += 1;
    }
    if offset == 0 && leap > 0 && month == leap + 1 {
        if is_leap {
            is_leap = false;
        } else {
            is_leap = true;
            month -= 1;
        }
    }
    if offset < 0 {
        offset += temp;
        month -= 1;
    }
    Some(LunarDate {
        year: lunar_year,
        month,
        day: (offset + 1) as u32,
        leap: is_leap,
    })
}

const LUNAR_MONTH_NAMES: [&str; 12] = [
    "正", "二", "三", "四", "五", "六", "七", "八", "九", "十", "冬", "腊",
];
const GAN: [&str; 10] = ["甲", "乙", "丙", "丁", "戊", "己", "庚", "辛", "壬", "癸"];
const ZHI: [&str; 12] = [
    "子", "丑", "寅", "卯", "辰", "巳", "午", "未", "申", "酉", "戌", "亥",
];

/// 农历月名（含闰前缀），如「正月」「闰二月」「腊月」。
pub fn lunar_month_name(month: u32, leap: bool) -> String {
    let base = LUNAR_MONTH_NAMES
        .get((month.clamp(1, 12) - 1) as usize)
        .copied()
        .unwrap_or("?");
    if leap {
        format!("闰{base}月")
    } else {
        format!("{base}月")
    }
}

/// 农历日名：初一…初十、十一…十九、二十、廿一…廿九、三十。
pub fn lunar_day_name(day: u32) -> String {
    const DIGITS: [&str; 10] = ["一", "二", "三", "四", "五", "六", "七", "八", "九", "十"];
    match day {
        10 => "初十".into(),
        20 => "二十".into(),
        30 => "三十".into(),
        1..=9 => format!("初{}", DIGITS[(day - 1) as usize]),
        11..=19 => format!("十{}", DIGITS[(day - 11) as usize]),
        21..=29 => format!("廿{}", DIGITS[(day - 21) as usize]),
        _ => format!("{day}"),
    }
}

/// 农历年的干支（如 2026 → 「丙午」）。
pub fn ganzhi_year(lunar_year: i64) -> String {
    let gan = GAN[(lunar_year - 4).rem_euclid(10) as usize];
    let zhi = ZHI[(lunar_year - 4).rem_euclid(12) as usize];
    format!("{gan}{zhi}")
}

/// 清明节所在公历日（21 世纪寿星公式：4 月 4 或 5 日）。
pub fn qingming_day(y: i64) -> u32 {
    if !(2000..=2099).contains(&y) {
        return 5;
    }
    let yy = (y % 100) as f64;
    (yy * 0.2422 + 4.81).floor() as u32 - ((yy / 4.0).floor() as u32)
}

/// 中国法定假日（基础假日，不含国务院年度调休安排）。
/// 返回 i18n key（calendar 模块不感知语言）。
pub fn statutory_holiday(y: i64, m: u32, d: u32) -> Option<&'static str> {
    match (m, d) {
        (1, 1) => return Some("holiday-newyear"),
        (5, 1) => return Some("holiday-labour"),
        (10, 1) => return Some("holiday-national"),
        (4, day) if day == qingming_day(y) => return Some("holiday-qingming"),
        _ => {}
    }
    let lunar = solar_to_lunar(y, m, d)?;
    match (lunar.month, lunar.day, lunar.leap) {
        (1, 1..=3, false) => Some("holiday-cny"),
        (12, day, false) if Some(day) == lunar_month_days(lunar.year, 12) => {
            Some("holiday-cny-eve")
        }
        (5, 5, false) => Some("holiday-duanwu"),
        (8, 15, false) => Some("holiday-zhongqiu"),
        _ => None,
    }
}

// ------------------------------------------------------- 月网格 / 年度安排

/// 当月日历网格（完整周、无空白）：周日起头，前后用相邻月份的真实
/// 日期补位，尾部补齐整周。返回 `(年, 月, 日)`；调用方据此区分
/// 月内/月外（月外日期以斜体弱化显示）。
pub fn month_grid(y: i64, m: u32) -> Vec<(i64, u32, u32)> {
    let first_days = days_from_civil(y, m, 1);
    let first = weekday_sunday_first(first_days);
    let start = first_days - i64::from(first);
    let total = (first as usize + solar_days_in_month(y, m) as usize).div_ceil(7) * 7;
    (0..total)
        .map(|i| civil_from_days(start + i as i64))
        .collect()
}

/// 国务院办公厅年度放假安排：官方通知的完整休息日区间（含调休连休的
/// 周末）与调休补班日。每年通知（约上年 11 月发布）后在此追加一项；
/// 未收录的年份回退 `statutory_holiday` 的算法推算（仅法定日当天）。
pub struct YearSchedule {
    pub year: i64,
    /// `(起月, 起日, 止月, 止日, i18n key)`，官方安排均不跨月。
    pub ranges: &'static [(u32, u32, u32, u32, &'static str)],
    /// 调休补班日（周末上班）`(月, 日)`。
    pub makeup: &'static [(u32, u32)],
}

/// 2026 年安排（国办发明电〔2025〕7 号，2025-11-04 发布）：
/// 元旦 1/1–1/3（1/4 补班）；春节 2/15–2/23（2/14、2/28 补班）；
/// 清明 4/4–4/6；劳动节 5/1–5/5（5/9 补班）；端午 6/19–6/21；
/// 中秋 9/25–9/27；国庆 10/1–10/7（9/20、10/10 补班）。
pub const SCHEDULE_2026: YearSchedule = YearSchedule {
    year: 2026,
    ranges: &[
        (1, 1, 1, 3, "holiday-newyear"),
        (2, 15, 2, 23, "holiday-cny"),
        (4, 4, 4, 6, "holiday-qingming"),
        (5, 1, 5, 5, "holiday-labour"),
        (6, 19, 6, 21, "holiday-duanwu"),
        (9, 25, 9, 27, "holiday-zhongqiu"),
        (10, 1, 10, 7, "holiday-national"),
    ],
    makeup: &[(1, 4), (2, 14), (2, 28), (5, 9), (9, 20), (10, 10)],
};

/// 全部已收录的年度安排（新年度官方通知发布后追加）。
pub const SCHEDULES: &[&YearSchedule] = &[&SCHEDULE_2026];

/// 某年的官方安排；未收录返回 None。
pub fn year_schedule(y: i64) -> Option<&'static YearSchedule> {
    SCHEDULES.iter().copied().find(|s| s.year == y)
}

/// 假期标记：优先年度官方安排（含调休连休区间）；未收录年份回退
/// `statutory_holiday` 算法推算。返回 i18n key。
pub fn holiday_label(y: i64, m: u32, d: u32) -> Option<&'static str> {
    if let Some(s) = year_schedule(y) {
        return s
            .ranges
            .iter()
            .find(|&&(sm, sd, em, ed, _)| m == sm && m == em && d >= sd && d <= ed)
            .map(|&(_, _, _, _, key)| key);
    }
    statutory_holiday(y, m, d)
}

/// 调休补班日（周末但官方安排为上班日）。
pub fn is_makeup_workday(y: i64, m: u32, d: u32) -> bool {
    year_schedule(y).is_some_and(|s| s.makeup.contains(&(m, d)))
}

// ------------------------------------------------------- 天气缓存（按天）

/// 天气缓存：以获取当天的日期为键，一天只联网一次。
#[derive(Debug, Clone, PartialEq)]
pub struct WeatherCache {
    /// 获取当天（本地日期 "YYYY-MM-DD"）；与今天相同则直接用缓存。
    pub date: String,
    /// 定位城市名（ipwho.is，通常为 ASCII）。
    pub city: String,
    /// 从当天起的逐日预报。
    pub days: Vec<WeatherDay>,
}

fn json_escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// 缓存 → 紧凑 JSON（写入 `gitpm-weather.json`）。
pub fn weather_cache_json(c: &WeatherCache) -> String {
    let mut out = String::from("{\"cache_date\":\"");
    out.push_str(&json_escape(&c.date));
    out.push_str("\",\"city\":\"");
    out.push_str(&json_escape(&c.city));
    out.push_str("\",\"days\":[");
    for (i, d) in c.days.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&format!(
            "{{\"date\":\"{}\",\"code\":{},\"tmin\":{},\"tmax\":{}}}",
            json_escape(&d.date),
            d.code,
            d.tmin,
            d.tmax
        ));
    }
    out.push_str("]}");
    out
}

/// 解析按天缓存 JSON（由 `weather_cache_json` 写出；损坏返回 None）。
pub fn parse_weather_cache(json: &str) -> Option<WeatherCache> {
    let date = json_get_string(json, "cache_date")?;
    let city = json_get_string(json, "city")?;
    let days_pos = json_value_start(json, "days")?;
    let rest = json[days_pos..].strip_prefix('[')?;
    let mut days = Vec::new();
    let bytes = rest.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'{' => {
                let end = rest[i..].find('}')? + i;
                let obj = &rest[i + 1..end];
                days.push(WeatherDay {
                    date: json_get_string(obj, "date")?,
                    code: json_get_number(obj, "code")? as i64,
                    tmin: json_get_number(obj, "tmin")? as i64,
                    tmax: json_get_number(obj, "tmax")? as i64,
                });
                i = end + 1;
            }
            b']' => break,
            _ => i += 1,
        }
    }
    if days.is_empty() {
        return None;
    }
    Some(WeatherCache { date, city, days })
}

/// 联网获取定位与未来 5 天天气，全部走中国天气网（weather.com.cn，
/// 气象局官方）：wgeo IP 定位得城市代码 → d1.weather_index 取 `var fc`
/// 预报数组。不可达时回退 wttr.in（3 天）。任何一步失败（离线/超时）
/// 返回 None，调用方静默降级为缓存。
/// `today`：本地日期 "YYYY-MM-DD"，作缓存键与预报年份锚点。
pub fn fetch_weather_online(today: &str) -> Option<WeatherCache> {
    // ureq 的 native-tls 特性只是适配器，必须显式挂载（Windows 走
    // 系统 Schannel，Win7 原生可用；不用 rustls 以规避 win7 构建问题）。
    let tls = Arc::new(ureq::native_tls::TlsConnector::new().ok()?);
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(std::time::Duration::from_secs(5))
        .timeout(std::time::Duration::from_secs(15))
        .tls_connector(tls)
        .build();
    if let Some((_code, city, days)) = fetch_weather_cn(&agent, today) {
        return Some(WeatherCache {
            date: today.to_string(),
            city,
            days,
        });
    }
    // 回退源：wttr.in 按 IP 自动定位（3 天）；无城市名，标题就不带。
    let days = fetch_wttr(&agent)?;
    Some(WeatherCache {
        date: today.to_string(),
        city: String::new(),
        days,
    })
}

/// 中国天气网：wgeo 定位 → d1 五日预报。城市名取自 wgeo 的 `addr`
/// （UTF-8）；d1 正文含 GBK 字节，按 lossy 读取（所需字段均为 ASCII）。
fn fetch_weather_cn(agent: &ureq::Agent, today: &str) -> Option<(String, String, Vec<WeatherDay>)> {
    let geo = http_get_utf8(
        agent,
        "https://wgeo.weather.com.cn/ip/",
        &[("Referer", "http://www.weather.com.cn/")],
    )?;
    let (code, city) = parse_wgeo(&geo)?;
    let url = format!("http://d1.weather.com.cn/weather_index/{code}.html");
    let body = http_get_utf8(
        agent,
        &url,
        &[
            ("Referer", "http://www.weather.com.cn/"),
            ("User-Agent", "Mozilla/5.0"),
        ],
    )?;
    let days = parse_weather_cn(&body, today)?;
    Some((code, city, days))
}

/// GET 请求 → 响应体（UTF-8 lossy：GBK 字节替换为占位符，不影响
/// ASCII 字段的解析）。
fn http_get_utf8(agent: &ureq::Agent, url: &str, headers: &[(&str, &str)]) -> Option<String> {
    let mut req = agent.get(url);
    for (k, v) in headers {
        req = req.set(k, v);
    }
    let resp = req.call().ok()?;
    let mut bytes = Vec::new();
    use std::io::Read;
    resp.into_reader().read_to_end(&mut bytes).ok()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

/// 解析 wgeo.weather.com.cn/ip/ 响应 →（城市代码，城市名）。
/// 格式：`var ip="...";var id="101020100";var addr="上海,上海,上海";`
pub fn parse_wgeo(body: &str) -> Option<(String, String)> {
    let code = extract_quoted(body, "var id=\"")?;
    if code.is_empty() {
        return None;
    }
    let addr = extract_quoted(body, "var addr=\"").unwrap_or_default();
    let city = addr.split(',').next().unwrap_or_default().trim();
    if city.is_empty() {
        let code2 = code.clone();
        return Some((code, code2));
    }
    Some((code, city.to_string()))
}

/// 在文本中提取 `marker` 之后的引号字符串（ASCII 场景，轻量实现）。
fn extract_quoted(text: &str, marker: &str) -> Option<String> {
    let start = text.find(marker)? + marker.len();
    let rest = &text[start..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

/// 中国天气网 d1 `weather_index/{code}.html` 响应 → 5 天预报。
/// 取 `var fc = {"f":[...]}` 数组，每日字段：`fa` 白天天气码、
/// `fc/fd` 最高/最低温、`fi` 日期 "MM/DD"（年份由 `today` 锚定，
/// 跨年时（12 月预报 1 月）顺延一年）。
pub fn parse_weather_cn(body: &str, today: &str) -> Option<Vec<WeatherDay>> {
    let (ty, tm, _td) = parse_iso_ymd(today)?;
    let fc_pos = body.find("var fc =")?;
    let arr = body[fc_pos..].find("\"f\":")? + fc_pos + 4;
    let arr = body[arr..].trim_start();
    let arr = arr.strip_prefix('[')?;
    let mut out = Vec::new();
    for obj in json_array_objects(arr) {
        // 单行异常跳过，不影响其余天数（容错站点格式变化）。
        let (Ok(cn_code), Ok(tmax), Ok(tmin), Some((Ok(m), Ok(d)))) = (
            json_get_string(obj, "fa")
                .or_else(|| json_get_string(obj, "fb"))
                .unwrap_or_default()
                .trim()
                .parse::<i64>(),
            json_get_string(obj, "fc").unwrap_or_default().trim().parse::<i64>(),
            json_get_string(obj, "fd").unwrap_or_default().trim().parse::<i64>(),
            json_get_string(obj, "fi")
                .unwrap_or_default()
                .split_once('/')
                .map(|(m, d)| (m.trim().parse::<u32>(), d.trim().parse::<u32>())),
        ) else {
            continue;
        };
        // fi 为 "MM/DD"：年份由 today 锚定，跨年（12 月预报 1 月）顺延。
        let y = if m < tm { ty + 1 } else { ty };
        out.push(WeatherDay {
            date: format!("{y:04}-{m:02}-{d:02}"),
            code: cn_code_to_wmo(cn_code),
            tmin,
            tmax,
        });
    }
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

/// "YYYY-MM-DD" → (年, 月, 日)；格式不符返回 None。
fn parse_iso_ymd(s: &str) -> Option<(i64, u32, u32)> {
    let b = s.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return None;
    }
    Some((
        s[0..4].parse().ok()?,
        s[5..7].parse().ok()?,
        s[8..10].parse().ok()?,
    ))
}

/// 中国天气网天气码 → 粗分类 WMO 代码，与其它源共用一套 i18n 文案。
/// 对照官方码表：0 晴 1 多云 2 阴 3 阵雨 4/5 雷阵雨 6 雨夹雪
/// 7–12 雨 13–17 雪 18 雾 19 冻雨 20/29–31 沙尘 21–25 雨 26–28 雪 53 霾。
pub fn cn_code_to_wmo(code: i64) -> i64 {
    match code {
        0 => 0,
        1 => 2,
        2 => 3,
        4 | 5 => 95,
        6 | 13..=17 | 26..=28 => 71,
        3 | 7..=12 | 19 | 21..=25 => 61,
        18 | 20 | 29..=31 | 53 => 45,
        _ => 2,
    }
}

/// wttr.in 预报（3 天，中国天气网不可达时的回退源；按 IP 自动定位）。
fn fetch_wttr(agent: &ureq::Agent) -> Option<Vec<WeatherDay>> {
    let body = http_get_utf8(agent, "https://wttr.in/?format=j1", &[])?;
    parse_wttr(&body)
}

// ------------------------------------------------------------- weather

/// 单日天气预报（open-meteo daily 行）。
#[derive(Debug, Clone, PartialEq)]
pub struct WeatherDay {
    /// 本地日期 "YYYY-MM-DD"。
    pub date: String,
    /// WMO 天气代码。
    pub code: i64,
    /// 最低/最高气温（℃）。
    pub tmin: i64,
    pub tmax: i64,
}

/// WMO 天气代码 → i18n key（粗分类，避免字体缺字形的图形符号）。
pub fn weather_label_key(code: i64) -> &'static str {
    match code {
        0 => "weather-sunny",
        1 | 2 => "weather-cloudy",
        3 => "weather-overcast",
        45 | 48 => "weather-fog",
        51..=67 | 80..=82 => "weather-rain",
        71..=77 | 85 | 86 => "weather-snow",
        95..=99 => "weather-thunder",
        _ => "weather-cloudy",
    }
}

/// 在 JSON 文本中定位 `"key"` 后的值起点（跳过空白与冒号）。
fn json_value_start(json: &str, key: &str) -> Option<usize> {
    let needle = format!("\"{key}\"");
    let mut from = 0;
    loop {
        let idx = json[from..].find(&needle)? + from;
        let mut pos = idx + needle.len();
        let bytes = json.as_bytes();
        while pos < bytes.len() && (bytes[pos] as char).is_ascii_whitespace() {
            pos += 1;
        }
        if bytes.get(pos) == Some(&b':') {
            pos += 1;
            while pos < bytes.len() && (bytes[pos] as char).is_ascii_whitespace() {
                pos += 1;
            }
            return Some(pos);
        }
        // 该 "key" 不是值键名（可能是别的串的内容），继续向后找。
        from = idx + needle.len();
    }
}

/// 读取 JSON 顶层（浅层）数值字段。天气响应扁平，够用且无依赖。
/// 布尔 `true`/`false` 分别按 1/0 读取（如 ipwho.is 的 success）。
pub fn json_get_number(json: &str, key: &str) -> Option<f64> {
    let pos = json_value_start(json, key)?;
    let rest = &json[pos..];
    if rest.starts_with("true") {
        return Some(1.0);
    }
    if rest.starts_with("false") {
        return Some(0.0);
    }
    let end = rest
        .find(|c: char| {
            !(c.is_ascii_digit() || c == '-' || c == '+' || c == '.' || c == 'e' || c == 'E')
        })
        .unwrap_or(rest.len());
    rest[..end].parse().ok()
}

/// 读取 JSON 字符串字段（处理 \" 转义）。
pub fn json_get_string(json: &str, key: &str) -> Option<String> {
    let pos = json_value_start(json, key)?;
    let rest = &json[pos..];
    let rest = rest.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = rest.char_indices();
    while let Some((i, c)) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => match chars.next() {
                Some((_, '"')) => out.push('"'),
                Some((_, '\\')) => out.push('\\'),
                Some((_, '/')) => out.push('/'),
                Some((_, 'n')) => out.push('\n'),
                Some((_, 't')) => out.push('\t'),
                Some((_, 'r')) => out.push('\r'),
                Some((_, 'u')) => {
                    // 取 4 位十六进制；仅覆盖 BMP，天气城市名足够。
                    let hex = rest.get(i + 2..i + 6)?;
                    let cp = u32::from_str_radix(hex, 16).ok()?;
                    out.push(char::from_u32(cp).unwrap_or('\u{fffd}'));
                    chars.next(); // 已消费 4 个 hex 字符中的 1 个，补齐剩余
                    for _ in 0..3 {
                        chars.next();
                    }
                }
                _ => out.push('\\'),
            },
            c => out.push(c),
        }
    }
    None
}

/// 在数组文本（指向 `[` 之后）中按括号深度提取顶层 `{...}` 对象内容。/// 与轻量浅层解析器配套：足够处理 wttr.in j1 的两层嵌套（astronomy/hourly）。
fn json_array_objects(s: &str) -> Vec<&str> {
    let bytes = s.as_bytes();
    let mut i = 0;
    let mut out = Vec::new();
    while i < bytes.len() {
        match bytes[i] {
            b'{' => {
                let start = i;
                let mut depth = 0usize;
                let mut in_str = false;
                while i < bytes.len() {
                    let b = bytes[i];
                    if in_str {
                        if b == b'\\' {
                            i += 1;
                        } else if b == b'"' {
                            in_str = false;
                        }
                    } else {
                        match b {
                            b'"' => in_str = true,
                            b'{' => depth += 1,
                            b'}' => {
                                depth -= 1;
                                if depth == 0 {
                                    i += 1;
                                    break;
                                }
                            }
                            _ => {}
                        }
                    }
                    i += 1;
                }
                out.push(&s[start + 1..i - 1]);
            }
            b']' => break,
            _ => i += 1,
        }
    }
    out
}

/// wttr.in（WWO 天气代码）→ 粗分类 WMO 代码，与 open-meteo 共用一套文案。
pub fn wwo_to_wmo(code: i64) -> i64 {
    match code {
        113 => 0,
        116 => 2,
        119 | 122 => 3,
        143 | 248 | 260 => 45,
        200 | 386 | 389 => 95,
        179 | 227 | 230 | 323..=338 | 368 | 371 | 374 | 377 | 392 | 395 => 71,
        _ => 61, // 其余雨/冻雨/冰粒归「雨」
    }
}

/// 解析 wttr.in `format=j1` 响应 → 逐日预报（3 天）。
/// 日级天气代码取正午（`time` == "1200"）时段；缺失时回退第一个时段。
pub fn parse_wttr(json: &str) -> Option<Vec<WeatherDay>> {
    let days_pos = json_value_start(json, "weather")?;
    let rest = json[days_pos..].strip_prefix('[')?;
    let mut out = Vec::new();
    for obj in json_array_objects(rest) {
        let date = json_get_string(obj, "date")?;
        let tmax: i64 = json_get_string(obj, "maxtempC")?.trim().parse().ok()?;
        let tmin: i64 = json_get_string(obj, "mintempC")?.trim().parse().ok()?;
        let hourly_pos = json_value_start(obj, "hourly")?;
        let hourly = obj[hourly_pos..].trim_start();
        let hourly = hourly.strip_prefix('[')?;
        let hours = json_array_objects(hourly);
        let noon = hours
            .iter()
            .find(|h| json_get_string(h, "time").as_deref() == Some("1200"))
            .or_else(|| hours.first())?;
        let wwo = json_get_string(noon, "weatherCode")?.trim().parse().ok()?;
        out.push(WeatherDay {
            date,
            code: wwo_to_wmo(wwo),
            tmin,
            tmax,
        });
    }
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_roundtrip_and_epoch_anchor() {
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(days_from_civil(1900, 1, 31), -25_537);
        // 往返：2026-02-17（春节）。
        let days = days_from_civil(2026, 2, 17);
        assert_eq!(civil_from_days(days), (2026, 2, 17));
        assert_eq!(days_from_civil(2000, 2, 29), 11016);
    }

    #[test]
    fn weekday_anchor_cases() {
        // 1970-01-01 周四；2026-11-29 周日；2026-11-28 周六。
        assert_eq!(weekday_sunday_first(0), 4);
        assert_eq!(weekday_sunday_first(days_from_civil(2026, 11, 29)), 0);
        assert_eq!(weekday_sunday_first(days_from_civil(2026, 11, 28)), 6);
    }

    #[test]
    fn solar_to_lunar_known_dates() {
        // 春节锚点（公开万年历可查证）。
        assert_eq!(
            solar_to_lunar(2024, 2, 10),
            Some(LunarDate {
                year: 2024,
                month: 1,
                day: 1,
                leap: false
            })
        );
        assert_eq!(
            solar_to_lunar(2025, 1, 29),
            Some(LunarDate {
                year: 2025,
                month: 1,
                day: 1,
                leap: false
            })
        );
        assert_eq!(
            solar_to_lunar(2026, 2, 17),
            Some(LunarDate {
                year: 2026,
                month: 1,
                day: 1,
                leap: false
            })
        );
        // 端午 2025-05-31 = 五月初五；中秋 2025-10-06 = 八月十五。
        assert_eq!(
            solar_to_lunar(2025, 5, 31),
            Some(LunarDate {
                year: 2025,
                month: 5,
                day: 5,
                leap: false
            })
        );
        assert_eq!(
            solar_to_lunar(2025, 10, 6),
            Some(LunarDate {
                year: 2025,
                month: 8,
                day: 15,
                leap: false
            })
        );
        // 闰月：2020 闰四月初一 = 2020-05-23；2023 闰二月初一 = 2023-03-22。
        assert_eq!(
            solar_to_lunar(2020, 5, 23),
            Some(LunarDate {
                year: 2020,
                month: 4,
                day: 1,
                leap: true
            })
        );
        assert_eq!(
            solar_to_lunar(2023, 3, 22),
            Some(LunarDate {
                year: 2023,
                month: 2,
                day: 1,
                leap: true
            })
        );
        // 当天（开发日）：2026-11-29 = 丙午年十月廿一（万年历核实）。
        assert_eq!(
            solar_to_lunar(2026, 11, 29),
            Some(LunarDate {
                year: 2026,
                month: 10,
                day: 21,
                leap: false
            })
        );
        // 范围外。
        assert_eq!(solar_to_lunar(1899, 12, 31), None);
    }

    #[test]
    fn lunar_names() {
        assert_eq!(lunar_month_name(1, false), "正月");
        assert_eq!(lunar_month_name(12, false), "腊月");
        assert_eq!(lunar_month_name(4, true), "闰四月");
        assert_eq!(lunar_day_name(1), "初一");
        assert_eq!(lunar_day_name(10), "初十");
        assert_eq!(lunar_day_name(15), "十五");
        assert_eq!(lunar_day_name(20), "二十");
        assert_eq!(lunar_day_name(21), "廿一");
        assert_eq!(lunar_day_name(29), "廿九");
        assert_eq!(lunar_day_name(30), "三十");
        assert_eq!(ganzhi_year(2024), "甲辰");
        assert_eq!(ganzhi_year(2025), "乙巳");
        assert_eq!(ganzhi_year(2026), "丙午");
    }

    #[test]
    fn qingming_formula() {
        // 公开历表：2024/2025 清明为 4/4，2026 为 4/5。
        assert_eq!(qingming_day(2024), 4);
        assert_eq!(qingming_day(2025), 4);
        assert_eq!(qingming_day(2026), 5);
    }

    #[test]
    fn statutory_holiday_cases() {
        assert_eq!(statutory_holiday(2026, 1, 1), Some("holiday-newyear"));
        assert_eq!(statutory_holiday(2026, 5, 1), Some("holiday-labour"));
        assert_eq!(statutory_holiday(2026, 10, 1), Some("holiday-national"));
        assert_eq!(statutory_holiday(2026, 4, 5), Some("holiday-qingming"));
        assert_eq!(statutory_holiday(2026, 4, 4), None);
        // 春节 2026：除夕 2/16、初一~初三 2/17–2/19。
        assert_eq!(statutory_holiday(2026, 2, 16), Some("holiday-cny-eve"));
        assert_eq!(statutory_holiday(2026, 2, 17), Some("holiday-cny"));
        assert_eq!(statutory_holiday(2026, 2, 19), Some("holiday-cny"));
        assert_eq!(statutory_holiday(2026, 2, 20), None);
        // 端午 / 中秋。
        assert_eq!(statutory_holiday(2025, 5, 31), Some("holiday-duanwu"));
        assert_eq!(statutory_holiday(2025, 10, 6), Some("holiday-zhongqiu"));
        // 普通日。
        assert_eq!(statutory_holiday(2026, 11, 29), None);
    }

    #[test]
    fn weather_label_mapping() {
        assert_eq!(weather_label_key(0), "weather-sunny");
        assert_eq!(weather_label_key(2), "weather-cloudy");
        assert_eq!(weather_label_key(3), "weather-overcast");
        assert_eq!(weather_label_key(45), "weather-fog");
        assert_eq!(weather_label_key(63), "weather-rain");
        assert_eq!(weather_label_key(73), "weather-snow");
        assert_eq!(weather_label_key(95), "weather-thunder");
    }

    #[test]
    fn month_grid_layout() {
        // 2026-11-01 是周日：无前置补位，30 天补齐到 35 格；
        // 尾部以 12 月日期补满整周（无空白）。
        let grid = month_grid(2026, 11);
        assert_eq!(grid[0], (2026, 11, 1));
        assert_eq!(grid.len(), 35);
        assert_eq!(grid[29], (2026, 11, 30));
        assert_eq!(grid[30], (2026, 12, 1));
        assert_eq!(grid[34], (2026, 12, 5));
        // 2026-02-01 是周日（28 天 → 恰好 4 周，无补位）。
        assert_eq!(month_grid(2026, 2).len(), 28);
        // 2026-08-01 是周六：首行以 7 月末尾补 6 格；2026-08-31 是周一，
        // 尾部以 9 月补 6 格。
        let aug = month_grid(2026, 8);
        assert_eq!(aug[0], (2026, 7, 26));
        assert_eq!(aug[6], (2026, 8, 1));
        assert_eq!(aug.len(), 42);
        assert_eq!(aug[36], (2026, 8, 31));
        assert_eq!(aug[37], (2026, 9, 1));
        // 跨年：2027-01-01 是周五，首行以 2026-12-27（周日）起头。
        let jan = month_grid(2027, 1);
        assert_eq!(jan[0], (2026, 12, 27));
        assert_eq!(jan[5], (2027, 1, 1));
    }

    #[test]
    fn schedule_2026_holiday_and_makeup() {
        // 年度安排优先：含调休连休的休息日与法定日。
        assert_eq!(holiday_label(2026, 1, 3), Some("holiday-newyear"));
        assert_eq!(holiday_label(2026, 2, 15), Some("holiday-cny"));
        assert_eq!(holiday_label(2026, 2, 23), Some("holiday-cny"));
        assert_eq!(holiday_label(2026, 10, 7), Some("holiday-national"));
        // 安排内的普通周末不标假期。
        assert_eq!(holiday_label(2026, 1, 10), None);
        // 未收录年份回退算法推算（2025 端午 5/31）。
        assert_eq!(holiday_label(2025, 5, 31), Some("holiday-duanwu"));
        // 调休补班日。
        assert!(is_makeup_workday(2026, 1, 4));
        assert!(is_makeup_workday(2026, 2, 14));
        assert!(is_makeup_workday(2026, 10, 10));
        assert!(!is_makeup_workday(2026, 1, 11));
        assert!(!is_makeup_workday(2025, 1, 4));
    }

    #[test]
    fn parse_wttr_j1() {
        // 取自真实 wttr.in j1 响应的结构（含嵌套 astronomy/hourly）。
        let j = r#"{
  "current_condition": [{"temp_C": "12", "weatherCode": "113"}],
  "weather": [
    {
      "astronomy": [{"moon_phase": "Waning Gibbous", "sunset": "04:52 PM"}],
      "avgtempC": "11",
      "date": "2026-11-29",
      "hourly": [
        {"time": "0", "weatherCode": "113", "weatherDesc": [{"value": "Clear"}]},
        {"time": "1200", "weatherCode": "116", "weatherDesc": [{"value": "Partly cloudy"}]}
      ],
      "maxtempC": "14",
      "mintempC": "6"
    },
    {
      "date": "2026-11-30",
      "hourly": [
        {"time": "1200", "weatherCode": "176", "weatherDesc": [{"value": "Patchy rain possible"}]}
      ],
      "maxtempC": "12",
      "mintempC": "7"
    }
  ]
}"#;
        let days = parse_wttr(j).expect("parse wttr");
        assert_eq!(days.len(), 2);
        assert_eq!(days[0].date, "2026-11-29");
        assert_eq!(days[0].tmin, 6);
        assert_eq!(days[0].tmax, 14);
        // 日级代码取正午时段 116（而非凌晨的 113），并归一为 WMO。
        assert_eq!(days[0].code, 2);
        // WWO 176（可能有零星降雨）→ 雨。
        assert_eq!(days[1].code, 61);
        assert_eq!(weather_label_key(days[1].code), "weather-rain");
        // 缺字段 → None。
        assert_eq!(parse_wttr(r#"{"weather":[{"date":"2026-11-29"}]}"#), None);
    }

    #[test]
    fn wwo_to_wmo_categories() {
        assert_eq!(wwo_to_wmo(113), 0);
        assert_eq!(wwo_to_wmo(116), 2);
        assert_eq!(wwo_to_wmo(122), 3);
        assert_eq!(wwo_to_wmo(248), 45);
        assert_eq!(wwo_to_wmo(386), 95);
        assert_eq!(wwo_to_wmo(338), 71);
        assert_eq!(wwo_to_wmo(302), 61);
    }

    #[test]
    fn parse_wgeo_response() {
        // 取自真实 wgeo.weather.com.cn/ip/ 响应（UTF-8）。
        let body = "var ip=\"39.144.46.238\";var id=\"101020100\";var addr=\"上海,上海,上海\";";
        let (code, city) = parse_wgeo(body).expect("parse wgeo");
        assert_eq!(code, "101020100");
        assert_eq!(city, "上海");
        // 缺 addr → 用代码当城市名。
        let (code, city) = parse_wgeo("var id=\"101210101\";").expect("parse wgeo");
        assert_eq!(code, "101210101");
        assert_eq!(city, "101210101");
        // 缺 id → None。
        assert_eq!(parse_wgeo("var ip=\"1.2.3.4\";"), None);
    }

    #[test]
    fn parse_weather_cn_fc() {
        // 取自真实 d1.weather_index 响应的 `var fc` 段（GBK 字节用
        // 占位符代替，所需字段 fa/fc/fd/fi 均为 ASCII）。
        let body = concat!(
            "var cityDZ={\"weatherinfo\":{\"city\":\"x\",\"fctime\":\"202611300800\"}};",
            "var fc ={\"f\":[",
            "{\"fa\":\"00\",\"fb\":\"00\",\"fc\":\"24\",\"fd\":\"10\",\"fi\":\"11/30\",\"fj\":\"今天\"},",
            "{\"fa\":\"00\",\"fb\":\"01\",\"fc\":\"23\",\"fd\":\"12\",\"fi\":\"12/1\",\"fj\":\"星期二\"},",
            "{\"fa\":\"01\",\"fb\":\"01\",\"fc\":\"23\",\"fd\":\"14\",\"fi\":\"12/2\",\"fj\":\"星期三\"},",
            "{\"fa\":\"04\",\"fb\":\"01\",\"fc\":\"21\",\"fd\":\"14\",\"fi\":\"12/3\",\"fj\":\"星期四\"},",
            "{\"fa\":\"14\",\"fb\":\"13\",\"fc\":\"23\",\"fd\":\"16\",\"fi\":\"12/4\",\"fj\":\"星期五\"}",
            "]};"
        );
        let days = parse_weather_cn(body, "2026-11-30").expect("parse weather cn");
        assert_eq!(days.len(), 5);
        assert_eq!(days[0].date, "2026-11-30");
        assert_eq!(days[0].code, 0); // fa 00 晴
        assert_eq!(days[0].tmax, 24);
        assert_eq!(days[0].tmin, 10);
        // fi 无补零："12/1" → 12-01。
        assert_eq!(days[1].date, "2026-12-01");
        assert_eq!(days[1].code, 0); // fa 00 晴
        // fa 04 雷阵雨 → WMO 95。
        assert_eq!(days[3].code, 95);
        // fa 14 小雪 → 雪。
        assert_eq!(days[4].code, 71);
        assert_eq!(weather_label_key(days[4].code), "weather-snow");
        // 空数组 → None。
        assert_eq!(parse_weather_cn("var fc ={\"f\":[]};", "2026-11-30"), None);
    }

    #[test]
    fn parse_weather_cn_year_wrap() {
        // 12 月末预报 1 月：年份顺延。
        let body = concat!(
            "var fc ={\"f\":[",
            "{\"fa\":\"00\",\"fb\":\"00\",\"fc\":\"8\",\"fd\":\"-2\",\"fi\":\"1/2\",\"fj\":\"今天\"}",
            "]};"
        );
        let days = parse_weather_cn(body, "2026-12-30").expect("parse weather cn");
        assert_eq!(days[0].date, "2027-01-02");
        // 负温解析。
        assert_eq!(days[0].tmin, -2);
    }

    #[test]
    fn cn_code_to_wmo_categories() {
        assert_eq!(cn_code_to_wmo(0), 0);
        assert_eq!(cn_code_to_wmo(1), 2);
        assert_eq!(cn_code_to_wmo(2), 3);
        assert_eq!(cn_code_to_wmo(4), 95);
        assert_eq!(cn_code_to_wmo(5), 95);
        assert_eq!(cn_code_to_wmo(6), 71);
        assert_eq!(cn_code_to_wmo(7), 61);
        assert_eq!(cn_code_to_wmo(12), 61);
        assert_eq!(cn_code_to_wmo(17), 71);
        assert_eq!(cn_code_to_wmo(18), 45);
        assert_eq!(cn_code_to_wmo(20), 45);
        assert_eq!(cn_code_to_wmo(53), 45);
        assert_eq!(cn_code_to_wmo(24), 61);
        // 未知码 → 多云兜底。
        assert_eq!(cn_code_to_wmo(99), 2);
    }

    /// 需要联网的手动验证：`cargo test fetch_online_integration -- --ignored --nocapture`。
    #[test]
    #[ignore]
    fn fetch_online_integration() {
        let c = fetch_weather_online("2026-11-30");
        println!("{c:?}");
        assert!(c.is_some());
        let c = c.expect("online fetch");
        assert_eq!(c.date, "2026-11-30");
        assert!(!c.city.is_empty());
        assert!((3..=5).contains(&c.days.len()));
        // 缓存往返。
        assert_eq!(parse_weather_cache(&weather_cache_json(&c)).unwrap(), c);
    }

    #[test]
    fn weather_cache_roundtrip() {
        let cache = WeatherCache {
            date: "2026-11-29".into(),
            city: "Hangzhou".into(),
            days: vec![
                WeatherDay {
                    date: "2026-11-29".into(),
                    code: 0,
                    tmin: -3,
                    tmax: 8,
                },
                WeatherDay {
                    date: "2026-11-30".into(),
                    code: 61,
                    tmin: 3,
                    tmax: 11,
                },
            ],
        };
        let json = weather_cache_json(&cache);
        assert_eq!(parse_weather_cache(&json), Some(cache));
        // 引号转义往返。
        let quoted = WeatherCache {
            date: "2026-11-29".into(),
            city: "Xi'an".into(),
            days: vec![WeatherDay {
                date: "2026-11-29".into(),
                code: 3,
                tmin: 1,
                tmax: 9,
            }],
        };
        assert_eq!(
            parse_weather_cache(&weather_cache_json(&quoted)),
            Some(quoted)
        );
        // 损坏输入 → None。
        assert!(parse_weather_cache("{\"cache_date\":").is_none());
        assert_eq!(
            parse_weather_cache("{\"cache_date\":\"2026-11-29\",\"city\":\"x\",\"days\":[]}"),
            None
        );
    }

    #[test]
    fn json_extractors() {
        // 轻量浅层 JSON 解析器的基础用例（天气各源共用）。
        let geo = r#"{"ip":"1.2.3.4","success":true,"latitude":30.294,"city":"Hangzhou","flag": {"x":1}}"#;
        assert_eq!(json_get_number(geo, "latitude"), Some(30.294));
        assert_eq!(json_get_string(geo, "city"), Some("Hangzhou".into()));
        // 嵌套对象里的同名键不干扰；缺键 → None。
        assert_eq!(json_get_number(r#"{"daily":{}}"#, "time"), None);
        assert_eq!(json_get_string(geo, "missing"), None);
    }
}
