//! Localized UI strings for PhoenixVencord embedded GPUI settings and plugins.
//!
//! Uses `pv_core::current_lang()` (priority: manual override > Discord UI locale > OS UI language).

use pv_core::Lang;

macro_rules! tr_lang {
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
        match pv_core::current_lang() {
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

macro_rules! tr_fmt {
    (
        en: $en:literal,
        zh_tw: $tw:literal,
        zh_cn: $cn:literal,
        ja: $ja:literal,
        ko: $ko:literal,
        de: $de:literal,
        fr: $fr:literal,
        es: $es:literal,
        pt_br: $pt:literal,
        ru: $ru:literal
        $(, $($args:tt)*)?
    ) => {
        match pv_core::current_lang() {
            Lang::En => format!($en $(, $($args)*)?),
            Lang::ZhTw => format!($tw $(, $($args)*)?),
            Lang::ZhCn => format!($cn $(, $($args)*)?),
            Lang::Ja => format!($ja $(, $($args)*)?),
            Lang::Ko => format!($ko $(, $($args)*)?),
            Lang::De => format!($de $(, $($args)*)?),
            Lang::Fr => format!($fr $(, $($args)*)?),
            Lang::Es => format!($es $(, $($args)*)?),
            Lang::PtBr => format!($pt $(, $($args)*)?),
            Lang::Ru => format!($ru $(, $($args)*)?),
        }
    };
}

pub fn tr_vencord_settings_heading() -> &'static str {
    tr_lang!(
        en: "Vencord Settings",
        zh_tw: "Vencord \u{8a2d}\u{5b9a}",
        zh_cn: "Vencord \u{8bbe}\u{7f6e}",
        ja: "Vencord \u{8a2d}\u{5b9a}",
        ko: "Vencord \u{c124}\u{c815}",
        de: "Vencord-Einstellungen",
        fr: "Param\u{00e8}tres Vencord",
        es: "Ajustes de Vencord",
        pt_br: "Configura\u{00e7}\u{00f5}es Vencord",
        ru: "\u{041d}\u{0430}\u{0441}\u{0442}\u{0440}\u{043e}\u{0439}\u{043a}\u{0438} Vencord",
    )
}

pub fn tr_page_label(page_number: u8) -> &'static str {
    let lang = pv_core::current_lang();
    match (lang, page_number) {
        (Lang::ZhTw, 2) => "\u{63d2}\u{4ef6}",
        (Lang::ZhTw, 3) => "\u{4e3b}\u{984c}",
        (Lang::ZhTw, 4) => "\u{66f4}\u{65b0}\u{5668}",
        (Lang::ZhTw, 5) => "\u{96f2}\u{7aef}\u{540c}\u{6b65}",
        (Lang::ZhTw, 6) => "\u{5099}\u{4efd}\u{8207}\u{9084}\u{539f}",
        (Lang::ZhTw, 7) => "\u{4fee}\u{88dc}\u{52a9}\u{624b}",
        (Lang::ZhTw, 9) => "\u{65e5}\u{8a8c}",

        (Lang::ZhCn, 2) => "\u{63d2}\u{4ef6}",
        (Lang::ZhCn, 3) => "\u{4e3b}\u{9898}",
        (Lang::ZhCn, 4) => "\u{66f4}\u{65b0}\u{5668}",
        (Lang::ZhCn, 5) => "\u{4e91}\u{540c}\u{6b65}",
        (Lang::ZhCn, 6) => "\u{5907}\u{4efd}\u{4e0e}\u{8fd8}\u{539f}",
        (Lang::ZhCn, 7) => "\u{4fee}\u{8865}\u{52a9}\u{624b}",
        (Lang::ZhCn, 9) => "\u{65e5}\u{5fd7}",

        (Lang::Ja, 2) => "\u{30d7}\u{30e9}\u{30b0}\u{30a4}\u{30f3}",
        (Lang::Ja, 3) => "\u{30c6}\u{30fc}\u{30de}",
        (Lang::Ja, 4) => "\u{30a2}\u{30c3}\u{30d7}\u{30c7}\u{30fc}\u{30bf}",
        (Lang::Ja, 5) => "\u{30af}\u{30e9}\u{30a6}\u{30c9}",
        (Lang::Ja, 6) => "\u{30d0}\u{30c3}\u{30af}\u{30a2}\u{30c3}\u{30d7}\u{3068}\u{5fa9}\u{5143}",
        (Lang::Ja, 9) => "\u{30ed}\u{30b0}",

        (Lang::Ko, 2) => "\u{d50c}\u{b7ec}\u{adf8}\u{c778}",
        (Lang::Ko, 3) => "\u{d14c}\u{b9c8}",
        (Lang::Ko, 4) => "\u{c5c5}\u{b370}\u{c774}\u{d130}",
        (Lang::Ko, 5) => "\u{d074}\u{b77c}\u{c6b0}\u{b4dc}",
        (Lang::Ko, 6) => "\u{bc31}\u{c5c5} \u{bc0f} \u{bcf5}\u{c6d0}",
        (Lang::Ko, 9) => "\u{b85c}\u{adf8}",

        (Lang::De, 2) => "Plugins",
        (Lang::De, 3) => "Themen",
        (Lang::De, 6) => "Sicherung & Wiederherstellung",
        (Lang::De, 9) => "Protokolle",

        (Lang::Fr, 2) => "Extensions",
        (Lang::Fr, 3) => "Th\u{00e8}mes",
        (Lang::Fr, 6) => "Sauvegarde & Restauration",
        (Lang::Fr, 9) => "Journaux",

        (Lang::Es, 2) => "Complementos",
        (Lang::Es, 3) => "Temas",
        (Lang::Es, 6) => "Copia y restauraci\u{00f3}n",
        (Lang::Es, 9) => "Registros",

        (Lang::PtBr, 2) => "Plugins",
        (Lang::PtBr, 3) => "Temas",
        (Lang::PtBr, 6) => "Backup e Restaura\u{00e7}\u{00e3}o",
        (Lang::PtBr, 9) => "Registros",

        (Lang::Ru, 2) => "\u{041f}\u{043b}\u{0430}\u{0433}\u{0438}\u{043d}\u{044b}",
        (Lang::Ru, 3) => "\u{0422}\u{0435}\u{043c}\u{044b}",
        (Lang::Ru, 4) => "\u{041e}\u{0431}\u{043d}\u{043e}\u{0432}\u{043b}\u{0435}\u{043d}\u{0438}\u{044f}",
        (Lang::Ru, 5) => "\u{041e}\u{0431}\u{043b}\u{0430}\u{043a}\u{043e}",
        (Lang::Ru, 6) => "\u{0420}\u{0435}\u{0437}\u{0435}\u{0440}\u{0432}. \u{043a}\u{043e}\u{043f}\u{0438}\u{044f}",
        (Lang::Ru, 9) => "\u{041b}\u{043e}\u{0433}\u{0438}",

        (_, 1) => "Vencord",
        (_, 2) => "Plugins",
        (_, 3) => crate::embedded::i18n::tr_theme_subtab_base(),
        (_, 4) => "Updater",
        (_, 5) => "Cloud",
        (_, 6) => "Backup & Restore",
        (_, 7) => "Patch Helper",
        (_, 8) => "MCP",
        (_, 9) => "Logging",
        (_, 11) => crate::embedded::i18n::tr_theme_subtab_studio(),
        (_, 12) => crate::embedded::i18n::tr_theme_subtab_quickcss(),
        _ => "Vencord",
    }
}

