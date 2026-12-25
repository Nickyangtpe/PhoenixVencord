//! Shared multi-language localization for PhoenixVencord.
//!
//! Priority:
//! 1. Manual override (from `Config::language`, e.g. `"zh-TW"`, `"ja"`, or `"auto"` / `None`).
//! 2. Discord's active UI locale (`user_settings.locale` from Gateway `READY` /
//!    `USER_SETTINGS_UPDATE` / `PATCH /users/@me/settings` or `x-discord-locale`).
//! 3. Windows system UI language (`GetUserDefaultUILanguage()`).

use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Lang {
    En = 0,
    ZhTw = 1,
    ZhCn = 2,
    Ja = 3,
    Ko = 4,
    De = 5,
    Fr = 6,
    Es = 7,
    PtBr = 8,
    Ru = 9,
}

static DISCORD_LOCALE: AtomicU8 = AtomicU8::new(255);
static MANUAL_OVERRIDE: AtomicU8 = AtomicU8::new(255);

impl Lang {
    pub const ALL: [Self; 10] = [
        Self::En,
        Self::ZhTw,
        Self::ZhCn,
        Self::Ja,
        Self::Ko,
        Self::De,
        Self::Fr,
        Self::Es,
        Self::PtBr,
        Self::Ru,
    ];

    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::En),
            1 => Some(Self::ZhTw),
            2 => Some(Self::ZhCn),
            3 => Some(Self::Ja),
            4 => Some(Self::Ko),
            5 => Some(Self::De),
            6 => Some(Self::Fr),
            7 => Some(Self::Es),
            8 => Some(Self::PtBr),
            9 => Some(Self::Ru),
            _ => None,
        }
    }

    pub fn from_locale_str(locale: &str) -> Option<Self> {
        let norm = locale.trim().replace('_', "-").to_ascii_lowercase();
        if norm.is_empty() || norm == "auto" {
            return None;
        }
        if norm == "zh-tw" || norm == "zh-hk" || norm == "zh-mo" || norm == "zh-hant" {
            return Some(Self::ZhTw);
        }
        if norm == "zh-cn" || norm == "zh-sg" || norm == "zh-hans" || norm == "zh" {
            return Some(Self::ZhCn);
        }
        let primary = norm.split('-').next().unwrap_or("");
        match primary {
            "en" => Some(Self::En),
            "ja" => Some(Self::Ja),
            "ko" => Some(Self::Ko),
            "de" => Some(Self::De),
            "fr" => Some(Self::Fr),
            "es" => Some(Self::Es),
            "pt" => Some(Self::PtBr),
            "ru" => Some(Self::Ru),
            _ => None,
        }
    }

    pub fn detect_os() -> Self {
        #[cfg(windows)]
        {
            #[link(name = "kernel32")]
            unsafe extern "system" {
                fn GetUserDefaultUILanguage() -> u16;
            }
            let lang_id = unsafe { GetUserDefaultUILanguage() };
            return Self::from_lang_id(lang_id);
        }
        #[cfg(not(windows))]
        {
            Self::En
        }
    }

    pub fn from_lang_id(lang_id: u16) -> Self {
        let primary = lang_id & 0x03FF;
        let sub = (lang_id >> 10) & 0x003F;
        match primary {
            0x04 => match sub {
                0x02 | 0x04 => Self::ZhCn,
                _ => Self::ZhTw,
            },
            0x11 => Self::Ja,
            0x12 => Self::Ko,
            0x07 => Self::De,
            0x0C => Self::Fr,
            0x0A => Self::Es,
            0x16 => Self::PtBr,
            0x19 => Self::Ru,
            _ => Self::En,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::ZhTw => "zh-TW",
            Self::ZhCn => "zh-CN",
            Self::Ja => "ja",
            Self::Ko => "ko",
            Self::De => "de",
            Self::Fr => "fr",
            Self::Es => "es",
            Self::PtBr => "pt-BR",
            Self::Ru => "ru",
        }
    }

    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&l| l == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::En => "EN",
            Self::ZhTw => "\u{7e41}\u{4e2d}",
            Self::ZhCn => "\u{7b80}\u{4e2d}",
            Self::Ja => "JP",
            Self::Ko => "KR",
            Self::De => "DE",
            Self::Fr => "FR",
            Self::Es => "ES",
            Self::PtBr => "PT",
            Self::Ru => "RU",
        }
    }

    pub fn native_name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::ZhTw => "\u{7e41}\u{9ad4}\u{4e2d}\u{6587}",
            Self::ZhCn => "\u{7b80}\u{4f53}\u{4e2d}\u{6587}",
            Self::Ja => "\u{65e5}\u{672c}\u{8a9e}",
            Self::Ko => "\u{d55c}\u{ad6d}\u{c5b4}",
            Self::De => "Deutsch",
            Self::Fr => "Fran\u{00e7}ais",
            Self::Es => "Espa\u{00f1}ol",
            Self::PtBr => "Portugu\u{00ea}s (BR)",
            Self::Ru => "\u{0420}\u{0443}\u{0441}\u{0441}\u{043a}\u{0438}\u{0439}",
        }
    }
}