pub fn tr_language_title() -> &'static str {
    match pv_core::current_lang() {
        Lang::ZhTw => "\u{4ecb}\u{9762}\u{8a9e}\u{8a00}",
        Lang::ZhCn => "\u{754c}\u{9762}\u{8bed}\u{8a00}",
        Lang::Ja => "\u{8868}\u{793a}\u{8a00}\u{8a9e}",
        Lang::Ko => "\u{d45c}\u{c2dc} \u{c5b8}\u{c5b4}",
        Lang::De => "Sprache",
        Lang::Fr => "Langue",
        Lang::Es => "Idioma",
        Lang::PtBr => "Idioma",
        Lang::Ru => "\u{042f}\u{0437}\u{044b}\u{043a}",
        Lang::En => "Language",
    }
}

pub fn tr_language_desc() -> &'static str {
    match pv_core::current_lang() {
        Lang::ZhTw => "\u{81ea}\u{52d5}\u{6a21}\u{5f0f}\u{512a}\u{5148}\u{8ddf}\u{96a8} Discord \u{8a9e}\u{8a00}\u{ff0c}\u{5176}\u{6b21}\u{4f9d} Windows \u{7cfb}\u{7d71}\u{8a9e}\u{8a00}\u{3002}",
        Lang::ZhCn => "\u{81ea}\u{52a8}\u{6a21}\u{5f0f}\u{4f18}\u{5148}\u{8ddf}\u{968f} Discord \u{8bed}\u{8a00}\u{ff0c}\u{5176}\u{6b21}\u{4f9d} Windows \u{7cfb}\u{7edf}\u{8bed}\u{8a00}\u{3002}",
        Lang::Ja => "\u{81ea}\u{52d5}\u{30e2}\u{30fc}\u{30c9}\u{3067}\u{306f} Discord \u{306e}\u{8a00}\u{8a9e}\u{3092}\u{512a}\u{5148}\u{3057}\u{3001}\u{6b21}\u{306b} Windows \u{8a00}\u{8a9e}\u{3092}\u{4f7f}\u{7528}\u{3057}\u{307e}\u{3059}\u{3002}",
        Lang::Ko => "\u{c790}\u{b3d9} \u{baa8}\u{b4dc}\u{b294} Discord \u{c5b8}\u{c5b4}\u{b97c} \u{c6b0}\u{c120}\u{d558}\u{ace0} \u{b2e4}\u{c74c}\u{c73c}\u{b85c} Windows \u{c5b8}\u{c5b4}\u{b97c} \u{b530}\u{b985}\u{b2c8}\u{b2e4}.",
        Lang::De => "Automatisch folgt zuerst der Discord-Sprache, dann Windows.",
        Lang::Fr => "Automatique suit d'abord la langue Discord, puis Windows.",
        Lang::Es => "Autom\u{00e1}tico sigue primero el idioma de Discord y luego Windows.",
        Lang::PtBr => "Autom\u{00e1}tico segue primeiro o idioma do Discord e depois o Windows.",
        Lang::Ru => "\u{0410}\u{0432}\u{0442}\u{043e} \u{0441}\u{043d}\u{0430}\u{0447}\u{0430}\u{043b}\u{0430} \u{0431}\u{0435}\u{0440}\u{0451}\u{0442} \u{044f}\u{0437}\u{044b}\u{043a} Discord, \u{0437}\u{0430}\u{0442}\u{0435}\u{043c} Windows.",
        Lang::En => "Auto follows Discord's language first, then Windows UI language.",
    }
}

pub fn tr_auto_label() -> &'static str {
    match pv_core::current_lang() {
        Lang::ZhTw => "\u{81ea}\u{52d5}",
        Lang::ZhCn => "\u{81ea}\u{52a8}",
        Lang::Ja => "\u{81ea}\u{52d5}",
        Lang::Ko => "\u{c790}\u{b3d9}",
        Lang::De => "Auto",
        Lang::Fr => "Auto",
        Lang::Es => "Auto",
        Lang::PtBr => "Auto",
        Lang::Ru => "\u{0410}\u{0432}\u{0442}\u{043e}",
        Lang::En => "Auto",
    }
}

pub fn tr_settings_heading() -> &'static str {
    match pv_core::current_lang() {
        Lang::ZhTw => "\u{8a2d}\u{5b9a}",
        Lang::ZhCn => "\u{8bbe}\u{7f6e}",
        Lang::Ja => "\u{8a2d}\u{5b9a}",
        Lang::Ko => "\u{c124}\u{c815}",
        Lang::De => "Einstellungen",
        Lang::Fr => "Param\u{00e8}tres",
        Lang::Es => "Ajustes",
        Lang::PtBr => "Configura\u{00e7}\u{00f5}es",
        Lang::Ru => "\u{041d}\u{0430}\u{0441}\u{0442}\u{0440}\u{043e}\u{0439}\u{043a}\u{0438}",
        Lang::En => "Settings",
    }
}

pub fn tr_quick_actions() -> &'static str {
    match pv_core::current_lang() {
        Lang::ZhTw => "\u{5feb}\u{901f}\u{52d5}\u{4f5c}",
        Lang::ZhCn => "\u{5feb}\u{6377}\u{64cd}\u{4f5c}",
        Lang::Ja => "\u{30af}\u{30a4}\u{30c3}\u{30af}\u{30a2}\u{30af}\u{30b7}\u{30e7}\u{30f3}",
        Lang::Ko => "\u{be60}\u{b978} \u{c791}\u{c5c5}",
        Lang::De => "Schnellaktionen",
        Lang::Fr => "Actions rapides",
        Lang::Es => "Acciones r\u{00e1}pidas",
        Lang::PtBr => "A\u{00e7}\u{00f5}es r\u{00e1}pidas",
        Lang::Ru => "\u{0411}\u{044b}\u{0441}\u{0442}\u{0440}\u{044b}\u{0435} \u{0434}\u{0435}\u{0439}\u{0441}\u{0442}\u{0432}\u{0438}\u{044f}",
        Lang::En => "Quick Actions",
    }
}