/// Update the detected Discord UI locale (e.g. `"zh-TW"`, `"ja"`, `"en-US"`).
pub fn set_discord_locale(locale: &str) {
    if let Some(lang) = Lang::from_locale_str(locale) {
        DISCORD_LOCALE.store(lang as u8, Ordering::Relaxed);
    }
}

/// Update manual language override (`None` or `"auto"` clears override).
pub fn set_manual_language(locale: Option<&str>) {
    let val = locale
        .and_then(Lang::from_locale_str)
        .map(|l| l as u8)
        .unwrap_or(255);
    MANUAL_OVERRIDE.store(val, Ordering::Relaxed);
}

/// Active language: manual override > Discord locale > OS UI language.
pub fn current_lang() -> Lang {
    if let Some(l) = Lang::from_u8(MANUAL_OVERRIDE.load(Ordering::Relaxed)) {
        return l;
    }
    if let Some(l) = Lang::from_u8(DISCORD_LOCALE.load(Ordering::Relaxed)) {
        return l;
    }
    Lang::detect_os()
}

/// Active Discord-detected language if known.
pub fn detected_discord_lang() -> Option<Lang> {
    Lang::from_u8(DISCORD_LOCALE.load(Ordering::Relaxed))
}

macro_rules! tr_core {
    (
        en: $en:expr,
        zh_tw: $tw:expr,
        zh_cn: $cn:expr,
        ja: $ja:expr,
        ko: $ko:expr,
        de: $de:expr,
        fr: $fr:expr,
        es: $es:expr,
        pt_br: $pt:expr,
        ru: $ru:expr $(,)?
    ) => {
        match current_lang() {
            Lang::En => $en,
            Lang::ZhTw => $tw,
            Lang::ZhCn => $cn,
            Lang::Ja => $ja,
            Lang::Ko => $ko,
            Lang::De => $de,
            Lang::Fr => $fr,
            Lang::Es => $es,
            Lang::PtBr => $pt,
            Lang::Ru => $ru,
        }
    };
}

pub fn tr_crash_no_log() -> &'static str {
    tr_core!(
        en: "(none)",
        zh_tw: "（無）",
        zh_cn: "（无）",
        ja: "（なし）",
        ko: "(없음)",
        de: "(keine)",
        fr: "(aucun)",
        es: "(ninguno)",
        pt_br: "(nenhum)",
        ru: "(нет)",
    )
}

pub fn tr_crash_window_title() -> &'static str {
    tr_core!(
        en: "Discord Phoenix Crash Reporter",
        zh_tw: "Discord Phoenix 當機回報器",
        zh_cn: "Discord Phoenix 崩溃报告器",
        ja: "Discord Phoenix クラッシュレポーター",
        ko: "Discord Phoenix 충돌 보고서",
        de: "Discord Phoenix Absturzbericht",
        fr: "Rapport de crash Discord Phoenix",
        es: "Informe de fallos de Discord Phoenix",
        pt_br: "Relatório de falhas do Discord Phoenix",
        ru: "Отчёт о сбое Discord Phoenix",
    )
}

pub fn tr_crash_heading() -> &'static str {
    tr_core!(
        en: "Well, this is awkward.",
        zh_tw: "呃，這下有點尷尬。",
        zh_cn: "呃，这有点尴尬。",
        ja: "おっと、これは困りました。",
        ko: "이런, 곤란하네요.",
        de: "Na, das ist jetzt unangenehm.",
        fr: "Eh bien, c'est embarrassant.",
        es: "Bueno, esto es incómodo.",
        pt_br: "Bem, isso é constrangedor.",
        ru: "Что ж, неловко вышло.",
    )
}

pub fn tr_crash_restart() -> &'static str {
    tr_core!(
        en: "Restart",
        zh_tw: "重新啟動",
        zh_cn: "重新启动",
        ja: "再起動",
        ko: "다시 시작",
        de: "Neu starten",
        fr: "Redémarrer",
        es: "Reiniciar",
        pt_br: "Reiniciar",
        ru: "Перезапустить",
    )
}

pub fn tr_crash_copy() -> &'static str {
    tr_core!(
        en: "Copy",
        zh_tw: "複製",
        zh_cn: "复制",
        ja: "コピー",
        ko: "복사",
        de: "Kopieren",
        fr: "Copier",
        es: "Copiar",
        pt_br: "Copiar",
        ru: "Копировать",
    )
}

pub fn tr_crash_copied() -> &'static str {
    tr_core!(
        en: "Copied!",
        zh_tw: "已複製！",
        zh_cn: "已复制！",
        ja: "コピーしました！",
        ko: "복사됨!",
        de: "Kopiert!",
        fr: "Copié !",
        es: "¡Copiado!",
        pt_br: "Copiado!",
        ru: "Скопировано!",
    )
}