pub fn tr_notifications() -> &'static str {
    match pv_core::current_lang() {
        Lang::ZhTw => "\u{901a}\u{77e5}",
        Lang::ZhCn => "\u{901a}\u{77e5}",
        Lang::Ja => "\u{901a}\u{77e5}",
        Lang::Ko => "\u{c54c}\u{b9bc}",
        Lang::De => "Benachrichtigungen",
        Lang::Fr => "Notifications",
        Lang::Es => "Notificaciones",
        Lang::PtBr => "Notifica\u{00e7}\u{00f5}es",
        Lang::Ru => "\u{0423}\u{0432}\u{0435}\u{0434}\u{043e}\u{043c}\u{043b}\u{0435}\u{043d}\u{0438}\u{044f}",
        Lang::En => "Notifications",
    }
}

pub fn tr_notif_settings() -> &'static str {
    match pv_core::current_lang() {
        Lang::ZhTw => "\u{901a}\u{77e5}\u{8a2d}\u{5b9a}",
        Lang::ZhCn => "\u{901a}\u{77e5}\u{8bbe}\u{7f6e}",
        Lang::Ja => "\u{901a}\u{77e5}\u{8a2d}\u{5b9a}",
        Lang::Ko => "\u{c54c}\u{b9bc} \u{c124}\u{c815}",
        Lang::De => "Benachrichtigungseinstellungen",
        Lang::Fr => "Param\u{00e8}tres des notifications",
        Lang::Es => "Ajustes de notificaciones",
        Lang::PtBr => "Configura\u{00e7}\u{00f5}es de notifica\u{00e7}\u{00f5}es",
        Lang::Ru => "\u{041d}\u{0430}\u{0441}\u{0442}\u{0440}\u{043e}\u{0439}\u{043a}\u{0438} \u{0443}\u{0432}\u{0435}\u{0434}\u{043e}\u{043c}\u{043b}\u{0435}\u{043d}\u{0438}\u{0439}",
        Lang::En => "Notification Settings",
    }
}

pub fn tr_notif_log() -> &'static str {
    match pv_core::current_lang() {
        Lang::ZhTw => "\u{6aa2}\u{8996}\u{901a}\u{77e5}\u{7d00}\u{9304}",
        Lang::ZhCn => "\u{67e5}\u{770b}\u{901a}\u{77e5}\u{65e5}\u{5fd7}",
        Lang::Ja => "\u{901a}\u{77e5}\u{30ed}\u{30b0}\u{3092}\u{8868}\u{793a}",
        Lang::Ko => "\u{c54c}\u{b9bc} \u{b85c}\u{adf8} \u{bcf4}\u{ae30}",
        Lang::De => "Benachrichtigungsprotokoll",
        Lang::Fr => "Journal des notifications",
        Lang::Es => "Registro de notificaciones",
        Lang::PtBr => "Registro de notifica\u{00e7}\u{00f5}es",
        Lang::Ru => "\u{0416}\u{0443}\u{0440}\u{043d}\u{0430}\u{043b} \u{0443}\u{0432}\u{0435}\u{0434}\u{043e}\u{043c}\u{043b}\u{0435}\u{043d}\u{0438}\u{0439}",
        Lang::En => "View Notification Log",
    }
}

pub fn tr_restart() -> &'static str {
    match pv_core::current_lang() {
        Lang::ZhTw => "\u{91cd}\u{65b0}\u{555f}\u{52d5}",
        Lang::ZhCn => "\u{91cd}\u{65b0}\u{542f}\u{52a8}",
        Lang::Ja => "\u{518d}\u{8d77}\u{52d5}",
        Lang::Ko => "\u{c7ac}\u{c2dc}\u{c791}",
        Lang::De => "Neu starten",
        Lang::Fr => "Red\u{00e9}marrer",
        Lang::Es => "Reiniciar",
        Lang::PtBr => "Reiniciar",
        Lang::Ru => "\u{041f}\u{0435}\u{0440}\u{0435}\u{0437}\u{0430}\u{043f}\u{0443}\u{0441}\u{0442}\u{0438}\u{0442}\u{044c}",
        Lang::En => "Restart",
    }
}

pub fn tr_restart_required() -> &'static str {
    match pv_core::current_lang() {
        Lang::ZhTw => "\u{9700}\u{8981}\u{91cd}\u{65b0}\u{555f}\u{52d5}\u{ff01}",
        Lang::ZhCn => "\u{9700}\u{8981}\u{91cd}\u{65b0}\u{542f}\u{52a8}\u{ff01}",
        Lang::Ja => "\u{518d}\u{8d77}\u{52d5}\u{304c}\u{5fc5}\u{8981}\u{3067}\u{3059}\u{ff01}",
        Lang::Ko => "\u{c7ac}\u{c2dc}\u{c791}\u{c774} \u{d544}\u{c694}\u{d569}\u{b2c8}\u{b2e4}!",
        Lang::De => "Neustart erforderlich!",
        Lang::Fr => "Red\u{00e9}marrage requis !",
        Lang::Es => "\u{00a1}Reinicio necesario!",
        Lang::PtBr => "Rein\u{00ed}cio necess\u{00e1}rio!",
        Lang::Ru => "\u{0422}\u{0440}\u{0435}\u{0431}\u{0443}\u{0435}\u{0442}\u{0441}\u{044f} \u{043f}\u{0435}\u{0440}\u{0435}\u{0437}\u{0430}\u{043f}\u{0443}\u{0441}\u{043a}!",
        Lang::En => "Restart required!",
    }
}

pub fn tr_restart_required_desc() -> &'static str {
    match pv_core::current_lang() {
        Lang::ZhTw => "\u{7acb}\u{5373}\u{91cd}\u{65b0}\u{555f}\u{52d5}\u{4ee5}\u{5957}\u{7528}\u{65b0}\u{63d2}\u{4ef6}\u{8207}\u{8a2d}\u{5b9a}",
        Lang::ZhCn => "\u{7acb}\u{5373}\u{91cd}\u{65b0}\u{542f}\u{52a8}\u{4ee5}\u{5e94}\u{7528}\u{65b0}\u{63d2}\u{4ef6}\u{548c}\u{8bbe}\u{7f6e}",
        Lang::Ja => "\u{65b0}\u{3057}\u{3044}\u{30d7}\u{30e9}\u{30b0}\u{30a4}\u{30f3}\u{3068}\u{8a2d}\u{5b9a}\u{3092}\u{9069}\u{7528}\u{3059}\u{308b}\u{306b}\u{306f}\u{4eca}\u{3059}\u{3050}\u{518d}\u{8d77}\u{52d5}\u{3057}\u{3066}\u{304f}\u{3060}\u{3055}\u{3044}",
        Lang::Ko => "\u{c0c8} \u{d50c}\u{b7ec}\u{adf8}\u{c778}\u{acfc} \u{c124}\u{c815}\u{c744} \u{c801}\u{c6a9}\u{d558}\u{b824}\u{ba74} \u{c9c0}\u{ae08} \u{c7ac}\u{c2dc}\u{c791}\u{d558}\u{c138}\u{c694}",
        Lang::De => "Jetzt neu starten, um neue Plugins und Einstellungen anzuwenden",
        Lang::Fr => "Red\u{00e9}marrez maintenant pour appliquer les extensions et param\u{00e8}tres",
        Lang::Es => "Reinicia ahora para aplicar los complementos y ajustes",
        Lang::PtBr => "Reinicie agora para aplicar novos plugins e configura\u{00e7}\u{00f5}es",
        Lang::Ru => "\u{041f}\u{0435}\u{0440}\u{0435}\u{0437}\u{0430}\u{043f}\u{0443}\u{0441}\u{0442}\u{0438}\u{0442}\u{0435} \u{0434}\u{043b}\u{044f} \u{043f}\u{0440}\u{0438}\u{043c}\u{0435}\u{043d}\u{0435}\u{043d}\u{0438}\u{044f} \u{043f}\u{043b}\u{0430}\u{0433}\u{0438}\u{043d}\u{043e}\u{0432} \u{0438} \u{043d}\u{0430}\u{0441}\u{0442}\u{0440}\u{043e}\u{0435}\u{043a}",
        Lang::En => "Restart now to apply new plugins and their settings",
    }
}