pub fn tr_crash_ok() -> &'static str {
    tr_core!(
        en: "OK",
        zh_tw: "確定",
        zh_cn: "确定",
        ja: "OK",
        ko: "확인",
        de: "OK",
        fr: "OK",
        es: "Aceptar",
        pt_br: "OK",
        ru: "ОК",
    )
}

pub fn tr_crash_subtitle(code: u32, log_display: &str) -> String {
    match current_lang() {
        Lang::En => format!("Discord Phoenix crashed unexpectedly (0x{code:08X}).\r\nFull report saved to: {log_display}"),
        Lang::ZhTw => format!("Discord Phoenix 意外當機（0x{code:08X}）。\r\n完整報告已儲存至：{log_display}"),
        Lang::ZhCn => format!("Discord Phoenix 意外崩溃（0x{code:08X}）。\r\n完整报告已保存至：{log_display}"),
        Lang::Ja => format!("Discord Phoenix が予期せずクラッシュしました (0x{code:08X})。\r\n完全なレポートの保存先: {log_display}"),
        Lang::Ko => format!("Discord Phoenix가 예기치 않게 충돌했습니다 (0x{code:08X}).\r\n전체 보고서 저장 위치: {log_display}"),
        Lang::De => format!("Discord Phoenix ist unerwartet abgestürzt (0x{code:08X}).\r\nVollständiger Bericht gespeichert unter: {log_display}"),
        Lang::Fr => format!("Discord Phoenix a planté de manière inattendue (0x{code:08X}).\r\nRapport complet enregistré dans : {log_display}"),
        Lang::Es => format!("Discord Phoenix falló inesperadamente (0x{code:08X}).\r\nInforme completo guardado en: {log_display}"),
        Lang::PtBr => format!("O Discord Phoenix travou inesperadamente (0x{code:08X}).\r\nRelatório completo salvo em: {log_display}"),
        Lang::Ru => format!("Discord Phoenix неожиданно завершился с ошибкой (0x{code:08X}).\r\nПолный отчёт сохранён в: {log_display}"),
    }
}

pub fn tr_crash_report(
    code: u32,
    pid: u32,
    log_display: &str,
    snapshot: &str,
    log_tail: &str,
) -> String {
    let (crash_label, pid_label, log_label, summary_label, recent_label) = match current_lang() {
        Lang::En => ("Discord Phoenix crashed unexpectedly", "PID", "Log", "=== Crash Summary ===", "=== Recent Log ==="),
        Lang::ZhTw => ("Discord Phoenix 意外當機", "PID", "日誌", "=== 當機摘要 ===", "=== 最近日誌 ==="),
        Lang::ZhCn => ("Discord Phoenix 意外崩溃", "PID", "日志", "=== 崩溃摘要 ===", "=== 最近日志 ==="),
        Lang::Ja => ("Discord Phoenix が予期せずクラッシュしました", "PID", "ログ", "=== クラッシュ概要 ===", "=== 最近のログ ==="),
        Lang::Ko => ("Discord Phoenix가 예기치 않게 충돌했습니다", "PID", "로그", "=== 충돌 요약 ===", "=== 최근 로그 ==="),
        Lang::De => ("Discord Phoenix ist unerwartet abgestürzt", "PID", "Protokoll", "=== Absturzübersicht ===", "=== Letztes Protokoll ==="),
        Lang::Fr => ("Discord Phoenix a planté de manière inattendue", "PID", "Journal", "=== Résumé du crash ===", "=== Journal récent ==="),
        Lang::Es => ("Discord Phoenix falló inesperadamente", "PID", "Registro", "=== Resumen del fallo ===", "=== Registro reciente ==="),
        Lang::PtBr => ("O Discord Phoenix travou inesperadamente", "PID", "Log", "=== Resumo da falha ===", "=== Log recente ==="),
        Lang::Ru => ("Discord Phoenix неожиданно завершился с ошибкой", "PID", "Журнал", "=== Сводка сбоя ===", "=== Последние записи журнала ==="),
    };
    format!(
        "{crash_label} (0x{code:08X})\r\n{pid_label}: {pid}\r\n{log_label}: {log_display}\r\n\r\n{summary_label}\r\n{snapshot}\r\n\r\n{recent_label}\r\n{log_tail}"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_discord_locales_and_respects_priority() {
        assert_eq!(Lang::from_locale_str("zh-TW"), Some(Lang::ZhTw));
        assert_eq!(Lang::from_locale_str("zh-CN"), Some(Lang::ZhCn));
        assert_eq!(Lang::from_locale_str("en-US"), Some(Lang::En));
        assert_eq!(Lang::from_locale_str("ja"), Some(Lang::Ja));
        assert_eq!(Lang::from_locale_str("pt-BR"), Some(Lang::PtBr));
        assert_eq!(Lang::from_locale_str("auto"), None);

        set_manual_language(None);
        set_discord_locale("ja");
        assert_eq!(current_lang(), Lang::Ja);
        set_manual_language(Some("zh-TW"));
        assert_eq!(current_lang(), Lang::ZhTw);
        set_manual_language(None);
    }
}