pub fn tr_plugin_management() -> &'static str {
    match pv_core::current_lang() {
        Lang::ZhTw => "\u{63d2}\u{4ef6}\u{7ba1}\u{7406}",
        Lang::ZhCn => "\u{63d2}\u{4ef6}\u{7ba1}\u{7406}",
        Lang::Ja => "\u{30d7}\u{30e9}\u{30b0}\u{30a4}\u{30f3}\u{7ba1}\u{7406}",
        Lang::Ko => "\u{d50c}\u{b7ec}\u{adf8}\u{c778} \u{ad00}\u{b9ac}",
        Lang::De => "Plugin-Verwaltung",
        Lang::Fr => "Gestion des extensions",
        Lang::Es => "Gesti\u{00f3}n de complementos",
        Lang::PtBr => "Gerenciamento de Plugins",
        Lang::Ru => "\u{0423}\u{043f}\u{0440}\u{0430}\u{0432}\u{043b}\u{0435}\u{043d}\u{0438}\u{0435} \u{043f}\u{043b}\u{0430}\u{0433}\u{0438}\u{043d}\u{0430}\u{043c}\u{0438}",
        Lang::En => "Plugin Management",
    }
}

pub fn tr_plugin_mgmt_tip1() -> &'static str {
    match pv_core::current_lang() {
        Lang::ZhTw => "\u{9ede}\u{64ca}\u{9f52}\u{8f2a}\u{6216}\u{8cc7}\u{8a0a}\u{5716}\u{793a}\u{53ef}\u{67e5}\u{770b}\u{63d2}\u{4ef6}\u{8a73}\u{7d30}\u{8cc7}\u{8a0a}",
        Lang::ZhCn => "\u{70b9}\u{51fb}\u{9f7f}\u{8f6e}\u{6216}\u{4fe1}\u{606f}\u{56fe}\u{6807}\u{53ef}\u{67e5}\u{770b}\u{63d2}\u{4ef6}\u{8be6}\u{7ec6}\u{4fe1}\u{606f}",
        Lang::Ja => "\u{6b6f}\u{8eca}\u{307e}\u{305f}\u{306f}\u{60c5}\u{5831}\u{30a2}\u{30a4}\u{30b3}\u{30f3}\u{3092}\u{62bc}\u{3059}\u{3068}\u{30d7}\u{30e9}\u{30b0}\u{30a4}\u{30f3}\u{306e}\u{8a73}\u{7d30}\u{3092}\u{8868}\u{793a}\u{3067}\u{304d}\u{307e}\u{3059}",
        Lang::Ko => "\u{d1b1}\u{b2c8}\u{bc14}\u{d034} \u{b610}\u{b294} \u{c815}\u{bcf4} \u{c544}\u{c774}\u{cf58}\u{c744} \u{b20c}\u{b7ec} \u{d50c}\u{b7ec}\u{adf8}\u{c778} \u{c815}\u{bcf4}\u{b97c} \u{d655}\u{c778}\u{d558}\u{c138}\u{c694}",
        Lang::De => "Klicke auf das Zahnrad- oder Infosymbol f\u{00fc}r mehr Details zu einem Plugin",
        Lang::Fr => "Cliquez sur l'engrenage ou l'ic\u{00f4}ne d'info pour plus de d\u{00e9}tails",
        Lang::Es => "Pulsa el engranaje o el icono de informaci\u{00f3}n para ver m\u{00e1}s detalles",
        Lang::PtBr => "Clique na engrenagem ou \u{00ed}cone de info para ver mais detalhes do plugin",
        Lang::Ru => "\u{041d}\u{0430}\u{0436}\u{043c}\u{0438}\u{0442}\u{0435} \u{043d}\u{0430} \u{0448}\u{0435}\u{0441}\u{0442}\u{0435}\u{0440}\u{0451}\u{043d}\u{043a}\u{0443} \u{0438}\u{043b}\u{0438} \u{0437}\u{043d}\u{0430}\u{0447}\u{043e}\u{043a} \u{0438}\u{043d}\u{0444}\u{043e}\u{0440}\u{043c}\u{0430}\u{0446}\u{0438}\u{0438} \u{0434}\u{043b}\u{044f} \u{043f}\u{043e}\u{0434}\u{0440}\u{043e}\u{0431}\u{043d}\u{043e}\u{0441}\u{0442}\u{0435}\u{0439}",
        Lang::En => "Press the cog wheel or info icon to get more info on a plugin",
    }
}

pub fn tr_plugin_mgmt_tip2() -> &'static str {
    match pv_core::current_lang() {
        Lang::ZhTw => "\u{5e36}\u{6709}\u{9f52}\u{8f2a}\u{5716}\u{793a}\u{7684}\u{63d2}\u{4ef6}\u{53ef}\u{81ea}\u{8a02}\u{8a2d}\u{5b9a}\u{ff01}",
        Lang::ZhCn => "\u{5e26}\u{6709}\u{9f7f}\u{8f6e}\u{56fe}\u{6807}\u{7684}\u{63d2}\u{4ef6}\u{53ef}\u{81ea}\u{5b9a}\u{4e49}\u{8bbe}\u{7f6e}\u{ff01}",
        Lang::Ja => "\u{6b6f}\u{8eca}\u{30a2}\u{30a4}\u{30b3}\u{30f3}\u{306e}\u{3042}\u{308b}\u{30d7}\u{30e9}\u{30b0}\u{30a4}\u{30f3}\u{306f}\u{8a2d}\u{5b9a}\u{3092}\u{5909}\u{66f4}\u{3067}\u{304d}\u{307e}\u{3059}\u{ff01}",
        Lang::Ko => "\u{d1b1}\u{b2c8}\u{bc14}\u{d034} \u{c544}\u{c774}\u{cf58}\u{c774} \u{c788}\u{b294} \u{d50c}\u{b7ec}\u{adf8}\u{c778}\u{c740} \u{c124}\u{c815}\u{c744} \u{c218}\u{c815}\u{d560} \u{c218} \u{c788}\u{c2b5}\u{b2c8}\u{b2e4}!",
        Lang::De => "Plugins mit Zahnradsymbol haben anpassbare Einstellungen!",
        Lang::Fr => "Les extensions avec un engrenage ont des param\u{00e8}tres modifiables !",
        Lang::Es => "\u{00a1}Los complementos con engranaje tienen ajustes modificables!",
        Lang::PtBr => "Plugins com engrenagem t\u{00ea}m configura\u{00e7}\u{00f5}es modific\u{00e1}veis!",
        Lang::Ru => "\u{041f}\u{043b}\u{0430}\u{0433}\u{0438}\u{043d}\u{044b} \u{0441} \u{0448}\u{0435}\u{0441}\u{0442}\u{0435}\u{0440}\u{0451}\u{043d}\u{043a}\u{043e}\u{0439} \u{0438}\u{043c}\u{0435}\u{044e}\u{0442} \u{043d}\u{0430}\u{0441}\u{0442}\u{0440}\u{043e}\u{0439}\u{043a}\u{0438}!",
        Lang::En => "Plugins with a cog wheel have settings you can modify!",
    }
}

pub fn tr_manage_ui_elements() -> &'static str {
    match pv_core::current_lang() {
        Lang::ZhTw => "\u{7ba1}\u{7406}\u{63d2}\u{4ef6} UI \u{5143}\u{7d20}",
        Lang::ZhCn => "\u{7ba1}\u{7406}\u{63d2}\u{4ef6} UI \u{5143}\u{7d20}",
        Lang::Ja => "\u{30d7}\u{30e9}\u{30b0}\u{30a4}\u{30f3} UI \u{8981}\u{7d20}\u{3092}\u{7ba1}\u{7406}",
        Lang::Ko => "\u{d50c}\u{b7ec}\u{adf8}\u{c778} UI \u{c694}\u{c18c} \u{ad00}\u{b9ac}",
        Lang::De => "Plugin-UI-Elemente verwalten",
        Lang::Fr => "G\u{00e9}rer les \u{00e9}l\u{00e9}ments UI",
        Lang::Es => "Gestionar elementos UI",
        Lang::PtBr => "Gerenciar elementos de UI",
        Lang::Ru => "\u{0423}\u{043f}\u{0440}\u{0430}\u{0432}\u{043b}\u{0435}\u{043d}\u{0438}\u{0435} \u{044d}\u{043b}\u{0435}\u{043c}\u{0435}\u{043d}\u{0442}\u{0430}\u{043c}\u{0438} UI",
        Lang::En => "Manage plugin UI elements",
    }
}

pub fn tr_manage_ui_elements_desc() -> &'static str {
    match pv_core::current_lang() {
        Lang::ZhTw => "\u{5141}\u{8a31}\u{96b1}\u{85cf}\u{4f60}\u{4e0d}\u{559c}\u{6b61}\u{7684}\u{6309}\u{9215}",
        Lang::ZhCn => "\u{5141}\u{8bb8}\u{9690}\u{85cf}\u{4f60}\u{4e0d}\u{559c}\u{6b22}\u{7684}\u{6309}\u{94ae}",
        Lang::Ja => "\u{4e0d}\u{8981}\u{306a}\u{30dc}\u{30bf}\u{30f3}\u{3092}\u{975e}\u{8868}\u{793a}\u{306b}\u{3067}\u{304d}\u{307e}\u{3059}",
        Lang::Ko => "\u{c6d0}\u{d558}\u{c9c0} \u{c54a}\u{b294} \u{bc84}\u{d2bc}\u{c744} \u{c228}\u{ae38} \u{c218} \u{c788}\u{c2b5}\u{b2c8}\u{b2e4}",
        Lang::De => "Blendet unerw\u{00fc}nschte Schaltfl\u{00e4}chen aus",
        Lang::Fr => "Permet de masquer les boutons ind\u{00e9}sirables",
        Lang::Es => "Permite ocultar los botones que no te gustan",
        Lang::PtBr => "Permite ocultar bot\u{00f5}es indesejados",
        Lang::Ru => "\u{041f}\u{043e}\u{0437}\u{0432}\u{043e}\u{043b}\u{044f}\u{0435}\u{0442} \u{0441}\u{043a}\u{0440}\u{044b}\u{0442}\u{044c} \u{043b}\u{0438}\u{0448}\u{043d}\u{0438}\u{0435} \u{043a}\u{043d}\u{043e}\u{043f}\u{043a}\u{0438}",
        Lang::En => "Allows you to hide buttons you don't like",
    }
}

pub fn tr_search_plugins() -> &'static str {
    match pv_core::current_lang() {
        Lang::ZhTw => "\u{641c}\u{5c0b}\u{63d2}\u{4ef6}...",
        Lang::ZhCn => "\u{641c}\u{7d22}\u{63d2}\u{4ef6}...",
        Lang::Ja => "\u{30d7}\u{30e9}\u{30b0}\u{30a4}\u{30f3}\u{3092}\u{691c}\u{7d22}...",
        Lang::Ko => "\u{d50c}\u{b7ec}\u{adf8}\u{c778} \u{ac80}\u{c0c9}...",
        Lang::De => "Plugin suchen...",
        Lang::Fr => "Rechercher une extension...",
        Lang::Es => "Buscar un complemento...",
        Lang::PtBr => "Pesquisar plugin...",
        Lang::Ru => "\u{041f}\u{043e}\u{0438}\u{0441}\u{043a} \u{043f}\u{043b}\u{0430}\u{0433}\u{0438}\u{043d}\u{0430}...",
        Lang::En => "Search for a plugin...",
    }
}

pub fn tr_local_themes() -> &'static str {
    match pv_core::current_lang() {
        Lang::ZhTw => "\u{672c}\u{5730}\u{4e3b}\u{984c}",
        Lang::ZhCn => "\u{672c}\u{5730}\u{4e3b}\u{9898}",
        Lang::Ja => "\u{30ed}\u{30fc}\u{30ab}\u{30eb}\u{30c6}\u{30fc}\u{30de}",
        Lang::Ko => "\u{b85c}\u{ceec} \u{d14c}\u{b9c8}",
        Lang::De => "Lokale Themen",
        Lang::Fr => "Th\u{00e8}mes locaux",
        Lang::Es => "Temas locales",
        Lang::PtBr => "Temas locais",
        Lang::Ru => "\u{041b}\u{043e}\u{043a}\u{0430}\u{043b}\u{044c}\u{043d}\u{044b}\u{0435} \u{0442}\u{0435}\u{043c}\u{044b}",
        Lang::En => "Local Themes",
    }
}

pub fn tr_online_themes() -> &'static str {
    match pv_core::current_lang() {
        Lang::ZhTw => "\u{7dda}\u{4e0a}\u{4e3b}\u{984c}",
        Lang::ZhCn => "\u{5728}\u{7ebf}\u{4e3b}\u{9898}",
        Lang::Ja => "\u{30aa}\u{30f3}\u{30e9}\u{30a4}\u{30f3}\u{30c6}\u{30fc}\u{30de}",
        Lang::Ko => "\u{c628}\u{b77c}\u{c778} \u{d14c}\u{b9c8}",
        Lang::De => "Online-Themen",
        Lang::Fr => "Th\u{00e8}mes en ligne",
        Lang::Es => "Temas en l\u{00ed}nea",
        Lang::PtBr => "Temas online",
        Lang::Ru => "\u{041e}\u{043d}\u{043b}\u{0430}\u{0439}\u{043d}-\u{0442}\u{0435}\u{043c}\u{044b}",
        Lang::En => "Online Themes",
    }
}

mod extended;
mod mcp_handlers;
mod mcp_labels;
mod mcp_tool_titles;
mod mcp_ui;
mod misc_views;
mod plugins_themes;
pub use extended::*;
pub use mcp_handlers::*;
pub use mcp_labels::*;
pub use mcp_tool_titles::*;
pub use mcp_ui::*;
pub use misc_views::*;
pub use plugins_themes::*;
