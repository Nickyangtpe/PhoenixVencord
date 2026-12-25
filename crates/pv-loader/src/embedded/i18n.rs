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
        (_, 3) => "Themes",
        (_, 4) => "Updater",
        (_, 5) => "Cloud",
        (_, 6) => "Backup & Restore",
        (_, 7) => "Patch Helper",
        (_, 8) => "MCP",
        (_, 9) => "Logging",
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

// --- Plugins tab & modal ---

pub fn tr_filters() -> &'static str {
    tr_lang!(
        en: "Filters",
        zh_tw: "\u{7be9}\u{9078}",
        zh_cn: "\u{7b5b}\u{9009}",
        ja: "\u{30d5}\u{30a3}\u{30eb}\u{30bf}\u{30fc}",
        ko: "\u{d544}\u{d130}",
        de: "Filter",
        fr: "Filtres",
        es: "Filtros",
        pt_br: "Filtros",
        ru: "\u{0424}\u{0438}\u{043b}\u{044c}\u{0442}\u{0440}\u{044b}",
    )
}

pub fn tr_filter_label(idx: u8) -> &'static str {
    match idx {
        1 => tr_lang!(
            en: "Show Favorites",
            zh_tw: "\u{986f}\u{793a}\u{6211}\u{7684}\u{6700}\u{611b}",
            zh_cn: "\u{663e}\u{793a}\u{6536}\u{85cf}",
            ja: "\u{304a}\u{6c17}\u{306b}\u{5165}\u{308a}\u{3092}\u{8868}\u{793a}",
            ko: "\u{c990}\u{aca8}\u{cc3e}\u{ae30}\u{b9cc} \u{bcf4}\u{ae30}",
            de: "Favoriten anzeigen",
            fr: "Afficher les favoris",
            es: "Mostrar favoritos",
            pt_br: "Mostrar favoritos",
            ru: "\u{041f}\u{043e}\u{043a}\u{0430}\u{0437}\u{0430}\u{0442}\u{044c} \u{0438}\u{0437}\u{0431}\u{0440}\u{0430}\u{043d}\u{043d}\u{043e}\u{0435}",
        ),
        2 => tr_lang!(
            en: "Show Enabled",
            zh_tw: "\u{986f}\u{793a}\u{5df2}\u{555f}\u{7528}",
            zh_cn: "\u{663e}\u{793a}\u{5df2}\u{542f}\u{7528}",
            ja: "\u{6709}\u{52b9}\u{306e}\u{307f}\u{8868}\u{793a}",
            ko: "\u{d65c}\u{c131}\u{d654}\u{b428}\u{b9cc} \u{bcf4}\u{ae30}",
            de: "Aktivierte anzeigen",
            fr: "Afficher activ\u{00e9}s",
            es: "Mostrar activados",
            pt_br: "Mostrar ativados",
            ru: "\u{041f}\u{043e}\u{043a}\u{0430}\u{0437}\u{0430}\u{0442}\u{044c} \u{0432}\u{043a}\u{043b}\u{044e}\u{0447}\u{0451}\u{043d}\u{043d}\u{044b}\u{0435}",
        ),
        3 => tr_lang!(
            en: "Show Disabled",
            zh_tw: "\u{986f}\u{793a}\u{5df2}\u{505c}\u{7528}",
            zh_cn: "\u{663e}\u{793a}\u{5df2}\u{7981}\u{7528}",
            ja: "\u{7121}\u{52b9}\u{306e}\u{307f}\u{8868}\u{793a}",
            ko: "\u{be44}\u{d65c}\u{c131}\u{d654}\u{b428}\u{b9cc} \u{bcf4}\u{ae30}",
            de: "Deaktivierte anzeigen",
            fr: "Afficher d\u{00e9}sactiv\u{00e9}s",
            es: "Mostrar desactivados",
            pt_br: "Mostrar desativados",
            ru: "\u{041f}\u{043e}\u{043a}\u{0430}\u{0437}\u{0430}\u{0442}\u{044c} \u{043e}\u{0442}\u{043a}\u{043b}\u{044e}\u{0447}\u{0451}\u{043d}\u{043d}\u{044b}\u{0435}",
        ),
        _ => tr_lang!(
            en: "Show All",
            zh_tw: "\u{986f}\u{793a}\u{5168}\u{90e8}",
            zh_cn: "\u{663e}\u{793a}\u{5168}\u{90e8}",
            ja: "\u{3059}\u{3079}\u{3066}\u{8868}\u{793a}",
            ko: "\u{baa8}\u{b450} \u{bcf4}\u{ae30}",
            de: "Alle anzeigen",
            fr: "Tout afficher",
            es: "Mostrar todo",
            pt_br: "Mostrar tudo",
            ru: "\u{041f}\u{043e}\u{043a}\u{0430}\u{0437}\u{0430}\u{0442}\u{044c} \u{0432}\u{0441}\u{0435}",
        ),
    }
}

pub fn tr_tag_filter_label(idx: u8) -> &'static str {
    match idx {
        1 => tr_lang!(
            en: "Tag: Has Settings",
            zh_tw: "\u{6a19}\u{7c64}\u{ff1a}\u{53ef}\u{8a2d}\u{5b9a}",
            zh_cn: "\u{6807}\u{7b7e}\u{ff1a}\u{6709}\u{8bbe}\u{7f6e}",
            ja: "\u{30bf}\u{30b0}: \u{8a2d}\u{5b9a}\u{3042}\u{308a}",
            ko: "\u{d0dc}\u{adf8}: \u{c124}\u{c815} \u{c788}\u{c74c}",
            de: "Tag: Mit Einstellungen",
            fr: "Tag : Avec param\u{00e8}tres",
            es: "Etiqueta: Con ajustes",
            pt_br: "Tag: Com configura\u{00e7}\u{00f5}es",
            ru: "\u{0422}\u{0435}\u{0433}: \u{0441} \u{043d}\u{0430}\u{0441}\u{0442}\u{0440}\u{043e}\u{0439}\u{043a}\u{0430}\u{043c}\u{0438}",
        ),
        2 => tr_lang!(
            en: "Tag: Required",
            zh_tw: "\u{6a19}\u{7c64}\u{ff1a}\u{5fc5}\u{8981}",
            zh_cn: "\u{6807}\u{7b7e}\u{ff1a}\u{5fc5}\u{9700}",
            ja: "\u{30bf}\u{30b0}: \u{5fc5}\u{9808}",
            ko: "\u{d0dc}\u{adf8}: \u{d544}\u{c218}",
            de: "Tag: Erforderlich",
            fr: "Tag : Requis",
            es: "Etiqueta: Obligatorio",
            pt_br: "Tag: Obrigat\u{00f3}rio",
            ru: "\u{0422}\u{0435}\u{0433}: \u{043e}\u{0431}\u{044f}\u{0437}\u{0430}\u{0442}\u{0435}\u{043b}\u{044c}\u{043d}\u{044b}\u{0435}",
        ),
        3 => tr_lang!(
            en: "Tag: Optional",
            zh_tw: "\u{6a19}\u{7c64}\u{ff1a}\u{9078}\u{7528}",
            zh_cn: "\u{6807}\u{7b7e}\u{ff1a}\u{53ef}\u{9009}",
            ja: "\u{30bf}\u{30b0}: \u{4efb}\u{610f}",
            ko: "\u{d0dc}\u{adf8}: \u{c120}\u{d0dd}",
            de: "Tag: Optional",
            fr: "Tag : Optionnel",
            es: "Etiqueta: Opcional",
            pt_br: "Tag: Opcional",
            ru: "\u{0422}\u{0435}\u{0433}: \u{043e}\u{043f}\u{0446}\u{0438}\u{043e}\u{043d}\u{0430}\u{043b}\u{044c}\u{043d}\u{044b}\u{0435}",
        ),
        4 => tr_lang!(
            en: "Tag: Modified",
            zh_tw: "\u{6a19}\u{7c64}\u{ff1a}\u{5df2}\u{4fee}\u{6539}",
            zh_cn: "\u{6807}\u{7b7e}\u{ff1a}\u{5df2}\u{4fee}\u{6539}",
            ja: "\u{30bf}\u{30b0}: \u{5909}\u{66f4}\u{6e08}\u{307f}",
            ko: "\u{d0dc}\u{adf8}: \u{c218}\u{c815}\u{b428}",
            de: "Tag: Ge\u{00e4}ndert",
            fr: "Tag : Modifi\u{00e9}",
            es: "Etiqueta: Modificado",
            pt_br: "Tag: Modificado",
            ru: "\u{0422}\u{0435}\u{0433}: \u{0438}\u{0437}\u{043c}\u{0435}\u{043d}\u{0451}\u{043d}\u{043d}\u{044b}\u{0435}",
        ),
        _ => tr_lang!(
            en: "Filter by Tags",
            zh_tw: "\u{4f9d}\u{6a19}\u{7c64}\u{7be9}\u{9078}",
            zh_cn: "\u{6309}\u{6807}\u{7b7e}\u{7b5b}\u{9009}",
            ja: "\u{30bf}\u{30b0}\u{3067}\u{7d5e}\u{308a}\u{8fbc}\u{307f}",
            ko: "\u{d0dc}\u{adf8}\u{b85c} \u{d544}\u{d130}\u{b9c1}",
            de: "Nach Tags filtern",
            fr: "Filtrer par tags",
            es: "Filtrar por etiquetas",
            pt_br: "Filtrar por tags",
            ru: "\u{0424}\u{0438}\u{043b}\u{044c}\u{0442}\u{0440} \u{043f}\u{043e} \u{0442}\u{0435}\u{0433}\u{0430}\u{043c}",
        ),
    }
}

pub fn tr_required_plugins() -> &'static str {
    tr_lang!(
        en: "Required Plugins",
        zh_tw: "\u{5fc5}\u{8981}\u{63d2}\u{4ef6}",
        zh_cn: "\u{5fc5}\u{9700}\u{63d2}\u{4ef6}",
        ja: "\u{5fc5}\u{9808}\u{30d7}\u{30e9}\u{30b0}\u{30a4}\u{30f3}",
        ko: "\u{d544}\u{c218} \u{d50c}\u{b7ec}\u{adf8}\u{c778}",
        de: "Erforderliche Plugins",
        fr: "Extensions requises",
        es: "Complementos obligatorios",
        pt_br: "Plugins obrigat\u{00f3}rios",
        ru: "\u{041e}\u{0431}\u{044f}\u{0437}\u{0430}\u{0442}\u{0435}\u{043b}\u{044c}\u{043d}\u{044b}\u{0435} \u{043f}\u{043b}\u{0430}\u{0433}\u{0438}\u{043d}\u{044b}",
    )
}

pub fn tr_no_plugins_match() -> &'static str {
    tr_lang!(
        en: "No plugins meet the search criteria.",
        zh_tw: "\u{6c92}\u{6709}\u{7b26}\u{5408}\u{641c}\u{5c0b}\u{689d}\u{4ef6}\u{7684}\u{63d2}\u{4ef6}\u{3002}",
        zh_cn: "\u{6ca1}\u{6709}\u{7b26}\u{5408}\u{641c}\u{7d22}\u{6761}\u{4ef6}\u{7684}\u{63d2}\u{4ef6}\u{3002}",
        ja: "\u{691c}\u{7d22}\u{6761}\u{4ef6}\u{306b}\u{4e00}\u{81f4}\u{3059}\u{308b}\u{30d7}\u{30e9}\u{30b0}\u{30a4}\u{30f3}\u{304c}\u{3042}\u{308a}\u{307e}\u{305b}\u{3093}\u{3002}",
        ko: "\u{ac80}\u{c0c9} \u{c870}\u{ac74}\u{c5d0} \u{b9de}\u{b294} \u{d50c}\u{b7ec}\u{adf8}\u{c778}\u{c774} \u{c5c6}\u{c2b5}\u{b2c8}\u{b2e4}.",
        de: "Keine Plugins entsprechen den Suchkriterien.",
        fr: "Aucune extension ne correspond aux crit\u{00e8}res.",
        es: "Ning\u{00fa}n complemento coincide con la b\u{00fa}squeda.",
        pt_br: "Nenhum plugin corresponde aos crit\u{00e9}rios.",
        ru: "\u{041f}\u{043b}\u{0430}\u{0433}\u{0438}\u{043d}\u{044b} \u{043d}\u{0435} \u{043d}\u{0430}\u{0439}\u{0434}\u{0435}\u{043d}\u{044b}.",
    )
}

pub fn tr_required_badge() -> &'static str {
    tr_lang!(
        en: "Required",
        zh_tw: "\u{5fc5}\u{8981}",
        zh_cn: "\u{5fc5}\u{9700}",
        ja: "\u{5fc5}\u{9808}",
        ko: "\u{d544}\u{c218}",
        de: "Erforderlich",
        fr: "Requis",
        es: "Obligatorio",
        pt_br: "Obrigat\u{00f3}rio",
        ru: "\u{041e}\u{0431}\u{044f}\u{0437}\u{0430}\u{0442}.",
    )
}

pub fn tr_authors() -> &'static str {
    tr_lang!(
        en: "Authors",
        zh_tw: "\u{4f5c}\u{8005}",
        zh_cn: "\u{4f5c}\u{8005}",
        ja: "\u{4f5c}\u{8005}",
        ko: "\u{c81c}\u{c791}\u{c790}",
        de: "Autoren",
        fr: "Auteurs",
        es: "Autores",
        pt_br: "Autores",
        ru: "\u{0410}\u{0432}\u{0442}\u{043e}\u{0440}\u{044b}",
    )
}

pub fn tr_no_plugin_settings() -> &'static str {
    tr_lang!(
        en: "There are no settings for this plugin.",
        zh_tw: "\u{6b64}\u{63d2}\u{4ef6}\u{6c92}\u{6709}\u{53ef}\u{8abf}\u{6574}\u{7684}\u{8a2d}\u{5b9a}\u{3002}",
        zh_cn: "\u{6b64}\u{63d2}\u{4ef6}\u{6ca1}\u{6709}\u{53ef}\u{8c03}\u{6574}\u{7684}\u{8bbe}\u{7f6e}\u{3002}",
        ja: "\u{3053}\u{306e}\u{30d7}\u{30e9}\u{30b0}\u{30a4}\u{30f3}\u{306b}\u{306f}\u{8a2d}\u{5b9a}\u{304c}\u{3042}\u{308a}\u{307e}\u{305b}\u{3093}\u{3002}",
        ko: "\u{c774} \u{d50c}\u{b7ec}\u{adf8}\u{c778}\u{c5d0}\u{b294} \u{c124}\u{c815}\u{c774} \u{c5c6}\u{c2b5}\u{b2c8}\u{b2e4}.",
        de: "Dieses Plugin hat keine Einstellungen.",
        fr: "Cette extension n'a aucun param\u{00e8}tre.",
        es: "Este complemento no tiene ajustes.",
        pt_br: "Este plugin n\u{00e3}o possui configura\u{00e7}\u{00f5}es.",
        ru: "\u{0423} \u{044d}\u{0442}\u{043e}\u{0433}\u{043e} \u{043f}\u{043b}\u{0430}\u{0433}\u{0438}\u{043d}\u{0430} \u{043d}\u{0435}\u{0442} \u{043d}\u{0430}\u{0441}\u{0442}\u{0440}\u{043e}\u{0435}\u{043a}.",
    )
}

pub fn tr_restart_needed_for_setting() -> &'static str {
    tr_lang!(
        en: "Restart needed for this setting",
        zh_tw: "\u{6b64}\u{8a2d}\u{5b9a}\u{9700}\u{8981}\u{91cd}\u{65b0}\u{555f}\u{52d5}\u{624d}\u{6703}\u{751f}\u{6548}",
        zh_cn: "\u{6b64}\u{8bbe}\u{7f6e}\u{9700}\u{8981}\u{91cd}\u{65b0}\u{542f}\u{52a8}\u{624d}\u{4f1a}\u{751f}\u{6548}",
        ja: "\u{3053}\u{306e}\u{8a2d}\u{5b9a}\u{306e}\u{53cd}\u{6620}\u{306b}\u{306f}\u{518d}\u{8d77}\u{52d5}\u{304c}\u{5fc5}\u{8981}\u{3067}\u{3059}",
        ko: "\u{c774} \u{c124}\u{c815}\u{c740} \u{c7ac}\u{c2dc}\u{c791}\u{c774} \u{d544}\u{c694}\u{d569}\u{b2c8}\u{b2e4}",
        de: "F\u{00fc}r diese Einstellung ist ein Neustart erforderlich",
        fr: "Red\u{00e9}marrage requis pour ce param\u{00e8}tre",
        es: "Se requiere reiniciar para este ajuste",
        pt_br: "Rein\u{00ed}cio necess\u{00e1}rio para esta op\u{00e7}\u{00e3}o",
        ru: "\u{0414}\u{043b}\u{044f} \u{044d}\u{0442}\u{043e}\u{0439} \u{043d}\u{0430}\u{0441}\u{0442}\u{0440}\u{043e}\u{0439}\u{043a}\u{0438} \u{0442}\u{0440}\u{0435}\u{0431}\u{0443}\u{0435}\u{0442}\u{0441}\u{044f} \u{043f}\u{0435}\u{0440}\u{0435}\u{0437}\u{0430}\u{043f}\u{0443}\u{0441}\u{043a}",
    )
}

pub fn tr_click_to_type() -> &'static str {
    tr_lang!(
        en: "Click to type value...",
        zh_tw: "\u{9ede}\u{64ca}\u{8f38}\u{5165}\u{6578}\u{503c}...",
        zh_cn: "\u{70b9}\u{51fb}\u{8f93}\u{5165}\u{503c}...",
        ja: "\u{30af}\u{30ea}\u{30c3}\u{30af}\u{3057}\u{3066}\u{5165}\u{529b}...",
        ko: "\u{d074}\u{b9ad}\u{d558}\u{c5ec} \u{ac12} \u{c785}\u{b825}...",
        de: "Klicken, um Wert einzugeben...",
        fr: "Cliquez pour saisir une valeur...",
        es: "Haz clic para escribir un valor...",
        pt_br: "Clique para digitar um valor...",
        ru: "\u{041d}\u{0430}\u{0436}\u{043c}\u{0438}\u{0442}\u{0435} \u{0434}\u{043b}\u{044f} \u{0432}\u{0432}\u{043e}\u{0434}\u{0430}...",
    )
}

pub fn tr_reset_to_defaults() -> &'static str {
    tr_lang!(
        en: "Reset to Defaults",
        zh_tw: "\u{91cd}\u{8a2d}\u{70ba}\u{9810}\u{8a2d}\u{503c}",
        zh_cn: "\u{91cd}\u{7f6e}\u{4e3a}\u{9ed8}\u{8ba4}\u{503c}",
        ja: "\u{30c7}\u{30d5}\u{30a9}\u{30eb}\u{30c8}\u{306b}\u{623b}\u{3059}",
        ko: "\u{ae30}\u{bcf8}\u{ac12}\u{c73c}\u{b85c} \u{cd08}\u{ae30}\u{d654}",
        de: "Zur\u{00fc}cksetzen",
        fr: "R\u{00e9}initialiser",
        es: "Restablecer valores",
        pt_br: "Restaurar padr\u{00f5}es",
        ru: "\u{0421}\u{0431}\u{0440}\u{043e}\u{0441}\u{0438}\u{0442}\u{044c}",
    )
}

pub fn tr_close() -> &'static str {
    tr_lang!(
        en: "Close",
        zh_tw: "\u{95dc}\u{9589}",
        zh_cn: "\u{5173}\u{95ed}",
        ja: "\u{9589}\u{3058}\u{308b}",
        ko: "\u{b2eb}\u{ae30}",
        de: "Schlie\u{00df}en",
        fr: "Fermer",
        es: "Cerrar",
        pt_br: "Fechar",
        ru: "\u{0417}\u{0430}\u{043a}\u{0440}\u{044b}\u{0442}\u{044c}",
    )
}

// --- Themes tab ---

pub fn tr_theme_perf_title() -> &'static str {
    tr_lang!(
        en: "Theme Performance",
        zh_tw: "\u{4e3b}\u{984c}\u{6548}\u{80fd}",
        zh_cn: "\u{4e3b}\u{9898}\u{6027}\u{80fd}",
        ja: "\u{30c6}\u{30fc}\u{30de}\u{306e}\u{30d1}\u{30d5}\u{30a9}\u{30fc}\u{30de}\u{30f3}\u{30b9}",
        ko: "\u{d14c}\u{b9c8} \u{c131}\u{b2a5}",
        de: "Theme-Leistung",
        fr: "Performances des th\u{00e8}mes",
        es: "Rendimiento de temas",
        pt_br: "Desempenho de temas",
        ru: "\u{041f}\u{0440}\u{043e}\u{0438}\u{0437}\u{0432}\u{043e}\u{0434}\u{0438}\u{0442}\u{0435}\u{043b}\u{044c}\u{043d}\u{043e}\u{0441}\u{0442}\u{044c} \u{0442}\u{0435}\u{043c}",
    )
}

pub fn tr_theme_perf_desc() -> &'static str {
    tr_lang!(
        en: "Themes and custom CSS have the potential to cause major lag! If you experience performance issues, try disabling your themes and CSS to see if they're the cause.",
        zh_tw: "\u{4e3b}\u{984c}\u{8207}\u{81ea}\u{8a02} CSS \u{53ef}\u{80fd}\u{9020}\u{6210}\u{56b4}\u{91cd}\u{5361}\u{9813}\u{ff01}\u{82e5}\u{9047}\u{5230}\u{6548}\u{80fd}\u{554f}\u{984c}\u{ff0c}\u{8acb}\u{5617}\u{8a66}\u{505c}\u{7528}\u{4e3b}\u{984c}\u{8207} CSS \u{4ee5}\u{78ba}\u{8a8d}\u{662f}\u{5426}\u{70ba}\u{539f}\u{56e0}\u{3002}",
        zh_cn: "\u{4e3b}\u{9898}\u{548c}\u{81ea}\u{5b9a}\u{4e49} CSS \u{53ef}\u{80fd}\u{5bfc}\u{81f4}\u{4e25}\u{91cd}\u{5361}\u{987f}\u{ff01}\u{5982}\u{9047}\u{6027}\u{80fd}\u{95ee}\u{9898}\u{ff0c}\u{8bf7}\u{5c1d}\u{8bd5}\u{7981}\u{7528}\u{4e3b}\u{9898}\u{548c} CSS \u{6392}\u{67e5}\u{3002}",
        ja: "\u{30c6}\u{30fc}\u{30de}\u{3084}\u{30ab}\u{30b9}\u{30bf}\u{30e0} CSS \u{306f}\u{5927}\u{304d}\u{306a}\u{30e9}\u{30b0}\u{306e}\u{539f}\u{56e0}\u{306b}\u{306a}\u{308b}\u{53ef}\u{80fd}\u{6027}\u{304c}\u{3042}\u{308a}\u{307e}\u{3059}\u{3002}\u{52d5}\u{4f5c}\u{304c}\u{91cd}\u{3044}\u{5834}\u{5408}\u{306f}\u{7121}\u{52b9}\u{5316}\u{3057}\u{3066}\u{78ba}\u{8a8d}\u{3057}\u{3066}\u{304f}\u{3060}\u{3055}\u{3044}\u{3002}",
        ko: "\u{d14c}\u{b9c8}\u{c640} \u{c0ac}\u{c6a9}\u{c790} \u{c9c0}\u{c815} CSS\u{b294} \u{c2ec}\u{ac01}\u{d55c} \u{b809}\u{c744} \u{c720}\u{bc1c}\u{d560} \u{c218} \u{c788}\u{c2b5}\u{b2c8}\u{b2e4}. \u{c131}\u{b2a5} \u{bb38}\u{c81c}\u{ac00} \u{bc1c}\u{c0dd}\u{d558}\u{ba74} \u{be44}\u{d65c}\u{c131}\u{d654}\u{d574} \u{bcf4}\u{c138}\u{c694}.",
        de: "Themen und benutzerdefiniertes CSS k\u{00f6}nnen starke Verz\u{00f6}gerungen verursachen. Deaktiviere sie bei Leistungsproblemen.",
        fr: "Les th\u{00e8}mes et le CSS personnalis\u{00e9} peuvent causer des ralentissements. D\u{00e9}sactivez-les en cas de probl\u{00e8}me.",
        es: "Los temas y CSS personalizado pueden causar lentitud. Desact\u{00ed}valos si notas problemas de rendimiento.",
        pt_br: "Temas e CSS personalizado podem causar lentid\u{00e3}o. Desative-os se houver queda de desempenho.",
        ru: "\u{0422}\u{0435}\u{043c}\u{44b} \u{0438} CSS \u{043c}\u{043e}\u{0433}\u{0443}\u{0442} \u{0432}\u{044b}\u{0437}\u{044b}\u{0432}\u{0430}\u{0442}\u{044c} \u{043b}\u{0430}\u{0433}\u{0438}. \u{041e}\u{0442}\u{043a}\u{043b}\u{044e}\u{0447}\u{0438}\u{0442}\u{0435} \u{0438}\u{0445} \u{043f}\u{0440}\u{0438} \u{043f}\u{0440}\u{043e}\u{0431}\u{043b}\u{0435}\u{043c}\u{0430}\u{0445}.",
    )
}

pub fn tr_find_themes() -> &'static str {
    tr_lang!(
        en: "Find Themes:",
        zh_tw: "\u{5c0b}\u{627e}\u{4e3b}\u{984c}\u{ff1a}",
        zh_cn: "\u{67e5}\u{627e}\u{4e3b}\u{9898}\u{ff1a}",
        ja: "\u{30c6}\u{30fc}\u{30de}\u{3092}\u{63a2}\u{3059}:",
        ko: "\u{d14c}\u{b9c8} \u{cc3e}\u{ae30}:",
        de: "Themen finden:",
        fr: "Trouver des th\u{00e8}mes :",
        es: "Buscar temas:",
        pt_br: "Encontrar temas:",
        ru: "\u{0413}\u{0434}\u{0435} \u{0438}\u{0441}\u{043a}\u{0430}\u{0442}\u{044c} \u{0442}\u{0435}\u{043c}\u{044b}:",
    )
}

pub fn tr_find_themes_desc() -> &'static str {
    tr_lang!(
        en: "— BetterDiscord theme list\n— GitHub\n\nIf using the BD site, click on \"Download\" and place the downloaded .theme.css file into your themes folder.",
        zh_tw: "\u{2014} BetterDiscord \u{4e3b}\u{984c}\u{6e05}\u{55ae}\n\u{2014} GitHub\n\n\u{82e5}\u{4f7f}\u{7528} BD \u{7db2}\u{7ad9}\u{ff0c}\u{8acb}\u{9ede}\u{64ca}\u{300c}Download\u{300d}\u{4e26}\u{5c07}\u{4e0b}\u{8f09}\u{7684} .theme.css \u{6a94}\u{6848}\u{653e}\u{5165}\u{4e3b}\u{984c}\u{8cc7}\u{6599}\u{593e}\u{3002}",
        zh_cn: "\u{2014} BetterDiscord \u{4e3b}\u{9898}\u{5217}\u{8868}\n\u{2014} GitHub\n\n\u{5982}\u{4f7f}\u{7528} BD \u{7f51}\u{7ad9}\u{ff0c}\u{8bf7}\u{70b9}\u{51fb}\u{201c}Download\u{201d}\u{5e76}\u{5c06}\u{4e0b}\u{8f7d}\u{7684} .theme.css \u{6587}\u{4ef6}\u{653e}\u{5165}\u{4e3b}\u{9898}\u{6587}\u{4ef6}\u{5939}\u{3002}",
        ja: "\u{2014} BetterDiscord \u{30c6}\u{30fc}\u{30de}\u{4e00}\u{89a7}\n\u{2014} GitHub\n\nBD \u{30b5}\u{30a4}\u{30c8}\u{304b}\u{3089} \"Download\" \u{3057}\u{305f} .theme.css \u{30d5}\u{30a1}\u{30a4}\u{30eb}\u{3092}\u{30c6}\u{30fc}\u{30de}\u{30d5}\u{30a9}\u{30eb}\u{30c0}\u{306b}\u{914d}\u{7f6e}\u{3057}\u{3066}\u{304f}\u{3060}\u{3055}\u{3044}\u{3002}",
        ko: "\u{2014} BetterDiscord \u{d14c}\u{b9c8} \u{baa9}\u{b85d}\n\u{2014} GitHub\n\nBD \u{c0ac}\u{c774}\u{d2b8}\u{c5d0}\u{c11c} \"Download\"\u{b97c} \u{b20c}\u{b7ec} .theme.css \u{d30c}\u{c77c}\u{c744} \u{d14c}\u{b9c8} \u{d3f4}\u{b354}\u{c5d0} \u{b123}\u{c73c}\u{c138}\u{c694}.",
        de: "— BetterDiscord-Themenliste\n— GitHub\n\nLade .theme.css-Dateien herunter und lege sie im Themen-Ordner ab.",
        fr: "— Liste de th\u{00e8}mes BetterDiscord\n— GitHub\n\nT\u{00e9}l\u{00e9}chargez le fichier .theme.css et placez-le dans votre dossier de th\u{00e8}mes.",
        es: "— Lista de temas de BetterDiscord\n— GitHub\n\nDescarga el archivo .theme.css y col\u{00f3}calo en tu carpeta de temas.",
        pt_br: "— Lista de temas BetterDiscord\n— GitHub\n\nBaixe o arquivo .theme.css e coloque-o na pasta de temas.",
        ru: "\u{2014} \u{0421}\u{043f}\u{0438}\u{0441}\u{043e}\u{043a} \u{0442}\u{0435}\u{043c} BetterDiscord\n\u{2014} GitHub\n\n\u{0421}\u{043a}\u{0430}\u{0447}\u{0430}\u{0439}\u{0442}\u{0435} .theme.css \u{0438} \u{043f}\u{043e}\u{043c}\u{0435}\u{0441}\u{0442}\u{0438}\u{0442}\u{0435} \u{0432} \u{043f}\u{0430}\u{043f}\u{043a}\u{0443} \u{0442}\u{0435}\u{043c}.",
    )
}

pub fn tr_external_resources() -> &'static str {
    tr_lang!(
        en: "External Resources",
        zh_tw: "\u{5916}\u{90e8}\u{8cc7}\u{6e90}",
        zh_cn: "\u{5916}\u{90e8}\u{8d44}\u{6e90}",
        ja: "\u{5916}\u{90e8}\u{30ea}\u{30bd}\u{30fc}\u{30b9}",
        ko: "\u{c678}\u{bd80} \u{b9ac}\u{c18c}\u{c2a4}",
        de: "Externe Ressourcen",
        fr: "Ressources externes",
        es: "Recursos externos",
        pt_br: "Recursos externos",
        ru: "\u{0412}\u{043d}\u{0435}\u{0448}\u{043d}\u{0438}\u{0435} \u{0440}\u{0435}\u{0441}\u{0443}\u{0440}\u{0441}\u{044b}",
    )
}

pub fn tr_external_resources_desc() -> &'static str {
    tr_lang!(
        en: "For security reasons, loading resources (styles, fonts, images, ...) from most sites is blocked.\nMake sure all your assets are hosted on GitHub, GitLab, Codeberg, Imgur, Discord or Google Fonts.",
        zh_tw: "\u{57fa}\u{65bc}\u{5b89}\u{5168}\u{539f}\u{56e0}\u{ff0c}\u{5927}\u{591a}\u{6578}\u{7db2}\u{7ad9}\u{7684}\u{5916}\u{90e8}\u{8cc7}\u{6e90}\u{ff08}\u{6a23}\u{5f0f}\u{3001}\u{5b57}\u{578b}\u{3001}\u{5716}\u{7247}\u{7b49}\u{ff09}\u{6703}\u{88ab}\u{5c01}\u{9396}\u{3002}\n\u{8acb}\u{78ba}\u{4fdd}\u{8cc7}\u{6e90}\u{8a17}\u{7ba1}\u{65bc} GitHub\u{3001}GitLab\u{3001}Codeberg\u{3001}Imgur\u{3001}Discord \u{6216} Google Fonts\u{3002}",
        zh_cn: "\u{51fa}\u{4e8e}\u{5b89}\u{5168}\u{539f}\u{56e0}\u{ff0c}\u{5927}\u{591a}\u{6570}\u{7f51}\u{7ad9}\u{7684}\u{8d44}\u{6e90}\u{ff08}\u{6837}\u{5f0f}\u{3001}\u{5b57}\u{4f53}\u{3001}\u{56fe}\u{7247}\u{7b49}\u{ff09}\u{4f1a}\u{88ab}\u{62e6}\u{622a}\u{3002}\n\u{8bf7}\u{786e}\u{4fdd}\u{8d44}\u{6e90}\u{6258}\u{7ba1}\u{5728} GitHub\u{3001}GitLab\u{3001}Codeberg\u{3001}Imgur\u{3001}Discord \u{6216} Google Fonts\u{3002}",
        ja: "\u{30bb}\u{30ad}\u{30e5}\u{30ea}\u{30c6}\u{30a3}\u{4e0a}\u{306e}\u{7406}\u{7531}\u{306b}\u{3088}\u{308a}\u{3001}\u{591a}\u{304f}\u{306e}\u{30b5}\u{30a4}\u{30c8}\u{304b}\u{3089}\u{306e}\u{8aad}\u{307f}\u{8fbc}\u{307f}\u{306f}\u{30d6}\u{30ed}\u{30c3}\u{30af}\u{3055}\u{308c}\u{307e}\u{3059}\u{3002}\nGitHub / GitLab / Codeberg / Imgur / Discord / Google Fonts \u{3092}\u{5229}\u{7528}\u{3057}\u{3066}\u{304f}\u{3060}\u{3055}\u{3044}\u{3002}",
        ko: "\u{bcf4}\u{c548}\u{c0c1} \u{b300}\u{bd80}\u{bd84}\u{c758} \u{c0ac}\u{c774}\u{d2b8} \u{b9ac}\u{c18c}\u{c2a4} \u{b85c}\u{b4dc}\u{b294} \u{cc28}\u{b2e8}\u{b429}\u{b2c8}\u{b2e4}.\nGitHub, GitLab, Codeberg, Imgur, Discord \u{b610}\u{b294} Google Fonts\u{b97c} \u{c0ac}\u{c6a9}\u{d558}\u{c138}\u{c694}.",
        de: "Aus Sicherheitsgr\u{00fc}nden ist das Laden externer Ressourcen von den meisten Seiten blockiert. Nutze GitHub, GitLab, Codeberg, Imgur, Discord oder Google Fonts.",
        fr: "Pour des raisons de s\u{00e9}curit\u{00e9}, les ressources externes sont bloqu\u{00e9}es sauf sur GitHub, GitLab, Codeberg, Imgur, Discord ou Google Fonts.",
        es: "Por seguridad, se bloquean recursos de la mayor\u{00ed}a de sitios. Usa GitHub, GitLab, Codeberg, Imgur, Discord o Google Fonts.",
        pt_br: "Por seguran\u{00e7}a, recursos da maioria dos sites s\u{00e3}o bloqueados. Use GitHub, GitLab, Codeberg, Imgur, Discord ou Google Fonts.",
        ru: "\u{0412} \u{0446}\u{0435}\u{043b}\u{044f}\u{0445} \u{0431}\u{0435}\u{0437}\u{043e}\u{043f}\u{0430}\u{0441}\u{043d}\u{043e}\u{0441}\u{0442}\u{0438} \u{0440}\u{0435}\u{0441}\u{0443}\u{0440}\u{0441}\u{044b} \u{0441} \u{0431}\u{043e}\u{043b}\u{044c}\u{0448}\u{0438}\u{043d}\u{0441}\u{0442}\u{0432}\u{0430} \u{0441}\u{0430}\u{0439}\u{0442}\u{043e}\u{0432} \u{0437}\u{0430}\u{0431}\u{043b}\u{043e}\u{043a}\u{0438}\u{0440}\u{043e}\u{0432}\u{0430}\u{043d}\u{044b}. \u{0418}\u{0441}\u{043f}\u{043e}\u{043b}\u{044c}\u{0437}\u{0443}\u{0439}\u{0442}\u{0435} GitHub, GitLab, Codeberg, Imgur, Discord \u{0438}\u{043b}\u{0438} Google Fonts.",
    )
}

pub fn tr_open_themes_folder() -> &'static str {
    tr_lang!(
        en: "Open Themes Folder",
        zh_tw: "\u{958b}\u{555f}\u{4e3b}\u{984c}\u{8cc7}\u{6599}\u{593e}",
        zh_cn: "\u{6253}\u{5f00}\u{4e3b}\u{9898}\u{6587}\u{4ef6}\u{5939}",
        ja: "\u{30c6}\u{30fc}\u{30de}\u{30d5}\u{30a9}\u{30eb}\u{30c0}\u{3092}\u{958b}\u{304f}",
        ko: "\u{d14c}\u{b9c8} \u{d3f4}\u{b354} \u{c5f4}\u{ae30}",
        de: "Themen-Ordner \u{00f6}ffnen",
        fr: "Ouvrir le dossier de th\u{00e8}mes",
        es: "Abrir carpeta de temas",
        pt_br: "Abrir pasta de temas",
        ru: "\u{041e}\u{0442}\u{043a}\u{0440}\u{044b}\u{0442}\u{044c} \u{043f}\u{0430}\u{043f}\u{043a}\u{0443} \u{0442}\u{0435}\u{043c}",
    )
}

pub fn tr_load_missing_themes() -> &'static str {
    tr_lang!(
        en: "Load missing Themes",
        zh_tw: "\u{91cd}\u{65b0}\u{8f09}\u{5165}\u{4e3b}\u{984c}",
        zh_cn: "\u{91cd}\u{65b0}\u{52a0}\u{8f7d}\u{4e3b}\u{9898}",
        ja: "\u{30c6}\u{30fc}\u{30de}\u{3092}\u{518d}\u{8aad}\u{307f}\u{8fbc}\u{307f}",
        ko: "\u{d14c}\u{b9c8} \u{b2e4}\u{c2dc} \u{bd88}\u{b7ec}\u{c624}\u{ae30}",
        de: "Fehlende Themen laden",
        fr: "Charger les th\u{00e8}mes manquants",
        es: "Cargar temas faltantes",
        pt_br: "Carregar temas ausentes",
        ru: "\u{0417}\u{0430}\u{0433}\u{0440}\u{0443}\u{0437}\u{0438}\u{0442}\u{044c} \u{0442}\u{0435}\u{043c}\u{044b}",
    )
}

pub fn tr_edit_quickcss() -> &'static str {
    tr_lang!(
        en: "Edit QuickCSS",
        zh_tw: "\u{7de8}\u{8f2f} QuickCSS",
        zh_cn: "\u{7f16}\u{8f91} QuickCSS",
        ja: "QuickCSS \u{3092}\u{7de8}\u{96c6}",
        ko: "QuickCSS \u{d3b8}\u{c9d1}",
        de: "QuickCSS bearbeiten",
        fr: "Modifier QuickCSS",
        es: "Editar QuickCSS",
        pt_br: "Editar QuickCSS",
        ru: "\u{0418}\u{0437}\u{043c}\u{0435}\u{043d}\u{0438}\u{0442}\u{044c} QuickCSS",
    )
}

pub fn tr_clear_theme_overrides() -> &'static str {
    tr_lang!(
        en: "Clear Theme Overrides",
        zh_tw: "\u{6e05}\u{9664}\u{4e3b}\u{984c}\u{8986}\u{5beb}",
        zh_cn: "\u{6e05}\u{9664}\u{4e3b}\u{9898}\u{8986}\u{76d6}",
        ja: "\u{30c6}\u{30fc}\u{30de}\u{4e0a}\u{66f8}\u{304d}\u{3092}\u{30af}\u{30ea}\u{30a2}",
        ko: "\u{d14c}\u{b9c8} \u{c7ac}\u{c815}\u{c758} \u{cd08}\u{ae30}\u{d654}",
        de: "Theme-\u{00dc}berschreibungen l\u{00f6}schen",
        fr: "Effacer les surcharges",
        es: "Limpiar ajustes de tema",
        pt_br: "Limpar substitui\u{00e7}\u{00f5}es de tema",
        ru: "\u{0421}\u{0431}\u{0440}\u{043e}\u{0441}\u{0438}\u{0442}\u{044c} \u{0442}\u{0435}\u{043c}\u{0443}",
    )
}

pub fn tr_installed_themes_title() -> &'static str {
    tr_lang!(
        en: "Installed .theme.css Files",
        zh_tw: "\u{5df2}\u{5b89}\u{88dd}\u{7684} .theme.css \u{6a94}\u{6848}",
        zh_cn: "\u{5df2}\u{5b89}\u{88c5}\u{7684} .theme.css \u{6587}\u{4ef6}",
        ja: "\u{30a4}\u{30f3}\u{30b9}\u{30c8}\u{30fc}\u{30eb}\u{6e08}\u{307f} .theme.css",
        ko: "\u{c124}\u{ce58}\u{b41c} .theme.css \u{d30c}\u{c77c}",
        de: "Installierte .theme.css-Dateien",
        fr: "Fichiers .theme.css install\u{00e9}s",
        es: "Archivos .theme.css instalados",
        pt_br: "Arquivos .theme.css instalados",
        ru: "\u{0423}\u{0441}\u{0442}\u{0430}\u{043d}\u{043e}\u{0432}\u{043b}\u{0435}\u{043d}\u{043d}\u{044b}\u{0435} .theme.css",
    )
}

pub fn tr_manatheme_overrides() -> &'static str {
    tr_lang!(
        en: "ManaTheme Overrides (Phoenix)",
        zh_tw: "ManaTheme \u{5916}\u{89c0}\u{8986}\u{5beb} (Phoenix)",
        zh_cn: "ManaTheme \u{5916}\u{89c2}\u{8986}\u{76d6} (Phoenix)",
        ja: "ManaTheme \u{4e0a}\u{66f8}\u{304d} (Phoenix)",
        ko: "ManaTheme \u{c7ac}\u{c815}\u{c758} (Phoenix)",
        de: "ManaTheme-\u{00dc}berschreibungen (Phoenix)",
        fr: "Surcharges ManaTheme (Phoenix)",
        es: "Ajustes de ManaTheme (Phoenix)",
        pt_br: "Substitui\u{00e7}\u{00f5}es ManaTheme (Phoenix)",
        ru: "\u{041f}\u{0435}\u{0440}\u{0435}\u{043e}\u{043f}\u{0440}\u{0435}\u{0434}\u{0435}\u{043b}\u{0435}\u{043d}\u{0438}\u{044f} ManaTheme (Phoenix)",
    )
}

pub fn tr_online_themes_desc() -> &'static str {
    tr_lang!(
        en: "Remote @import / CSS theme links are not fetched inside the native GPUI sandbox. Download a .theme.css file locally and load it from the Local Themes tab or Win32 Settings window.",
        zh_tw: "\u{539f}\u{751f} GPUI \u{6c99}\u{76d2}\u{4e0d}\u{6703}\u{76f4}\u{63a5}\u{6293}\u{53d6}\u{9060}\u{7aef} @import / CSS \u{4e3b}\u{984c}\u{9023}\u{7d50}\u{3002}\u{8acb}\u{5c07} .theme.css \u{4e0b}\u{8f09}\u{5230}\u{672c}\u{6a5f}\u{5f8c}\u{ff0c}\u{65bc}\u{300c}\u{672c}\u{5730}\u{4e3b}\u{984c}\u{300d}\u{6216} Win32 \u{8a2d}\u{5b9a}\u{8996}\u{7a97}\u{8f09}\u{5165}\u{3002}",
        zh_cn: "\u{539f}\u{751f} GPUI \u{6c99}\u{76d2}\u{4e0d}\u{4f1a}\u{76f4}\u{63a5}\u{62c9}\u{53d6}\u{8fdc}\u{7a0b} @import / CSS \u{4e3b}\u{9898}\u{94fe}\u{63a5}\u{3002}\u{8bf7}\u{5c06} .theme.css \u{4e0b}\u{8f7d}\u{5230}\u{672c}\u{5730}\u{540e}\u{4ece}\u{201c}\u{672c}\u{5730}\u{4e3b}\u{9898}\u{201d}\u{52a0}\u{8f7d}\u{3002}",
        ja: "\u{30cd}\u{30a4}\u{30c6}\u{30a3}\u{30d6} GPUI \u{30b5}\u{30f3}\u{30c9}\u{30dc}\u{30c3}\u{30af}\u{30b9}\u{5185}\u{3067}\u{306f}\u{30ea}\u{30e2}\u{30fc}\u{30c8} CSS \u{3092}\u{53d6}\u{5f97}\u{3057}\u{307e}\u{305b}\u{3093}\u{3002}.theme.css \u{3092}\u{30ed}\u{30fc}\u{30ab}\u{30eb}\u{306b}\u{4fdd}\u{5b58}\u{3057}\u{3066}\u{8aad}\u{307f}\u{8fbc}\u{3093}\u{3067}\u{304f}\u{3060}\u{3055}\u{3044}\u{3002}",
        ko: "\u{b124}\u{c774}\u{d2f0}\u{be0c} GPUI \u{c0cc}\u{b4dc}\u{bc15}\u{c2a4}\u{b294} \u{c6d0}\u{aca9} CSS \u{b9c1}\u{d06c}\u{b97c} \u{ac00}\u{c838}\u{c624}\u{c9c0} \u{c54a}\u{c2b5}\u{b2c8}\u{b2e4}. .theme.css \u{d30c}\u{c77c}\u{c744} \u{b85c}\u{ceec}\u{c5d0} \u{b2e4}\u{c6b4}\u{b85c}\u{b4dc}\u{d558}\u{c5ec} \u{bd88}\u{b7ec}\u{c624}\u{c138}\u{c694}.",
        de: "Entfernte CSS-Links werden in der nativen GPUI-Sandbox nicht geladen. Lade eine .theme.css-Datei lokal herunter.",
        fr: "Les liens CSS distants ne sont pas r\u{00e9}cup\u{00e9}r\u{00e9}s dans le bac \u{00e0} sable GPUI. T\u{00e9}l\u{00e9}chargez un fichier .theme.css localement.",
        es: "Los enlaces CSS remotos no se descargan en GPUI. Descarga el archivo .theme.css localmente.",
        pt_br: "Links CSS remotos n\u{00e3}o s\u{00e3}o baixados no GPUI. Baixe o arquivo .theme.css localmente.",
        ru: "\u{0423}\u{0434}\u{0430}\u{043b}\u{0451}\u{043d}\u{043d}\u{044b}\u{0435} CSS-\u{0441}\u{0441}\u{044b}\u{043b}\u{043a}\u{0438} \u{043d}\u{0435} \u{0437}\u{0430}\u{0433}\u{0440}\u{0443}\u{0436}\u{0430}\u{044e}\u{0442}\u{0441}\u{044f}. \u{0421}\u{043a}\u{0430}\u{0447}\u{0430}\u{0439}\u{0442}\u{0435} .theme.css \u{043b}\u{043e}\u{043a}\u{0430}\u{043b}\u{044c}\u{043d}\u{043e}.",
    )
}

// --- Misc tabs: Updater, Cloud, Patch Helper, Backup ---

pub fn tr_repo() -> &'static str {
    tr_lang!(
        en: "Repo",
        zh_tw: "\u{5132}\u{5b58}\u{5eab}",
        zh_cn: "\u{4ed3}\u{5e93}",
        ja: "\u{30ea}\u{30dd}\u{30b8}\u{30c8}\u{30ea}",
        ko: "\u{c800}\u{c7a5}\u{c18c}",
        de: "Repository",
        fr: "D\u{00e9}p\u{00f4}t",
        es: "Repositorio",
        pt_br: "Reposit\u{00f3}rio",
        ru: "\u{0420}\u{0435}\u{043f}\u{043e}\u{0437}\u{0438}\u{0442}\u{043e}\u{0440}\u{0438}\u{0439}",
    )
}

pub fn tr_updates() -> &'static str {
    tr_lang!(
        en: "Updates",
        zh_tw: "\u{66f4}\u{65b0}",
        zh_cn: "\u{66f4}\u{65b0}",
        ja: "\u{30a2}\u{30c3}\u{30d7}\u{30c7}\u{30fc}\u{30c8}",
        ko: "\u{c5c5}\u{b370}\u{c774}\u{d2b8}",
        de: "Updates",
        fr: "Mises \u{00e0} jour",
        es: "Actualizaciones",
        pt_br: "Atualiza\u{00e7}\u{00f5}es",
        ru: "\u{041e}\u{0431}\u{043d}\u{043e}\u{0432}\u{043b}\u{0435}\u{043d}\u{0438}\u{044f}",
    )
}

pub fn tr_updates_desc() -> &'static str {
    tr_lang!(
        en: "Automatic JS-bundle hot-updating from upstream Vencord is not applicable on native Phoenix builds. Update by rebuilding or replacing the Beta package.",
        zh_tw: "\u{539f}\u{751f} Phoenix \u{5efa}\u{7f6e}\u{4e0d}\u{9069}\u{7528}\u{4e0a}\u{6e38} Vencord \u{7684} JS \u{71b1}\u{66f4}\u{65b0}\u{3002}\u{8acb}\u{900f}\u{904e}\u{91cd}\u{65b0}\u{5efa}\u{7f6e}\u{6216}\u{66f4}\u{63db} Beta \u{5957}\u{4ef6}\u{4f86}\u{66f4}\u{65b0}\u{3002}",
        zh_cn: "\u{539f}\u{751f} Phoenix \u{6784}\u{5efa}\u{4e0d}\u{9002}\u{7528}\u{4e0a}\u{6e38} Vencord \u{7684} JS \u{70ed}\u{66f4}\u{65b0}\u{3002}\u{8bf7}\u{901a}\u{8fc7}\u{91cd}\u{65b0}\u{6784}\u{5efa}\u{6216}\u{66ff}\u{6362} Beta \u{5305}\u{6765}\u{66f4}\u{65b0}\u{3002}",
        ja: "\u{30cd}\u{30a4}\u{30c6}\u{30a3}\u{30d6} Phoenix \u{30d3}\u{30eb}\u{30c9}\u{3067}\u{306f} JS \u{30d0}\u{30f3}\u{30c9}\u{30eb}\u{306e}\u{81ea}\u{52d5}\u{66f4}\u{65b0}\u{306f}\u{9069}\u{7528}\u{3055}\u{308c}\u{307e}\u{305b}\u{3093}\u{3002}\u{518d}\u{30d3}\u{30eb}\u{30c9}\u{307e}\u{305f}\u{306f} Beta \u{30d1}\u{30c3}\u{30b1}\u{30fc}\u{30b8}\u{306e}\u{7f6e}\u{304d}\u{63db}\u{3048}\u{3067}\u{66f4}\u{65b0}\u{3057}\u{3066}\u{304f}\u{3060}\u{3055}\u{3044}\u{3002}",
        ko: "\u{b124}\u{c774}\u{d2f0}\u{be0c} Phoenix \u{b9ac}\u{b4dc}\u{c5d0}\u{c11c}\u{b294} JS \u{bc88}\u{b4e4} \u{d56b} \u{c5c5}\u{b370}\u{c774}\u{d2b8}\u{ac00} \u{c801}\u{c6a9}\u{b418}\u{c9c0} \u{c54a}\u{c2b5}\u{b2c8}\u{b2e4}. Beta \u{d328}\u{d0a4}\u{c9c0}\u{b97c} \u{c7ac}\u{be4c}\u{b4dc}\u{d558}\u{ac70}\u{b098} \u{ad50}\u{ccb4}\u{d558}\u{c5ec} \u{c5c5}\u{b370}\u{c774}\u{d2b8}\u{d558}\u{c138}\u{c694}.",
        de: "Automatisches JS-Hot-Updating gilt nicht f\u{00fc}r native Phoenix-Builds. Aktualisiere durch Neubau oder Ersetzen des Beta-Pakets.",
        fr: "La mise \u{00e0} jour JS \u{00e0} chaud ne s'applique pas aux builds natifs Phoenix. Mettez \u{00e0} jour en recompilant ou en rempla\u{00e7}ant le paquet Beta.",
        es: "La actualizaci\u{00f3}n JS en caliente no aplica a compilaciones nativas Phoenix. Actualiza recompilando o reemplazando el paquete Beta.",
        pt_br: "A atualiza\u{00e7}\u{00e3}o JS autom\u{00e1}tica n\u{00e3}o se aplica ao Phoenix nativo. Atualize recompilando ou substituindo o pacote Beta.",
        ru: "\u{0410}\u{0432}\u{0442}\u{043e}\u{043e}\u{0431}\u{043d}\u{043e}\u{0432}\u{043b}\u{0435}\u{043d}\u{0438}\u{0435} JS \u{043d}\u{0435} \u{043f}\u{0440}\u{0438}\u{043c}\u{0435}\u{043d}\u{0438}\u{043c}\u{043e} \u{043a} \u{043d}\u{0430}\u{0442}\u{0438}\u{0432}\u{043d}\u{044b}\u{043c} \u{0441}\u{0431}\u{043e}\u{0440}\u{043a}\u{0430}\u{043c} Phoenix. \u{041e}\u{0431}\u{043d}\u{043e}\u{0432}\u{0438}\u{0442}\u{0435} \u{043f}\u{0430}\u{043a}\u{0435}\u{0442} Beta.",
    )
}

pub fn tr_show_build_info() -> &'static str {
    tr_lang!(
        en: "Show Build Info",
        zh_tw: "\u{986f}\u{793a}\u{5efa}\u{7f6e}\u{8cc7}\u{8a0a}",
        zh_cn: "\u{663e}\u{793a}\u{6784}\u{5efa}\u{4fe1}\u{606f}",
        ja: "\u{30d3}\u{30eb}\u{30c9}\u{60c5}\u{5831}\u{3092}\u{8868}\u{793a}",
        ko: "\u{be4c}\u{b4dc} \u{c815}\u{bcf4} \u{bcf4}\u{ae30}",
        de: "Build-Info anzeigen",
        fr: "Afficher les infos de build",
        es: "Mostrar info de compilaci\u{00f3}n",
        pt_br: "Mostrar info da compila\u{00e7}\u{00e3}o",
        ru: "\u{041f}\u{043e}\u{043a}\u{0430}\u{0437}\u{0430}\u{0442}\u{044c} \u{0438}\u{043d}\u{0444}\u{043e} \u{0441}\u{0431}\u{043e}\u{0440}\u{043a}\u{0438}",
    )
}

pub fn tr_cloud_integrations() -> &'static str {
    tr_lang!(
        en: "Cloud Integrations",
        zh_tw: "\u{96f2}\u{7aef}\u{6574}\u{5408}",
        zh_cn: "\u{4e91}\u{7aef}\u{96c6}\u{6210}",
        ja: "\u{30af}\u{30e9}\u{30a6}\u{30c9}\u{9023}\u{643a}",
        ko: "\u{d074}\u{b77c}\u{c6b0}\u{b4dc} \u{d1b5}\u{d569}",
        de: "Cloud-Integrationen",
        fr: "Int\u{00e9}grations Cloud",
        es: "Integraciones en la nube",
        pt_br: "Integra\u{00e7}\u{00f5}es na nuvem",
        ru: "\u{041e}\u{0431}\u{043b}\u{0430}\u{0447}\u{043d}\u{044b}\u{0435} \u{0438}\u{043d}\u{0442}\u{0435}\u{0433}\u{0440}\u{0430}\u{0446}\u{0438}\u{0438}",
    )
}

pub fn tr_settings_sync() -> &'static str {
    tr_lang!(
        en: "Settings Sync",
        zh_tw: "\u{8a2d}\u{5b9a}\u{540c}\u{6b65}",
        zh_cn: "\u{8bbe}\u{7f6e}\u{540c}\u{6b65}",
        ja: "\u{8a2d}\u{5b9a}\u{306e}\u{540c}\u{671f}",
        ko: "\u{c124}\u{c815} \u{b3d9}\u{ae30}\u{d654}",
        de: "Einstellungssynchronisierung",
        fr: "Synchronisation des param\u{00e8}tres",
        es: "Sincronizaci\u{00f3}n de ajustes",
        pt_br: "Sincroniza\u{00e7}\u{00e3}o de configura\u{00e7}\u{00f5}es",
        ru: "\u{0421}\u{0438}\u{043d}\u{0445}\u{0440}\u{043e}\u{043d}\u{0438}\u{0437}\u{0430}\u{0446}\u{0438}\u{044f} \u{043d}\u{0430}\u{0441}\u{0442}\u{0440}\u{043e}\u{0435}\u{043a}",
    )
}

pub fn tr_upload_settings() -> &'static str {
    tr_lang!(
        en: "Upload Settings",
        zh_tw: "\u{4e0a}\u{50b3}\u{8a2d}\u{5b9a}",
        zh_cn: "\u{4e0a}\u{4f20}\u{8bbe}\u{7f6e}",
        ja: "\u{8a2d}\u{5b9a}\u{3092}\u{30a2}\u{30c3}\u{30d7}\u{30ed}\u{30fc}\u{30c9}",
        ko: "\u{c124}\u{c815} \u{c5c5}\u{b85c}\u{b4dc}",
        de: "Einstellungen hochladen",
        fr: "Envoyer les param\u{00e8}tres",
        es: "Subir ajustes",
        pt_br: "Enviar configura\u{00e7}\u{00f5}es",
        ru: "\u{0417}\u{0430}\u{0433}\u{0440}\u{0443}\u{0437}\u{0438}\u{0442}\u{044c} \u{043d}\u{0430}\u{0441}\u{0442}\u{0440}\u{043e}\u{0439}\u{043a}\u{0438}",
    )
}

pub fn tr_download_settings() -> &'static str {
    tr_lang!(
        en: "Download Settings",
        zh_tw: "\u{4e0b}\u{8f09}\u{8a2d}\u{5b9a}",
        zh_cn: "\u{4e0b}\u{8f7d}\u{8bbe}\u{7f6e}",
        ja: "\u{8a2d}\u{5b9a}\u{3092}\u{30c0}\u{30a6}\u{30f3}\u{30ed}\u{30fc}\u{30c9}",
        ko: "\u{c124}\u{c815} \u{b2e4}\u{c6b4}\u{b85c}\u{b4dc}",
        de: "Einstellungen herunterladen",
        fr: "T\u{00e9}l\u{00e9}charger les param\u{00e8}tres",
        es: "Descargar ajustes",
        pt_br: "Baixar configura\u{00e7}\u{00f5}es",
        ru: "\u{0421}\u{043a}\u{0430}\u{0447}\u{0430}\u{0442}\u{044c} \u{043d}\u{0430}\u{0441}\u{0442}\u{0440}\u{043e}\u{0439}\u{043a}\u{0438}",
    )
}

pub fn tr_warning() -> &'static str {
    tr_lang!(
        en: "Warning",
        zh_tw: "\u{8b66}\u{544a}",
        zh_cn: "\u{8b66}\u{544a}",
        ja: "\u{8b66}\u{544a}",
        ko: "\u{acbd}\u{ace0}",
        de: "Warnung",
        fr: "Avertissement",
        es: "Advertencia",
        pt_br: "Aviso",
        ru: "\u{041f}\u{0440}\u{0435}\u{0434}\u{0443}\u{043f}\u{0440}\u{0435}\u{0436}\u{0434}\u{0435}\u{043d}\u{0438}\u{0435}",
    )
}

pub fn tr_backup_warning_desc() -> &'static str {
    tr_lang!(
        en: "Importing a settings file will overwrite your current settings.",
        zh_tw: "\u{532f}\u{5165}\u{8a2d}\u{5b9a}\u{6a94}\u{5c07}\u{6703}\u{8986}\u{84cb}\u{76ee}\u{524d}\u{7684}\u{6240}\u{6709}\u{8a2d}\u{5b9a}\u{3002}",
        zh_cn: "\u{5bfc}\u{5165}\u{8bbe}\u{7f6e}\u{6587}\u{4ef6}\u{5c06}\u{4f1a}\u{8986}\u{76d6}\u{5f53}\u{524d}\u{7684}\u{6240}\u{6709}\u{8bbe}\u{7f6e}\u{3002}",
        ja: "\u{8a2d}\u{5b9a}\u{30d5}\u{30a1}\u{30a4}\u{30eb}\u{3092}\u{30a4}\u{30f3}\u{30dd}\u{30fc}\u{30c8}\u{3059}\u{308b}\u{3068}\u{73fe}\u{5728}\u{306e}\u{8a2d}\u{5b9a}\u{304c}\u{4e0a}\u{66f8}\u{304d}\u{3055}\u{308c}\u{307e}\u{3059}\u{3002}",
        ko: "\u{c124}\u{c815} \u{d30c}\u{c77c}\u{c744} \u{ac00}\u{c838}\u{c624}\u{ba74} \u{d604}\u{c7ac} \u{c124}\u{c815}\u{c744} \u{b36e}\u{c5b4}\u{c501}\u{b2c8}\u{b2e4}.",
        de: "Das Importieren einer Einstellungsdatei \u{00fc}berschreibt deine aktuellen Einstellungen.",
        fr: "L'importation d'un fichier de param\u{00e8}tres \u{00e9}crasera vos param\u{00e8}tres actuels.",
        es: "Importar un archivo de ajustes sobrescribir\u{00e1} tus ajustes actuales.",
        pt_br: "Importar um arquivo de configura\u{00e7}\u{00f5}es sobrescrever\u{00e1} suas configura\u{00e7}\u{00f5}es atuais.",
        ru: "\u{0418}\u{043c}\u{043f}\u{043e}\u{0440}\u{0442} \u{0444}\u{0430}\u{0439}\u{043b}\u{0430} \u{043f}\u{0435}\u{0440}\u{0435}\u{0437}\u{0430}\u{043f}\u{0438}\u{0448}\u{0435}\u{0442} \u{0442}\u{0435}\u{043a}\u{0443}\u{0449}\u{0438}\u{0435} \u{043d}\u{0430}\u{0441}\u{0442}\u{0440}\u{043e}\u{0439}\u{043a}\u{0438}.",
    )
}

pub fn tr_import_settings() -> &'static str {
    tr_lang!(
        en: "Import Settings",
        zh_tw: "\u{532f}\u{5165}\u{8a2d}\u{5b9a}",
        zh_cn: "\u{5bfc}\u{5165}\u{8bbe}\u{7f6e}",
        ja: "\u{8a2d}\u{5b9a}\u{3092}\u{30a4}\u{30f3}\u{30dd}\u{30fc}\u{30c8}",
        ko: "\u{c124}\u{c815} \u{ac00}\u{c838}\u{c624}\u{ae30}",
        de: "Einstellungen importieren",
        fr: "Importer les param\u{00e8}tres",
        es: "Importar ajustes",
        pt_br: "Importar configura\u{00e7}\u{00f5}es",
        ru: "\u{0418}\u{043c}\u{043f}\u{043e}\u{0440}\u{0442} \u{043d}\u{0430}\u{0441}\u{0442}\u{0440}\u{043e}\u{0435}\u{043a}",
    )
}

pub fn tr_export_settings() -> &'static str {
    tr_lang!(
        en: "Export Settings",
        zh_tw: "\u{532f}\u{51fa}\u{8a2d}\u{5b9a}",
        zh_cn: "\u{5bfc}\u{51fa}\u{8bbe}\u{7f6e}",
        ja: "\u{8a2d}\u{5b9a}\u{3092}\u{30a8}\u{30af}\u{30b9}\u{30dd}\u{30fc}\u{30c8}",
        ko: "\u{c124}\u{c815} \u{b0b4}\u{bcf4}\u{b0b4}\u{ae30}",
        de: "Einstellungen exportieren",
        fr: "Exporter les param\u{00e8}tres",
        es: "Exportar ajustes",
        pt_br: "Exportar configura\u{00e7}\u{00f5}es",
        ru: "\u{042d}\u{043a}\u{0441}\u{043f}\u{043e}\u{0440}\u{0442} \u{043d}\u{0430}\u{0441}\u{0442}\u{0440}\u{043e}\u{0435}\u{043a}",
    )
}

pub fn tr_settings_export_contains() -> &'static str {
    tr_lang!(
        en: "Settings Export contains:",
        zh_tw: "\u{8a2d}\u{5b9a}\u{532f}\u{51fa}\u{5305}\u{542b}\u{ff1a}",
        zh_cn: "\u{8bbe}\u{7f6e}\u{5bfc}\u{51fa}\u{5305}\u{542b}\u{ff1a}",
        ja: "\u{30a8}\u{30af}\u{30b9}\u{30dd}\u{30fc}\u{30c8}\u{5bfe}\u{8c61}:",
        ko: "\u{c124}\u{c815} \u{b0b4}\u{bcf4}\u{b0b4}\u{ae30} \u{d3ec}\u{d568} \u{d56d}\u{baa9}:",
        de: "Der Export enth\u{00e4}lt:",
        fr: "L'export contient :",
        es: "La exportaci\u{00f3}n contiene:",
        pt_br: "A exporta\u{00e7}\u{00e3}o cont\u{00e9}m:",
        ru: "\u{042d}\u{043a}\u{0441}\u{043f}\u{043e}\u{0440}\u{0442} \u{0441}\u{043e}\u{0434}\u{0435}\u{0440}\u{0436}\u{0438}\u{0442}:",
    )
}

// --- Notification Views ---

pub fn tr_back_to_vencord() -> &'static str {
    tr_lang!(
        en: "Back to Vencord",
        zh_tw: "\u{8fd4}\u{56de} Vencord",
        zh_cn: "\u{8fd4}\u{56de} Vencord",
        ja: "Vencord \u{306b}\u{623b}\u{308b}",
        ko: "Vencord\u{b85c} \u{b3cc}\u{c544}\u{ac00}\u{ae30}",
        de: "Zur\u{00fc}ck zu Vencord",
        fr: "Retour \u{00e0} Vencord",
        es: "Volver a Vencord",
        pt_br: "Voltar ao Vencord",
        ru: "\u{041d}\u{0430}\u{0437}\u{0430}\u{0434} \u{0432} Vencord",
    )
}

pub fn tr_log_tab() -> &'static str {
    tr_lang!(
        en: "Log",
        zh_tw: "\u{7d00}\u{9304}",
        zh_cn: "\u{65e5}\u{5fd7}",
        ja: "\u{30ed}\u{30b0}",
        ko: "\u{b85c}\u{adf8}",
        de: "Protokoll",
        fr: "Journal",
        es: "Registro",
        pt_br: "Registro",
        ru: "\u{0416}\u{0443}\u{0440}\u{043d}\u{0430}\u{043b}",
    )
}

pub fn tr_notif_style() -> &'static str {
    tr_lang!(
        en: "Notification Style",
        zh_tw: "\u{901a}\u{77e5}\u{6a23}\u{5f0f}",
        zh_cn: "\u{901a}\u{77e5}\u{6837}\u{5f0f}",
        ja: "\u{901a}\u{77e5}\u{30b9}\u{30bf}\u{30a4}\u{30eb}",
        ko: "\u{c54c}\u{b9bc} \u{c2a4}\u{d0c0}\u{c77c}",
        de: "Benachrichtigungsstil",
        fr: "Style de notification",
        es: "Estilo de notificaci\u{00f3}n",
        pt_br: "Estilo de notifica\u{00e7}\u{00e3}o",
        ru: "\u{0421}\u{0442}\u{0438}\u{043b}\u{044c} \u{0443}\u{0432}\u{0435}\u{0434}\u{043e}\u{043c}\u{043b}\u{0435}\u{043d}\u{0438}\u{0439}",
    )
}

pub fn tr_notif_style_desc() -> &'static str {
    tr_lang!(
        en: "Choose between Vencord in-app notifications and native OS Desktop notifications.",
        zh_tw: "\u{9078}\u{64c7}\u{4f7f}\u{7528} Vencord \u{61c9}\u{7528}\u{5167}\u{901a}\u{77e5}\u{6216} Windows \u{684c}\u{9762}\u{901a}\u{77e5}\u{3002}",
        zh_cn: "\u{9009}\u{62e9}\u{4f7f}\u{7528} Vencord \u{5e94}\u{7528}\u{5185}\u{901a}\u{77e5}\u{6216} Windows \u{684c}\u{9762}\u{901a}\u{77e5}\u{3002}",
        ja: "Vencord \u{30a2}\u{30d7}\u{30ea}\u{5185}\u{901a}\u{77e5}\u{3068} OS \u{30c7}\u{30b9}\u{30af}\u{30c8}\u{30c3}\u{30d7}\u{901a}\u{77e5}\u{304b}\u{3089}\u{9078}\u{629e}\u{3057}\u{307e}\u{3059}\u{3002}",
        ko: "Vencord \u{c778}\u{c571} \u{c54c}\u{b9bc}\u{acfc} OS \u{b370}\u{c2a4}\u{d06c}\u{d1b1} \u{c54c}\u{b9bc} \u{c911} \u{c120}\u{d0dd}\u{d558}\u{c138}\u{c694}.",
        de: "W\u{00e4}hle zwischen In-App- und Desktop-Benachrichtigungen.",
        fr: "Choisissez entre les notifications int\u{00e9}gr\u{00e9}es et les notifications bureau.",
        es: "Elige entre notificaciones en la app o de escritorio.",
        pt_br: "Escolha entre notifica\u{00e7}\u{00f5}es no app ou na \u{00e1}rea de trabalho.",
        ru: "\u{0412}\u{044b}\u{0431}\u{0435}\u{0440}\u{0438}\u{0442}\u{0435} \u{043c}\u{0435}\u{0436}\u{0434}\u{0443} \u{0432}\u{0441}\u{0442}\u{0440}\u{043e}\u{0435}\u{043d}\u{043d}\u{044b}\u{043c}\u{0438} \u{0438} \u{0441}\u{0438}\u{0441}\u{0442}\u{0435}\u{043c}\u{043d}\u{044b}\u{043c}\u{0438} \u{0443}\u{0432}\u{0435}\u{0434}\u{043e}\u{043c}\u{043b}\u{0435}\u{043d}\u{0438}\u{044f}\u{043c}\u{0438}.",
    )
}

pub fn tr_notif_opt_not_focused() -> &'static str {
    tr_lang!(
        en: "Only use Desktop notifications when Discord is not focused",
        zh_tw: "\u{50c5}\u{5728} Discord \u{672a}\u{5728}\u{524d}\u{666f}\u{6642}\u{4f7f}\u{7528}\u{684c}\u{9762}\u{901a}\u{77e5}",
        zh_cn: "\u{4ec5}\u{5728} Discord \u{672a}\u{805a}\u{7126}\u{65f6}\u{4f7f}\u{7528}\u{684c}\u{9762}\u{901a}\u{77e5}",
        ja: "Discord \u{304c}\u{975e}\u{30a2}\u{30af}\u{30c6}\u{30a3}\u{30d6}\u{306e}\u{6642}\u{306e}\u{307f}\u{30c7}\u{30b9}\u{30af}\u{30c8}\u{30c3}\u{30d7}\u{901a}\u{77e5}\u{3092}\u{4f7f}\u{7528}",
        ko: "Discord\u{ac00} \u{be44}\u{d65c}\u{c131} \u{c0c1}\u{d0dc}\u{c77c} \u{b54c}\u{b9cc} \u{b370}\u{c2a4}\u{d06c}\u{d1b1} \u{c54c}\u{b9bc} \u{c0ac}\u{c6a9}",
        de: "Desktop-Benachrichtigungen nur verwenden, wenn Discord nicht fokussiert ist",
        fr: "Notifications bureau uniquement lorsque Discord est en arri\u{00e8}re-plan",
        es: "Usar notificaciones de escritorio solo cuando Discord no est\u{00e9} enfocado",
        pt_br: "Usar notifica\u{00e7}\u{00f5}es de desktop apenas quando o Discord n\u{00e3}o estiver em foco",
        ru: "\u{0421}\u{0438}\u{0441}\u{0442}\u{0435}\u{043c}\u{043d}\u{044b}\u{0435} \u{0443}\u{0432}\u{0435}\u{0434}\u{043e}\u{043c}\u{043b}\u{0435}\u{043d}\u{0438}\u{044f}, \u{043a}\u{043e}\u{0433}\u{0434}\u{0430} Discord \u{043d}\u{0435} \u{0432} \u{0444}\u{043e}\u{043a}\u{0443}\u{0441}\u{0435}",
    )
}

pub fn tr_notif_opt_always() -> &'static str {
    tr_lang!(
        en: "Always use Desktop notifications",
        zh_tw: "\u{7e3d}\u{662f}\u{4f7f}\u{7528}\u{684c}\u{9762}\u{901a}\u{77e5}",
        zh_cn: "\u{603b}\u{662f}\u{4f7f}\u{7528}\u{684c}\u{9762}\u{901a}\u{77e5}",
        ja: "\u{5e38}\u{306b}\u{30c7}\u{30b9}\u{30af}\u{30c8}\u{30c3}\u{30d7}\u{901a}\u{77e5}\u{3092}\u{4f7f}\u{7528}",
        ko: "\u{d56d}\u{c0c1} \u{b370}\u{c2a4}\u{d06c}\u{d1b1} \u{c54c}\u{b9bc} \u{c0ac}\u{c6a9}",
        de: "Immer Desktop-Benachrichtigungen verwenden",
        fr: "Toujours utiliser les notifications bureau",
        es: "Usar siempre notificaciones de escritorio",
        pt_br: "Sempre usar notifica\u{00e7}\u{00f5}es de desktop",
        ru: "\u{0412}\u{0441}\u{0435}\u{0433}\u{0434}\u{0430} \u{0438}\u{0441}\u{043f}\u{043e}\u{043b}\u{044c}\u{0437}\u{043e}\u{0432}\u{0430}\u{0442}\u{044c} \u{0441}\u{0438}\u{0441}\u{0442}\u{0435}\u{043c}\u{043d}\u{044b}\u{0435} \u{0443}\u{0432}\u{0435}\u{0434}\u{043e}\u{043c}\u{043b}\u{0435}\u{043d}\u{0438}\u{044f}",
    )
}

pub fn tr_notif_opt_never() -> &'static str {
    tr_lang!(
        en: "Always use Vencord in-app notifications",
        zh_tw: "\u{7e3d}\u{662f}\u{4f7f}\u{7528} Vencord \u{61c9}\u{7528}\u{5167}\u{901a}\u{77e5}",
        zh_cn: "\u{603b}\u{662f}\u{4f7f}\u{7528} Vencord \u{5e94}\u{7528}\u{5185}\u{901a}\u{77e5}",
        ja: "\u{5e38}\u{306b} Vencord \u{30a2}\u{30d7}\u{30ea}\u{5185}\u{901a}\u{77e5}\u{3092}\u{4f7f}\u{7528}",
        ko: "\u{d56d}\u{c0c1} Vencord \u{c778}\u{c571} \u{c54c}\u{b9bc} \u{c0ac}\u{c6a9}",
        de: "Immer Vencord-In-App-Benachrichtigungen verwenden",
        fr: "Toujours utiliser les notifications Vencord",
        es: "Usar siempre notificaciones internas de Vencord",
        pt_br: "Sempre usar notifica\u{00e7}\u{00f5}es internas do Vencord",
        ru: "\u{0412}\u{0441}\u{0435}\u{0433}\u{0434}\u{0430} \u{0432}\u{0441}\u{0442}\u{0440}\u{043e}\u{0435}\u{043d}\u{043d}\u{044b}\u{0435} \u{0443}\u{0432}\u{0435}\u{0434}\u{043e}\u{043c}\u{043b}\u{0435}\u{043d}\u{0438}\u{044f} Vencord",
    )
}

pub fn tr_notif_position() -> &'static str {
    tr_lang!(
        en: "Notification Position",
        zh_tw: "\u{901a}\u{77e5}\u{4f4d}\u{7f6e}",
        zh_cn: "\u{901a}\u{77e5}\u{4f4d}\u{7f6e}",
        ja: "\u{901a}\u{77e5}\u{306e}\u{8868}\u{793a}\u{4f4d}\u{7f6e}",
        ko: "\u{c54c}\u{b9bc} \u{c704}\u{ce58}",
        de: "Benachrichtigungsposition",
        fr: "Position des notifications",
        es: "Posici\u{00f3}n de notificaciones",
        pt_br: "Posi\u{00e7}\u{00e3}o das notifica\u{00e7}\u{00f5}es",
        ru: "\u{041f}\u{043e}\u{0437}\u{0438}\u{0446}\u{0438}\u{044f} \u{0443}\u{0432}\u{0435}\u{0434}\u{043e}\u{043c}\u{043b}\u{0435}\u{043d}\u{0438}\u{0439}",
    )
}

pub fn tr_bottom_right() -> &'static str {
    tr_lang!(
        en: "Bottom Right",
        zh_tw: "\u{53f3}\u{4e0b}\u{89d2}",
        zh_cn: "\u{53f3}\u{4e0b}\u{89d2}",
        ja: "\u{53f3}\u{4e0b}",
        ko: "\u{c624}\u{b978}\u{cabd} \u{c544}\u{b798}",
        de: "Unten rechts",
        fr: "En bas \u{00e0} droite",
        es: "Abajo a la derecha",
        pt_br: "Inferior direito",
        ru: "\u{0421}\u{043d}\u{0438}\u{0437}\u{0443} \u{0441}\u{043f}\u{0440}\u{0430}\u{0432}\u{0430}",
    )
}

pub fn tr_top_right() -> &'static str {
    tr_lang!(
        en: "Top Right",
        zh_tw: "\u{53f3}\u{4e0a}\u{89d2}",
        zh_cn: "\u{53f3}\u{4e0a}\u{89d2}",
        ja: "\u{53f3}\u{4e0a}",
        ko: "\u{c624}\u{b978}\u{cabd} \u{c704}",
        de: "Oben rechts",
        fr: "En haut \u{00e0} droite",
        es: "Arriba a la derecha",
        pt_br: "Superior direito",
        ru: "\u{0421}\u{0432}\u{0435}\u{0440}\u{0445}\u{0443} \u{0441}\u{043f}\u{0440}\u{0430}\u{0432}\u{0430}",
    )
}

pub fn tr_notif_timeout() -> &'static str {
    tr_lang!(
        en: "Notification Timeout",
        zh_tw: "\u{901a}\u{77e5}\u{986f}\u{793a}\u{6642}\u{9577}",
        zh_cn: "\u{901a}\u{77e5}\u{663e}\u{793a}\u{65f6}\u{957f}",
        ja: "\u{901a}\u{77e5}\u{306e}\u{8868}\u{793a}\u{6642}\u{9593}",
        ko: "\u{c54c}\u{b9bc} \u{d45c}\u{c2dc} \u{c2dc}\u{ac04}",
        de: "Anzeigedauer",
        fr: "Dur\u{00e9}e d'affichage",
        es: "Duraci\u{00f3}n de notificaci\u{00f3}n",
        pt_br: "Tempo de exibi\u{00e7}\u{00e3}o",
        ru: "\u{0414}\u{043b}\u{0438}\u{0442}\u{0435}\u{043b}\u{044c}\u{043d}\u{043e}\u{0441}\u{0442}\u{044c}",
    )
}

pub fn tr_notif_log_limit() -> &'static str {
    tr_lang!(
        en: "Notification Log Limit",
        zh_tw: "\u{901a}\u{77e5}\u{7d00}\u{9304}\u{4e0a}\u{9650}",
        zh_cn: "\u{901a}\u{77e5}\u{65e5}\u{5fd7}\u{4e0a}\u{9650}",
        ja: "\u{901a}\u{77e5}\u{30ed}\u{30b0}\u{4e0a}\u{9650}",
        ko: "\u{c54c}\u{b9bc} \u{b85c}\u{adf8} \u{c81c}\u{d55c}",
        de: "Benachrichtigungsprotokoll-Limit",
        fr: "Limite du journal",
        es: "L\u{00ed}mite del registro",
        pt_br: "Limite do registro",
        ru: "\u{041b}\u{0438}\u{043c}\u{0438}\u{0442} \u{0436}\u{0443}\u{0440}\u{043d}\u{0430}\u{043b}\u{0430}",
    )
}

pub fn tr_send_test_notif() -> &'static str {
    tr_lang!(
        en: "Send Test Notification",
        zh_tw: "\u{767c}\u{9001}\u{6e2c}\u{8a66}\u{901a}\u{77e5}",
        zh_cn: "\u{53d1}\u{9001}\u{6d4b}\u{8bd5}\u{901a}\u{77e5}",
        ja: "\u{30c6}\u{30b9}\u{30c8}\u{901a}\u{77e5}\u{3092}\u{9001}\u{4fe1}",
        ko: "\u{d14c}\u{c2a4}\u{d2b8} \u{c54c}\u{b9bc} \u{bcf4}\u{b0b4}\u{ae30}",
        de: "Testbenachrichtigung senden",
        fr: "Envoyer une notification test",
        es: "Enviar notificaci\u{00f3}n de prueba",
        pt_br: "Enviar notifica\u{00e7}\u{00e3}o de teste",
        ru: "\u{041e}\u{0442}\u{043f}\u{0440}\u{0430}\u{0432}\u{0438}\u{0442}\u{044c} \u{0442}\u{0435}\u{0441}\u{0442}",
    )
}

pub fn tr_open_notif_log() -> &'static str {
    tr_lang!(
        en: "Open Notification Log",
        zh_tw: "\u{958b}\u{555f}\u{901a}\u{77e5}\u{7d00}\u{9304}",
        zh_cn: "\u{6253}\u{5f00}\u{901a}\u{77e5}\u{65e5}\u{5fd7}",
        ja: "\u{901a}\u{77e5}\u{30ed}\u{30b0}\u{3092}\u{958b}\u{304f}",
        ko: "\u{c54c}\u{b9bc} \u{b85c}\u{adf8} \u{c5f4}\u{ae30}",
        de: "Benachrichtigungsprotokoll \u{00f6}ffnen",
        fr: "Ouvrir le journal",
        es: "Abrir registro de notificaciones",
        pt_br: "Abrir registro de notifica\u{00e7}\u{00f5}es",
        ru: "\u{041e}\u{0442}\u{043a}\u{0440}\u{044b}\u{0442}\u{044c} \u{0436}\u{0443}\u{0440}\u{043d}\u{0430}\u{043b}",
    )
}

pub fn tr_clear_all() -> &'static str {
    tr_lang!(
        en: "Clear All",
        zh_tw: "\u{5168}\u{90e8}\u{6e05}\u{9664}",
        zh_cn: "\u{5168}\u{90e8}\u{6e05}\u{9664}",
        ja: "\u{3059}\u{3079}\u{3066}\u{30af}\u{30ea}\u{30a2}",
        ko: "\u{baa8}\u{b450} \u{c9c0}\u{c6b0}\u{ae30}",
        de: "Alle l\u{00f6}schen",
        fr: "Tout effacer",
        es: "Borrar todo",
        pt_br: "Limpar tudo",
        ru: "\u{041e}\u{0447}\u{0438}\u{0441}\u{0442}\u{0438}\u{0442}\u{044c} \u{0432}\u{0441}\u{0451}",
    )
}

pub fn tr_all() -> &'static str {
    tr_lang!(
        en: "All",
        zh_tw: "\u{5168}\u{90e8}",
        zh_cn: "\u{5168}\u{90e8}",
        ja: "\u{3059}\u{3079}\u{3066}",
        ko: "\u{c804}\u{ccb4}",
        de: "Alle",
        fr: "Tout",
        es: "Todo",
        pt_br: "Tudo",
        ru: "\u{0412}\u{0441}\u{0435}",
    )
}

pub fn tr_system() -> &'static str {
    tr_lang!(
        en: "System",
        zh_tw: "\u{7cfb}\u{7d71}",
        zh_cn: "\u{7cfb}\u{7edf}",
        ja: "\u{30b7}\u{30b9}\u{30c6}\u{30e0}",
        ko: "\u{c2dc}\u{c2a4}\u{d15c}",
        de: "System",
        fr: "Syst\u{00e8}me",
        es: "Sistema",
        pt_br: "Sistema",
        ru: "\u{0421}\u{0438}\u{0441}\u{0442}\u{0435}\u{043c}\u{0430}",
    )
}

pub fn tr_no_notifications_yet() -> &'static str {
    tr_lang!(
        en: "No Notifications Yet",
        zh_tw: "\u{5c1a}\u{7121}\u{901a}\u{77e5}\u{7d00}\u{9304}",
        zh_cn: "\u{6682}\u{65e0}\u{901a}\u{77e5}\u{65e5}\u{5fd7}",
        ja: "\u{901a}\u{77e5}\u{306f}\u{307e}\u{3060}\u{3042}\u{308a}\u{307e}\u{305b}\u{3093}",
        ko: "\u{c544}\u{c9c1} \u{c54c}\u{b9bc}\u{c774} \u{c5c6}\u{c2b5}\u{b2c8}\u{b2e4}",
        de: "Noch keine Benachrichtigungen",
        fr: "Aucune notification",
        es: "Sin notificaciones a\u{00fa}n",
        pt_br: "Nenhuma notifica\u{00e7}\u{00e3}o ainda",
        ru: "\u{041f}\u{043e}\u{043a}\u{0430} \u{043d}\u{0435}\u{0442} \u{0443}\u{0432}\u{0435}\u{0434}\u{043e}\u{043c}\u{043b}\u{0435}\u{043d}\u{0438}\u{0439}",
    )
}

pub fn tr_notif_log_disabled() -> &'static str {
    tr_lang!(
        en: "Notification Log is Disabled",
        zh_tw: "\u{901a}\u{77e5}\u{7d00}\u{9304}\u{5df2}\u{505c}\u{7528}",
        zh_cn: "\u{901a}\u{77e5}\u{65e5}\u{5fd7}\u{5df2}\u{7981}\u{7528}",
        ja: "\u{901a}\u{77e5}\u{30ed}\u{30b0}\u{304c}\u{7121}\u{52b9}\u{3067}\u{3059}",
        ko: "\u{c54c}\u{b9bc} \u{b85c}\u{adf8}\u{ac00} \u{be44}\u{d65c}\u{c131}\u{d654}\u{b428}",
        de: "Benachrichtigungsprotokoll deaktiviert",
        fr: "Journal des notifications d\u{00e9}sactiv\u{00e9}",
        es: "Registro de notificaciones desactivado",
        pt_br: "Registro de notifica\u{00e7}\u{00f5}es desativado",
        ru: "\u{0416}\u{0443}\u{0440}\u{043d}\u{0430}\u{043b} \u{0443}\u{0432}\u{0435}\u{0434}\u{043e}\u{043c}\u{043b}\u{0435}\u{043d}\u{0438}\u{0439} \u{043e}\u{0442}\u{043a}\u{043b}\u{044e}\u{0447}\u{0451}\u{043d}",
    )
}

// --- MessageLogger Views ---

pub fn tr_back_to_plugins() -> &'static str {
    tr_lang!(
        en: "Back to Plugins",
        zh_tw: "\u{8fd4}\u{56de}\u{63d2}\u{4ef6}",
        zh_cn: "\u{8fd4}\u{56de}\u{63d2}\u{4ef6}",
        ja: "\u{30d7}\u{30e9}\u{30b0}\u{30a4}\u{30f3}\u{306b}\u{623b}\u{308b}",
        ko: "\u{d50c}\u{b7ec}\u{adf8}\u{c778}\u{c73c}\u{b85c} \u{b3cc}\u{c544}\u{ac00}\u{ae30}",
        de: "Zur\u{00fc}ck zu Plugins",
        fr: "Retour aux extensions",
        es: "Volver a complementos",
        pt_br: "Voltar aos plugins",
        ru: "\u{041d}\u{0430}\u{0437}\u{0430}\u{0434} \u{043a} \u{043f}\u{043b}\u{0430}\u{0433}\u{0438}\u{043d}\u{0430}\u{043c}",
    )
}

pub fn tr_message_log() -> &'static str {
    tr_lang!(
        en: "Message Log",
        zh_tw: "\u{8a0a}\u{606f}\u{7d00}\u{9304}",
        zh_cn: "\u{6d88}\u{606f}\u{65e5}\u{5fd7}",
        ja: "\u{30e1}\u{30c3}\u{30bb}\u{30fc}\u{30b8}\u{30ed}\u{30b0}",
        ko: "\u{ba54}\u{c2dc}\u{c9c0} \u{b85c}\u{adf8}",
        de: "Nachrichtenprotokoll",
        fr: "Journal des messages",
        es: "Registro de mensajes",
        pt_br: "Registro de mensagens",
        ru: "\u{0416}\u{0443}\u{0440}\u{043d}\u{0430}\u{043b} \u{0441}\u{043e}\u{043e}\u{0431}\u{0449}\u{0435}\u{043d}\u{0438}\u{0439}",
    )
}

pub fn tr_edit_history() -> &'static str {
    tr_lang!(
        en: "Edit History",
        zh_tw: "\u{7de8}\u{8f2f}\u{6b77}\u{53f2}",
        zh_cn: "\u{7f16}\u{8f91}\u{5386}\u{53f2}",
        ja: "\u{7de8}\u{96c6}\u{5c65}\u{6b74}",
        ko: "\u{c218}\u{c815} \u{ae30}\u{b85d}",
        de: "Bearbeitungsverlauf",
        fr: "Historique des modifications",
        es: "Historial de ediciones",
        pt_br: "Hist\u{00f3}rico de edi\u{00e7}\u{00f5}es",
        ru: "\u{0418}\u{0441}\u{0442}\u{043e}\u{0440}\u{0438}\u{044f} \u{0438}\u{0437}\u{043c}\u{0435}\u{043d}\u{0435}\u{043d}\u{0438}\u{0439}",
    )
}

pub fn tr_deleted() -> &'static str {
    tr_lang!(
        en: "Deleted",
        zh_tw: "\u{5df2}\u{522a}\u{9664}",
        zh_cn: "\u{5df2}\u{5220}\u{9664}",
        ja: "\u{524a}\u{9664}\u{6e08}\u{307f}",
        ko: "\u{c0ad}\u{c81c}\u{b428}",
        de: "Gel\u{00f6}scht",
        fr: "Supprim\u{00e9}s",
        es: "Eliminados",
        pt_br: "Exclu\u{00ed}dos",
        ru: "\u{0423}\u{0434}\u{0430}\u{043b}\u{0451}\u{043d}\u{043d}\u{044b}\u{0435}",
    )
}

pub fn tr_edited() -> &'static str {
    tr_lang!(
        en: "Edited",
        zh_tw: "\u{5df2}\u{7de8}\u{8f2f}",
        zh_cn: "\u{5df2}\u{7f16}\u{8f91}",
        ja: "\u{7de8}\u{96c6}\u{6e08}\u{307f}",
        ko: "\u{c218}\u{c815}\u{b428}",
        de: "Bearbeitet",
        fr: "Modifi\u{00e9}s",
        es: "Editados",
        pt_br: "Editados",
        ru: "\u{0418}\u{0437}\u{043c}\u{0435}\u{043d}\u{0451}\u{043d}\u{043d}\u{044b}\u{0435}",
    )
}

pub fn tr_clear_all_logs() -> &'static str {
    tr_lang!(
        en: "Clear All Logs",
        zh_tw: "\u{6e05}\u{9664}\u{6240}\u{6709}\u{7d00}\u{9304}",
        zh_cn: "\u{6e05}\u{9664}\u{6240}\u{6709}\u{65e5}\u{5fd7}",
        ja: "\u{3059}\u{3079}\u{3066}\u{306e}\u{30ed}\u{30b0}\u{3092}\u{524a}\u{9664}",
        ko: "\u{baa8}\u{b4e0} \u{b85c}\u{adf8} \u{c9c0}\u{c6b0}\u{ae30}",
        de: "Alle Protokolle l\u{00f6}schen",
        fr: "Effacer tous les journaux",
        es: "Borrar todos los registros",
        pt_br: "Limpar todos os registros",
        ru: "\u{041e}\u{0447}\u{0438}\u{0441}\u{0442}\u{0438}\u{0442}\u{044c} \u{0432}\u{0441}\u{0435} \u{043b}\u{043e}\u{0433}\u{0438}",
    )
}

pub fn tr_no_logged_msgs() -> &'static str {
    tr_lang!(
        en: "No logged messages yet",
        zh_tw: "\u{5c1a}\u{7121}\u{5df2}\u{7d00}\u{9304}\u{7684}\u{8a0a}\u{606f}",
        zh_cn: "\u{6682}\u{65e0}\u{5df2}\u{8bb0}\u{5f55}\u{7684}\u{6d88}\u{606f}",
        ja: "\u{8a18}\u{9332}\u{3055}\u{308c}\u{305f}\u{30e1}\u{30c3}\u{30bb}\u{30fc}\u{30b8}\u{306f}\u{307e}\u{3060}\u{3042}\u{308a}\u{307e}\u{305b}\u{3093}",
        ko: "\u{c544}\u{c9c1} \u{ae30}\u{b85d}\u{b41c} \u{ba54}\u{c2dc}\u{c9c0}\u{ac00} \u{c5c6}\u{c2b5}\u{b2c8}\u{b2e4}",
        de: "Noch keine protokollierten Nachrichten",
        fr: "Aucun message enregistr\u{00e9}",
        es: "Sin mensajes registrados a\u{00fa}n",
        pt_br: "Nenhuma mensagem registrada ainda",
        ru: "\u{041f}\u{043e}\u{043a}\u{0430} \u{043d}\u{0435}\u{0442} \u{0437}\u{0430}\u{043f}\u{0438}\u{0441}\u{0430}\u{043d}\u{043d}\u{044b}\u{0445} \u{0441}\u{043e}\u{043e}\u{0431}\u{0449}\u{0435}\u{043d}\u{0438}\u{0439}",
    )
}

pub fn tr_no_edited_msgs() -> &'static str {
    tr_lang!(
        en: "No edited messages recorded yet",
        zh_tw: "\u{5c1a}\u{7121}\u{5df2}\u{7d00}\u{9304}\u{7684}\u{7de8}\u{8f2f}\u{8a0a}\u{606f}",
        zh_cn: "\u{6682}\u{65e0}\u{5df2}\u{8bb0}\u{5f55}\u{7684}\u{7f16}\u{8f91}\u{6d88}\u{606f}",
        ja: "\u{7de8}\u{96c6}\u{3055}\u{308c}\u{305f}\u{30e1}\u{30c3}\u{30bb}\u{30fc}\u{30b8}\u{306f}\u{307e}\u{3060}\u{3042}\u{308a}\u{307e}\u{305b}\u{3093}",
        ko: "\u{c544}\u{c9c1} \u{c218}\u{c815}\u{b41c} \u{ba54}\u{c2dc}\u{c9c0}\u{ac00} \u{c5c6}\u{c2b5}\u{b2c8}\u{b2e4}",
        de: "Noch keine bearbeiteten Nachrichten",
        fr: "Aucun message modifi\u{00e9} enregistr\u{00e9}",
        es: "Sin mensajes editados a\u{00fa}n",
        pt_br: "Nenhuma mensagem editada registrada ainda",
        ru: "\u{041f}\u{043e}\u{043a}\u{0430} \u{043d}\u{0435}\u{0442} \u{0438}\u{0437}\u{043c}\u{0435}\u{043d}\u{0451}\u{043d}\u{043d}\u{044b}\u{0445} \u{0441}\u{043e}\u{043e}\u{0431}\u{0449}\u{0435}\u{043d}\u{0438}\u{0439}",
    )
}

pub fn tr_remove() -> &'static str {
    tr_lang!(
        en: "Remove",
        zh_tw: "\u{79fb}\u{9664}",
        zh_cn: "\u{79fb}\u{9664}",
        ja: "\u{524a}\u{9664}",
        ko: "\u{c81c}\u{ac70}",
        de: "Entfernen",
        fr: "Supprimer",
        es: "Eliminar",
        pt_br: "Remover",
        ru: "\u{0423}\u{0434}\u{0430}\u{043b}\u{0438}\u{0442}\u{044c}",
    )
}

// --- Logging tab ---

pub fn tr_enable_file_logging() -> &'static str {
    tr_lang!(
        en: "Enable File Logging",
        zh_tw: "\u{555f}\u{7528}\u{6a94}\u{6848}\u{65e5}\u{8a8c}",
        zh_cn: "\u{542f}\u{7528}\u{6587}\u{4ef6}\u{65e5}\u{5fd7}",
        ja: "\u{30d5}\u{30a1}\u{30a4}\u{30eb}\u{30ed}\u{30b0}\u{3092}\u{6709}\u{52b9}\u{5316}",
        ko: "\u{d30c}\u{c77c} \u{b85c}\u{ae45} \u{d65c}\u{c131}\u{d654}",
        de: "Datei-Protokollierung aktivieren",
        fr: "Activer la journalisation fichier",
        es: "Activar registro en archivo",
        pt_br: "Ativar registro em arquivo",
        ru: "\u{0412}\u{043a}\u{043b}\u{044e}\u{0447}\u{0438}\u{0442}\u{044c} \u{043b}\u{043e}\u{0433}\u{0438}\u{0440}\u{043e}\u{0432}\u{0430}\u{043d}\u{0438}\u{0435} \u{0432} \u{0444}\u{0430}\u{0439}\u{043b}",
    )
}

pub fn tr_include_payload_previews() -> &'static str {
    tr_lang!(
        en: "Include Redacted Payload Previews",
        zh_tw: "\u{5305}\u{542b}\u{53bb}\u{654f}\u{5f8c}\u{7684}\u{8ca0}\u{8f09}\u{9810}\u{89bd}",
        zh_cn: "\u{5305}\u{542b}\u{8131}\u{654f}\u{540e}\u{7684}\u{8f7d}\u{8377}\u{9884}\u{89c8}",
        ja: "\u{30de}\u{30b9}\u{30af}\u{6e08}\u{307f}\u{30da}\u{30a4}\u{30ed}\u{30fc}\u{30c9}\u{3092}\u{542b}\u{3081}\u{308b}",
        ko: "\u{b9c8}\u{c2a4}\u{d0b9}\u{b41c} \u{d398}\u{c774}\u{b85c}\u{b4dc} \u{bbf8}\u{b9ac}\u{bcf4}\u{ae30} \u{d3ec}\u{d568}",
        de: "Geschw\u{00e4}rzte Payload-Vorschauen einschlie\u{00df}en",
        fr: "Inclure les aper\u{00e7}us de requ\u{00ea}tes masqu\u{00e9}s",
        es: "Incluir vistas previas redactadas",
        pt_br: "Incluir pr\u{00e9}vias de payload ocultas",
        ru: "\u{0412}\u{043a}\u{043b}\u{044e}\u{0447}\u{0430}\u{0442}\u{044c} \u{043e}\u{0447}\u{0438}\u{0449}\u{0435}\u{043d}\u{043d}\u{044b}\u{0435} payload",
    )
}

pub fn tr_detailed_logging() -> &'static str {
    tr_lang!(
        en: "Detailed Project-Wide Logging",
        zh_tw: "\u{8a73}\u{7d30}\u{5168}\u{5c40}\u{65e5}\u{8a8c}",
        zh_cn: "\u{8be6}\u{7ec6}\u{5168}\u{5c40}\u{65e5}\u{5fd7}",
        ja: "\u{8a73}\u{7d30}\u{30ed}\u{30b0}",
        ko: "\u{c0c1}\u{c138} \u{c804}\u{ccb4} \u{b85c}\u{ae45}",
        de: "Detaillierte Protokollierung",
        fr: "Journalisation d\u{00e9}taill\u{00e9}e",
        es: "Registro detallado",
        pt_br: "Registro detalhado",
        ru: "\u{041f}\u{043e}\u{0434}\u{0440}\u{043e}\u{0431}\u{043d}\u{043e}\u{0435} \u{043b}\u{043e}\u{0433}\u{0438}\u{0440}\u{043e}\u{0432}\u{0430}\u{043d}\u{0438}\u{0435}",
    )
}

pub fn tr_global_log_level() -> &'static str {
    tr_lang!(
        en: "Global Log Level",
        zh_tw: "\u{5168}\u{57df}\u{65e5}\u{8a8c}\u{7b49}\u{7d1a}",
        zh_cn: "\u{5168}\u{5c40}\u{65e5}\u{5fd7}\u{7ea7}\u{522b}",
        ja: "\u{30b0}\u{30ed}\u{30fc}\u{30d0}\u{30eb}\u{30ed}\u{30b0}\u{30ec}\u{30d9}\u{30eb}",
        ko: "\u{c804}\u{c5ed} \u{b85c}\u{adf8} \u{c218}\u{c900}",
        de: "Globales Log-Level",
        fr: "Niveau de journalisation global",
        es: "Nivel global de registro",
        pt_br: "N\u{00ed}vel global de registro",
        ru: "\u{0413}\u{043b}\u{043e}\u{0431}\u{0430}\u{043b}\u{044c}\u{043d}\u{044b}\u{0439} \u{0443}\u{0440}\u{043e}\u{0432}\u{0435}\u{043d}\u{044c}",
    )
}

pub fn tr_log_controls() -> &'static str {
    tr_lang!(
        en: "Log Controls",
        zh_tw: "\u{65e5}\u{8a8c}\u{63a7}\u{5236}",
        zh_cn: "\u{65e5}\u{5fd7}\u{63a7}\u{5236}",
        ja: "\u{30ed}\u{30b0}\u{64cd}\u{4f5c}",
        ko: "\u{b85c}\u{adf8} \u{c81c}\u{c5b4}",
        de: "Protokollsteuerung",
        fr: "Contr\u{00f4}les des journaux",
        es: "Controles de registro",
        pt_br: "Controles de registro",
        ru: "\u{0423}\u{043f}\u{0440}\u{0430}\u{0432}\u{043b}\u{0435}\u{043d}\u{0438}\u{0435} \u{043b}\u{043e}\u{0433}\u{0430}\u{043c}\u{0438}",
    )
}

pub fn tr_open_settings_folder() -> &'static str {
    tr_lang!(
        en: "Open Settings Folder",
        zh_tw: "\u{958b}\u{555f}\u{8a2d}\u{5b9a}\u{8cc7}\u{6599}\u{593e}",
        zh_cn: "\u{6253}\u{5f00}\u{8bbe}\u{7f6e}\u{6587}\u{4ef6}\u{5939}",
        ja: "\u{8a2d}\u{5b9a}\u{30d5}\u{30a9}\u{30eb}\u{30c0}\u{3092}\u{958b}\u{304f}",
        ko: "\u{c124}\u{c815} \u{d3f4}\u{b354} \u{c5f4}\u{ae30}",
        de: "Einstellungsordner \u{00f6}ffnen",
        fr: "Ouvrir le dossier des param\u{00e8}tres",
        es: "Abrir carpeta de ajustes",
        pt_br: "Abrir pasta de configura\u{00e7}\u{00f5}es",
        ru: "\u{041e}\u{0442}\u{043a}\u{0440}\u{044b}\u{0442}\u{044c} \u{043f}\u{0430}\u{043f}\u{043a}\u{0443} \u{043d}\u{0430}\u{0441}\u{0442}\u{0440}\u{043e}\u{0435}\u{043a}",
    )
}

pub fn tr_show_log_paths() -> &'static str {
    tr_lang!(
        en: "Show Log Paths",
        zh_tw: "\u{986f}\u{793a}\u{65e5}\u{8a8c}\u{8def}\u{5f91}",
        zh_cn: "\u{663e}\u{793a}\u{65e5}\u{5fd7}\u{8def}\u{5f84}",
        ja: "\u{30ed}\u{30b0}\u{30d1}\u{30b9}\u{3092}\u{8868}\u{793a}",
        ko: "\u{b85c}\u{adf8} \u{acbd}\u{b85c} \u{bcf4}\u{ae30}",
        de: "Protokollpfade anzeigen",
        fr: "Afficher les chemins de log",
        es: "Mostrar rutas de registro",
        pt_br: "Mostrar caminhos de log",
        ru: "\u{041f}\u{043e}\u{043a}\u{0430}\u{0437}\u{0430}\u{0442}\u{044c} \u{043f}\u{0443}\u{0442}\u{0438} \u{043b}\u{043e}\u{0433}\u{043e}\u{0432}",
    )
}

pub fn tr_reset_logging_defaults() -> &'static str {
    tr_lang!(
        en: "Reset Logging Defaults",
        zh_tw: "\u{91cd}\u{8a2d}\u{65e5}\u{8a8c}\u{9810}\u{8a2d}\u{503c}",
        zh_cn: "\u{91cd}\u{7f6e}\u{65e5}\u{5fd7}\u{9ed8}\u{8ba4}\u{503c}",
        ja: "\u{30ed}\u{30b0}\u{8a2d}\u{5b9a}\u{3092}\u{521d}\u{671f}\u{5316}",
        ko: "\u{b85c}\u{adf8} \u{ae30}\u{bcf8}\u{ac12} \u{cd08}\u{ae30}\u{d654}",
        de: "Protokolleinstellungen zur\u{00fc}cksetzen",
        fr: "R\u{00e9}initialiser la journalisation",
        es: "Restablecer registro",
        pt_br: "Restaurar padr\u{00f5}es de log",
        ru: "\u{0421}\u{0431}\u{0440}\u{043e}\u{0441}\u{0438}\u{0442}\u{044c} \u{043b}\u{043e}\u{0433}\u{0438}\u{0440}\u{043e}\u{0432}\u{0430}\u{043d}\u{0438}\u{0435}",
    )
}

// --- MCP Tabs ---

pub fn tr_mcp_server() -> &'static str {
    tr_lang!(
        en: "MCP Server",
        zh_tw: "MCP \u{4f3a}\u{670d}\u{5668}",
        zh_cn: "MCP \u{670d}\u{52a1}\u{5668}",
        ja: "MCP \u{30b5}\u{30fc}\u{30d0}\u{30fc}",
        ko: "MCP \u{c11c}\u{bc84}",
        de: "MCP-Server",
        fr: "Serveur MCP",
        es: "Servidor MCP",
        pt_br: "Servidor MCP",
        ru: "\u{0421}\u{0435}\u{0440}\u{0432}\u{0435}\u{0440} MCP",
    )
}

pub fn tr_start_server() -> &'static str {
    tr_lang!(
        en: "Start Server",
        zh_tw: "\u{555f}\u{52d5}\u{4f3a}\u{670d}\u{5668}",
        zh_cn: "\u{542f}\u{52a8}\u{670d}\u{52a1}\u{5668}",
        ja: "\u{30b5}\u{30fc}\u{30d0}\u{30fc}\u{3092}\u{958b}\u{59cb}",
        ko: "\u{c11c}\u{bc84} \u{c2dc}\u{c791}",
        de: "Server starten",
        fr: "D\u{00e9}marrer le serveur",
        es: "Iniciar servidor",
        pt_br: "Iniciar servidor",
        ru: "\u{0417}\u{0430}\u{043f}\u{0443}\u{0441}\u{0442}\u{0438}\u{0442}\u{044c}",
    )
}

pub fn tr_stop_server() -> &'static str {
    tr_lang!(
        en: "Stop Server",
        zh_tw: "\u{505c}\u{6b62}\u{4f3a}\u{670d}\u{5668}",
        zh_cn: "\u{505c}\u{6b62}\u{670d}\u{52a1}\u{5668}",
        ja: "\u{30b5}\u{30fc}\u{30d0}\u{30fc}\u{3092}\u{505c}\u{6b62}",
        ko: "\u{c11c}\u{bc84} \u{c911}\u{c9c0}",
        de: "Server stoppen",
        fr: "Arr\u{00ea}ter le serveur",
        es: "Detener servidor",
        pt_br: "Parar servidor",
        ru: "\u{041e}\u{0441}\u{0442}\u{0430}\u{043d}\u{043e}\u{0432}\u{0438}\u{0442}\u{044c}",
    )
}

pub fn tr_mcp_overview() -> &'static str {
    tr_lang!(
        en: "Overview & Safety",
        zh_tw: "\u{7e3d}\u{89bd}\u{8207}\u{5b89}\u{5168}",
        zh_cn: "\u{6982}\u{89c8}\u{4e0e}\u{5b89}\u{5168}",
        ja: "\u{6982}\u{8981}\u{3068}\u{5b89}\u{5168}\u{6027}",
        ko: "\u{ac1c}\u{c694} \u{bc0f} \u{bcf4}\u{c548}",
        de: "\u{00dc}bersicht & Sicherheit",
        fr: "Aper\u{00e7}u & S\u{00e9}curit\u{00e9}",
        es: "Resumen y seguridad",
        pt_br: "Vis\u{00e3}o geral e seguran\u{00e7}a",
        ru: "\u{041e}\u{0431}\u{0437}\u{043e}\u{0440} \u{0438} \u{0431}\u{0435}\u{0437}\u{043e}\u{043f}\u{0430}\u{0441}\u{043d}\u{043e}\u{0441}\u{0442}\u{044c}",
    )
}

pub fn tr_mcp_approvals() -> &'static str {
    tr_lang!(
        en: "Approvals",
        zh_tw: "\u{5be9}\u{6838}",
        zh_cn: "\u{5ba1}\u{6279}",
        ja: "\u{627f}\u{8a8d}",
        ko: "\u{c2b9}\u{c778}",
        de: "Freigaben",
        fr: "Approbations",
        es: "Aprobaciones",
        pt_br: "Aprova\u{00e7}\u{00f5}es",
        ru: "\u{041e}\u{0434}\u{043e}\u{0431}\u{0440}\u{0435}\u{043d}\u{0438}\u{044f}",
    )
}

pub fn tr_mcp_tools() -> &'static str {
    tr_lang!(
        en: "Tools",
        zh_tw: "\u{5de5}\u{5177}",
        zh_cn: "\u{5de5}\u{5177}",
        ja: "\u{30c4}\u{30fc}\u{30eb}",
        ko: "\u{b3c4}\u{ad6c}",
        de: "Werkzeuge",
        fr: "Outils",
        es: "Herramientas",
        pt_br: "Ferramentas",
        ru: "\u{0418}\u{043d}\u{0441}\u{0442}\u{0440}\u{0443}\u{043c}\u{0435}\u{043d}\u{0442}\u{044b}",
    )
}

pub fn tr_mcp_audit() -> &'static str {
    tr_lang!(
        en: "Audit & Catalog",
        zh_tw: "\u{7a3d}\u{6838}\u{8207}\u{76ee}\u{9304}",
        zh_cn: "\u{5ba1}\u{8ba1}\u{4e0e}\u{76ee}\u{5f55}",
        ja: "\u{76e3}\u{67fb}\u{3068}\u{30ab}\u{30bf}\u{30ed}\u{30b0}",
        ko: "\u{ac10}\u{c0ac} \u{bc0f} \u{ce74}\u{d0c8}\u{b85c}\u{adf8}",
        de: "Audit & Katalog",
        fr: "Audit & Catalogue",
        es: "Auditor\u{00ed}a y cat\u{00e1}logo",
        pt_br: "Auditoria e cat\u{00e1}logo",
        ru: "\u{0410}\u{0443}\u{0434}\u{0438}\u{0442} \u{0438} \u{043a}\u{0430}\u{0442}\u{0430}\u{043b}\u{043e}\u{0433}",
    )
}

pub fn tr_approve() -> &'static str {
    tr_lang!(
        en: "Approve",
        zh_tw: "\u{6838}\u{51c6}",
        zh_cn: "\u{6279}\u{51c6}",
        ja: "\u{627f}\u{8a8d}",
        ko: "\u{c2b9}\u{c778}",
        de: "Genehmigen",
        fr: "Approuver",
        es: "Aprobar",
        pt_br: "Aprovar",
        ru: "\u{041e}\u{0434}\u{043e}\u{0431}\u{0440}\u{0438}\u{0442}\u{044c}",
    )
}

pub fn tr_deny() -> &'static str {
    tr_lang!(
        en: "Deny",
        zh_tw: "\u{62d2}\u{7d55}",
        zh_cn: "\u{62d2}\u{7edd}",
        ja: "\u{62d2}\u{5426}",
        ko: "\u{ac70}\u{bd80}",
        de: "Ablehnen",
        fr: "Refuser",
        es: "Denegar",
        pt_br: "Negar",
        ru: "\u{041e}\u{0442}\u{043a}\u{043b}\u{043e}\u{043d}\u{0438}\u{0442}\u{044c}",
    )
}

pub fn tr_clear() -> &'static str {
    tr_lang!(
        en: "Clear",
        zh_tw: "\u{6e05}\u{9664}",
        zh_cn: "\u{6e05}\u{9664}",
        ja: "\u{30af}\u{30ea}\u{30a2}",
        ko: "\u{c9c0}\u{c6b0}\u{ae30}",
        de: "Leeren",
        fr: "Effacer",
        es: "Limpiar",
        pt_br: "Limpar",
        ru: "\u{041e}\u{0447}\u{0438}\u{0441}\u{0442}\u{0438}\u{0442}\u{044c}",
    )
}

pub fn tr_add() -> &'static str {
    tr_lang!(
        en: "Add",
        zh_tw: "\u{65b0}\u{589e}",
        zh_cn: "\u{6dfb}\u{52a0}",
        ja: "\u{8ffd}\u{52a0}",
        ko: "\u{cd94}\u{ac00}",
        de: "Hinzuf\u{00fc}gen",
        fr: "Ajouter",
        es: "A\u{00f1}adir",
        pt_br: "Adicionar",
        ru: "\u{0414}\u{043e}\u{0431}\u{0430}\u{0432}\u{0438}\u{0442}\u{044c}",
    )
}

pub fn tr_enable_all() -> &'static str {
    tr_lang!(
        en: "Enable All",
        zh_tw: "\u{5168}\u{90e8}\u{555f}\u{7528}",
        zh_cn: "\u{5168}\u{90e8}\u{542f}\u{7528}",
        ja: "\u{3059}\u{3079}\u{3066}\u{6709}\u{52b9}\u{5316}",
        ko: "\u{baa8}\u{b450} \u{d65c}\u{c131}\u{d654}",
        de: "Alle aktivieren",
        fr: "Tout activer",
        es: "Activar todo",
        pt_br: "Ativar tudo",
        ru: "\u{0412}\u{043a}\u{043b}\u{044e}\u{0447}\u{0438}\u{0442}\u{044c} \u{0432}\u{0441}\u{0435}",
    )
}

pub fn tr_disable_all() -> &'static str {
    tr_lang!(
        en: "Disable All",
        zh_tw: "\u{5168}\u{90e8}\u{505c}\u{7528}",
        zh_cn: "\u{5168}\u{90e8}\u{7981}\u{7528}",
        ja: "\u{3059}\u{3079}\u{3066}\u{7121}\u{52b9}\u{5316}",
        ko: "\u{baa8}\u{b450} \u{be44}\u{d65c}\u{c131}\u{d654}",
        de: "Alle deaktivieren",
        fr: "Tout d\u{00e9}sactiver",
        es: "Desactivar todo",
        pt_br: "Desativar tudo",
        ru: "\u{041e}\u{0442}\u{043a}\u{043b}\u{044e}\u{0447}\u{0438}\u{0442}\u{044c} \u{0432}\u{0441}\u{0435}",
    )
}

pub fn tr_expand_all() -> &'static str {
    tr_lang!(
        en: "Expand All",
        zh_tw: "\u{5168}\u{90e8}\u{5c55}\u{958b}",
        zh_cn: "\u{5168}\u{90e8}\u{5c55}\u{5f00}",
        ja: "\u{3059}\u{3079}\u{3066}\u{5c55}\u{958b}",
        ko: "\u{baa8}\u{b450} \u{d3bc}\u{ce58}\u{ae30}",
        de: "Alle erweitern",
        fr: "Tout d\u{00e9}plier",
        es: "Expandir todo",
        pt_br: "Expandir tudo",
        ru: "\u{0420}\u{0430}\u{0437}\u{0432}\u{0435}\u{0440}\u{043d}\u{0443}\u{0442}\u{044c} \u{0432}\u{0441}\u{0435}",
    )
}

pub fn tr_collapse_all() -> &'static str {
    tr_lang!(
        en: "Collapse All",
        zh_tw: "\u{5168}\u{90e8}\u{6536}\u{5408}",
        zh_cn: "\u{5168}\u{90e8}\u{6298}\u{53e0}",
        ja: "\u{3059}\u{3079}\u{3066}\u{6298}\u{308a}\u{305f}\u{305f}\u{3080}",
        ko: "\u{baa8}\u{b450} \u{c811}\u{ae30}",
        de: "Alle einklappen",
        fr: "Tout r\u{00e9}duire",
        es: "Contraer todo",
        pt_br: "Recolher tudo",
        ru: "\u{0421}\u{0432}\u{0435}\u{0440}\u{043d}\u{0443}\u{0442}\u{044c} \u{0432}\u{0441}\u{0435}",
    )
}

pub fn tr_mcp_mode() -> &'static str {
    tr_lang!(
        en: "Mode",
        zh_tw: "\u{6a21}\u{5f0f}",
        zh_cn: "\u{6a21}\u{5f0f}",
        ja: "\u{30e2}\u{30fc}\u{30c9}",
        ko: "\u{baa8}\u{b4dc}",
        de: "Modus",
        fr: "Mode",
        es: "Modo",
        pt_br: "Modo",
        ru: "\u{0420}\u{0435}\u{0436}\u{0438}\u{043c}",
    )
}

pub fn tr_mcp_read_only() -> &'static str {
    tr_lang!(
        en: "Read-Only Mode",
        zh_tw: "\u{552f}\u{8b80}\u{6a21}\u{5f0f}",
        zh_cn: "\u{53ea}\u{8bfb}\u{6a21}\u{5f0f}",
        ja: "\u{8aad}\u{307f}\u{53d6}\u{308a}\u{5c02}\u{7528}\u{30e2}\u{30fc}\u{30c9}",
        ko: "\u{c77d}\u{ae30} \u{c804}\u{c6a9} \u{baa8}\u{b4dc}",
        de: "Schreibgesch\u{00fc}tzt",
        fr: "Mode lecture seule",
        es: "Modo solo lectura",
        pt_br: "Modo somente leitura",
        ru: "\u{0420}\u{0435}\u{0436}\u{0438}\u{043c} \u{0442}\u{043e}\u{043b}\u{044c}\u{043a}\u{043e} \u{0434}\u{043b}\u{044f} \u{0447}\u{0442}\u{0435}\u{043d}\u{0438}\u{044f}",
    )
}

pub fn tr_mcp_require_approval() -> &'static str {
    tr_lang!(
        en: "Require Approval",
        zh_tw: "\u{9700}\u{8981}\u{6838}\u{51c6}",
        zh_cn: "\u{9700}\u{8981}\u{5ba1}\u{6279}",
        ja: "\u{627f}\u{8a8d}\u{304c}\u{5fc5}\u{8981}",
        ko: "\u{c2b9}\u{c778} \u{d544}\u{c694}",
        de: "Genehmigung erforderlich",
        fr: "Approbation requise",
        es: "Requiere aprobaci\u{00f3}n",
        pt_br: "Requer aprova\u{00e7}\u{00e3}o",
        ru: "\u{0422}\u{0440}\u{0435}\u{0431}\u{0443}\u{0435}\u{0442}\u{0441}\u{044f} \u{043f}\u{043e}\u{0434}\u{0442}\u{0432}\u{0435}\u{0440}\u{0436}\u{0434}\u{0435}\u{043d}\u{0438}\u{0435}",
    )
}

pub fn tr_mcp_audit_log() -> &'static str {
    tr_lang!(
        en: "Audit Log",
        zh_tw: "\u{7a3d}\u{6838}\u{8a18}\u{9304}",
        zh_cn: "\u{5ba1}\u{8ba1}\u{65e5}\u{5fd7}",
        ja: "\u{76e3}\u{67fb}\u{30ed}\u{30b0}",
        ko: "\u{ac10}\u{c0ac} \u{b85c}\u{adf8}",
        de: "\u{00dc}berwachungsprotokoll",
        fr: "Journal d'audit",
        es: "Registro de auditor\u{00ed}a",
        pt_br: "Log de auditoria",
        ru: "\u{0416}\u{0443}\u{0440}\u{043d}\u{0430}\u{043b} \u{0430}\u{0443}\u{0434}\u{0438}\u{0442}\u{0430}",
    )
}

pub fn tr_mcp_safety_controls() -> &'static str {
    tr_lang!(
        en: "Safety & Runtime Controls",
        zh_tw: "\u{5b89}\u{5168}\u{8207}\u{57f7}\u{884c}\u{671f}\u{63a7}\u{5236}",
        zh_cn: "\u{5b89}\u{5168}\u{4e0e}\u{8fd0}\u{884c}\u{65f6}\u{63a7}\u{5236}",
        ja: "\u{5b89}\u{5168}\u{6027}\u{3068}\u{30e9}\u{30f3}\u{30bf}\u{30a4}\u{30e0}\u{5236}\u{5fa1}",
        ko: "\u{c548}\u{c804} \u{bc0f} \u{b7f0}\u{d0c0}\u{c784} \u{c81c}\u{c5b4}",
        de: "Sicherheits- & Laufzeitsteuerung",
        fr: "Contr\u{00f4}les de s\u{00e9}curit\u{00e9}",
        es: "Controles de seguridad",
        pt_br: "Controles de seguran\u{00e7}a",
        ru: "\u{041a}\u{043e}\u{043d}\u{0442}\u{0440}\u{043e}\u{043b}\u{044c} \u{0431}\u{0435}\u{0437}\u{043e}\u{043f}\u{0430}\u{0441}\u{043d}\u{043e}\u{0441}\u{0442}\u{0438}",
    )
}

pub fn tr_mcp_pending_queue() -> &'static str {
    tr_lang!(
        en: "Pending Queue",
        zh_tw: "\u{5f85}\u{6838}\u{51c6}\u{4f47}\u{5217}",
        zh_cn: "\u{5f85}\u{5ba1}\u{6279}\u{961f}\u{5217}",
        ja: "\u{4fdd}\u{7559}\u{30ad}\u{30e5}\u{30fc}",
        ko: "\u{b300}\u{ae30} \u{d050}",
        de: "Warteschlange",
        fr: "File d'attente",
        es: "Cola pendiente",
        pt_br: "Fila pendente",
        ru: "\u{041e}\u{0447}\u{0435}\u{0440}\u{0435}\u{0434}\u{044c} \u{043e}\u{0436}\u{0438}\u{0434}\u{0430}\u{043d}\u{0438}\u{044f}",
    )
}

pub fn tr_mcp_no_decided_approvals() -> &'static str {
    tr_lang!(
        en: "No decided approvals yet.",
        zh_tw: "\u{5c1a}\u{7121}\u{5df2}\u{6c7a}\u{5b9a}\u{7684}\u{6838}\u{51c6}\u{8a18}\u{9304}\u{3002}",
        zh_cn: "\u{5c1a}\u{65e0}\u{5df2}\u{51b3}\u{5b9a}\u{7684}\u{5ba1}\u{6279}\u{8bb0}\u{5f55}\u{3002}",
        ja: "\u{6c7a}\u{5b9a}\u{6e08}\u{307f}\u{306e}\u{627f}\u{8a8d}\u{306f}\u{307e}\u{3060}\u{3042}\u{308a}\u{307e}\u{305b}\u{3093}\u{3002}",
        ko: "\u{c544}\u{c9c1} \u{acb0}\u{c815}\u{b41c} \u{c2b9}\u{c778}\u{c774} \u{c5c6}\u{c2b5}\u{b2c8}\u{b2e4}.",
        de: "Noch keine entschiedenen Genehmigungen.",
        fr: "Aucune approbation d\u{00e9}cid\u{00e9}e pour le moment.",
        es: "A\u{00fa}n no hay aprobaciones decididas.",
        pt_br: "Nenhuma aprova\u{00e7}\u{00e3}o decidida ainda.",
        ru: "\u{0420}\u{0435}\u{0448}\u{0435}\u{043d}\u{0438}\u{0439} \u{043f}\u{043e} \u{0437}\u{0430}\u{043f}\u{0440}\u{043e}\u{0441}\u{0430}\u{043c} \u{043f}\u{043e}\u{043a}\u{0430} \u{043d}\u{0435}\u{0442}.",
    )
}

pub fn tr_mcp_no_audit_entries() -> &'static str {
    tr_lang!(
        en: "No audit entries recorded yet.",
        zh_tw: "\u{5c1a}\u{7121}\u{7a3d}\u{6838}\u{8a18}\u{9304}\u{3002}",
        zh_cn: "\u{5c1a}\u{65e0}\u{5ba1}\u{8ba1}\u{8bb0}\u{5f55}\u{3002}",
        ja: "\u{76e3}\u{67fb}\u{30a8}\u{30f3}\u{30c8}\u{30ea}\u{306f}\u{307e}\u{3060}\u{8a18}\u{9332}\u{3055}\u{308c}\u{3066}\u{3044}\u{307e}\u{305b}\u{3093}\u{3002}",
        ko: "\u{c544}\u{c9c1} \u{ae30}\u{b85d}\u{b41c} \u{ac10}\u{c0ac} \u{d56d}\u{baa9}\u{c774} \u{c5c6}\u{c2b5}\u{b2c8}\u{b2e4}.",
        de: "Noch keine Protokolleintr\u{00e4}ge.",
        fr: "Aucune entr\u{00e9}e d'audit enregistr\u{00e9}e.",
        es: "A\u{00fa}n no hay entradas de auditor\u{00ed}a.",
        pt_br: "Nenhuma entrada de auditoria registrada ainda.",
        ru: "\u{0417}\u{0430}\u{043f}\u{0438}\u{0441}\u{0435}\u{0439} \u{0430}\u{0443}\u{0434}\u{0438}\u{0442}\u{0430} \u{043f}\u{043e}\u{043a}\u{0430} \u{043d}\u{0435}\u{0442}.",
    )
}

pub fn tr_mcp_catalog_breakdown() -> &'static str {
    tr_lang!(
        en: "Catalog & Registry Breakdown",
        zh_tw: "\u{76ee}\u{9304}\u{8207}\u{8a3b}\u{518a}\u{8868}\u{5206}\u{985e}",
        zh_cn: "\u{76ee}\u{5f55}\u{4e0e}\u{6ce8}\u{518c}\u{8868}\u{5206}\u{7c7b}",
        ja: "\u{30ab}\u{30bf}\u{30ed}\u{30b0}\u{3068}\u{30ec}\u{30b8}\u{30b9}\u{30c8}\u{30ea}\u{5185}\u{8a33}",
        ko: "\u{ce74}\u{d0c8}\u{b85c}\u{adf8} \u{bc0f} \u{b808}\u{c9c0}\u{c2a4}\u{d2b8}\u{b9ac} \u{bd84}\u{b958}",
        de: "Katalog- & Register\u{00fc}bersicht",
        fr: "R\u{00e9}partition du catalogue",
        es: "Desglose del cat\u{00e1}logo",
        pt_br: "Detalhes do cat\u{00e1}logo",
        ru: "\u{0421}\u{0442}\u{0430}\u{0442}\u{0438}\u{0441}\u{0442}\u{0438}\u{043a}\u{0430} \u{043a}\u{0430}\u{0442}\u{0430}\u{043b}\u{043e}\u{0433}\u{0430}",
    )
}

pub fn tr_donate_info() -> &'static str {
    tr_lang!(
        en: "Donate / Info",
        zh_tw: "\u{8d0a}\u{52a9} / \u{8cc7}\u{8a0a}",
        zh_cn: "\u{8d5e}\u{52a9} / \u{4fe1}\u{606f}",
        ja: "\u{5bc4}\u{4ed8} / \u{60c5}\u{5831}",
        ko: "\u{d6c4}\u{c6d0} / \u{c815}\u{bcf4}",
        de: "Spenden / Info",
        fr: "Faire un don / Infos",
        es: "Donar / Info",
        pt_br: "Doar / Info",
        ru: "\u{041f}\u{043e}\u{0434}\u{0434}\u{0435}\u{0440}\u{0436}\u{043a}\u{0430} / \u{0418}\u{043d}\u{0444}\u{043e}",
    )
}

pub fn tr_support_project() -> &'static str {
    tr_lang!(
        en: "Support the Project",
        zh_tw: "\u{652f}\u{6301}\u{672c}\u{5c08}\u{6848}",
        zh_cn: "\u{652f}\u{6301}\u{672c}\u{9879}\u{76ee}",
        ja: "\u{30d7}\u{30ed}\u{30b8}\u{30a7}\u{30af}\u{30c8}\u{3092}\u{652f}\u{63f4}",
        ko: "\u{d504}\u{b85c}\u{c81d}\u{d2b8} \u{d6c4}\u{c6d0}",
        de: "Projekt unterst\u{00fc}tzen",
        fr: "Soutenir le projet",
        es: "Apoyar el proyecto",
        pt_br: "Apoiar o projeto",
        ru: "\u{041f}\u{043e}\u{0434}\u{0434}\u{0435}\u{0440}\u{0436}\u{0430}\u{0442}\u{044c} \u{043f}\u{0440}\u{043e}\u{0435}\u{043a}\u{0442}",
    )
}

pub fn tr_support_project_desc() -> &'static str {
    tr_lang!(
        en: "Please consider supporting the development of Vencord by donating! (PhoenixVencord native port)",
        zh_tw: "\u{6b61}\u{8fce}\u{900f}\u{904e}\u{8d0a}\u{52a9}\u{652f}\u{6301} Vencord \u{958b}\u{767c}\u{ff01}(PhoenixVencord \u{539f}\u{751f}\u{79fb}\u{690d}\u{7248})",
        zh_cn: "\u{6b22}\u{8fce}\u{901a}\u{8fc7}\u{8d5e}\u{52a9}\u{652f}\u{6301} Vencord \u{5f00}\u{53d1}\u{ff01}(PhoenixVencord \u{539f}\u{751f}\u{79fb}\u{690d}\u{7248})",
        ja: "\u{5bc4}\u{4ed8}\u{306b}\u{3088}\u{308b} Vencord \u{306e}\u{958b}\u{767a}\u{652f}\u{63f4}\u{3092}\u{3054}\u{691c}\u{8a0e}\u{304f}\u{3060}\u{3055}\u{3044}\u{ff01}(PhoenixVencord \u{30cd}\u{30a4}\u{30c6}\u{30a3}\u{30d6}\u{79fb}\u{690d})",
        ko: "\u{d6c4}\u{c6d0}\u{c744} \u{d1b5}\u{d574} Vencord \u{ac1c}\u{bc1c}\u{c744} \u{c9c0}\u{c6d0}\u{d574} \u{c8fc}\u{c138}\u{c694}! (PhoenixVencord \u{b124}\u{c774}\u{d2f0}\u{be0c} \u{d3ec}\u{d2b8})",
        de: "Bitte erw\u{00e4}gen Sie, die Entwicklung von Vencord mit einer Spende zu unterst\u{00fc}tzen! (PhoenixVencord)",
        fr: "Merci d'envisager de soutenir le d\u{00e9}veloppement de Vencord par un don ! (Port natif PhoenixVencord)",
        es: "\u{00a1}Considera apoyar el desarrollo de Vencord con una donaci\u{00f3}n! (Port nativo PhoenixVencord)",
        pt_br: "Considere apoiar o desenvolvimento do Vencord com uma doa\u{00e7}\u{00e3}o! (Port nativo PhoenixVencord)",
        ru: "\u{041f}\u{043e}\u{0434}\u{0434}\u{0435}\u{0440}\u{0436}\u{0438}\u{0442}\u{0435} \u{0440}\u{0430}\u{0437}\u{0440}\u{0430}\u{0431}\u{043e}\u{0442}\u{043a}\u{0443} Vencord \u{043f}\u{043e}\u{0436}\u{0435}\u{0440}\u{0442}\u{0432}\u{043e}\u{0432}\u{0430}\u{043d}\u{0438}\u{0435}\u{043c}! (PhoenixVencord)",
    )
}

pub fn tr_enable_custom_css() -> &'static str {
    tr_lang!(
        en: "Enable Custom CSS",
        zh_tw: "\u{555f}\u{7528}\u{81ea}\u{8a02} CSS",
        zh_cn: "\u{542f}\u{7528}\u{81ea}\u{5b9a}\u{4e49} CSS",
        ja: "\u{30ab}\u{30b9}\u{30bf}\u{30e0} CSS \u{3092}\u{6709}\u{52b9}\u{5316}",
        ko: "\u{c0ac}\u{c6a9}\u{c790} \u{c9c0}\u{c815} CSS \u{c0ac}\u{c6a9}",
        de: "Benutzerdefiniertes CSS aktivieren",
        fr: "Activer le CSS personnalis\u{00e9}",
        es: "Activar CSS personalizado",
        pt_br: "Ativar CSS personalizado",
        ru: "\u{0412}\u{043a}\u{043b}\u{044e}\u{0447}\u{0438}\u{0442}\u{044c} \u{0441}\u{0432}\u{043e}\u{0439} CSS",
    )
}

pub fn tr_enable_custom_css_desc() -> &'static str {
    tr_lang!(
        en: "Apply your configured QuickCSS / ManaTheme overrides.",
        zh_tw: "\u{5957}\u{7528}\u{60a8}\u{8a2d}\u{5b9a}\u{7684} QuickCSS / ManaTheme \u{8986}\u{84cb}\u{6a23}\u{5f0f}\u{3002}",
        zh_cn: "\u{5e94}\u{7528}\u{60a8}\u{914d}\u{7f6e}\u{7684} QuickCSS / ManaTheme \u{8986}\u{76d6}\u{6837}\u{5f0f}\u{3002}",
        ja: "\u{8a2d}\u{5b9a}\u{3057}\u{305f} QuickCSS / ManaTheme \u{306e}\u{4e0a}\u{66f8}\u{304d}\u{3092}\u{9069}\u{7528}\u{3057}\u{307e}\u{3059}\u{3002}",
        ko: "\u{c124}\u{c815}\u{d55c} QuickCSS / ManaTheme \u{c7ac}\u{c815}\u{c758}\u{b97c} \u{c801}\u{c6a9}\u{d569}\u{b2c8}\u{b2e4}.",
        de: "Konfigurierte QuickCSS- / ManaTheme-\u{00dc}berschreibungen anwenden.",
        fr: "Appliquer vos surcharges QuickCSS / ManaTheme configur\u{00e9}es.",
        es: "Aplica tus anulaciones de QuickCSS / ManaTheme configuradas.",
        pt_br: "Aplique suas substitui\u{00e7}\u{00f5}es QuickCSS / ManaTheme configuradas.",
        ru: "\u{041f}\u{0440}\u{0438}\u{043c}\u{0435}\u{043d}\u{0438}\u{0442}\u{044c} \u{043d}\u{0430}\u{0441}\u{0442}\u{0440}\u{043e}\u{0439}\u{043a}\u{0438} QuickCSS / ManaTheme.",
    )
}

pub fn tr_block_analytics() -> &'static str {
    tr_lang!(
        en: "Block Discord Analytics",
        zh_tw: "\u{5c01}\u{9396} Discord \u{5206}\u{6790}\u{8ffd}\u{8e64}",
        zh_cn: "\u{5c4f}\u{853d} Discord \u{5206}\u{6790}\u{8ffd}\u{8e2a}",
        ja: "Discord \u{306e}\u{5206}\u{6790}\u{3092}\u{30d6}\u{30ed}\u{30c3}\u{30af}",
        ko: "Discord \u{bd84}\u{c11d} \u{cc28}\u{b2e8}",
        de: "Discord-Analysen blockieren",
        fr: "Bloquer les analyses Discord",
        es: "Bloquear an\u{00e1}lisis de Discord",
        pt_br: "Bloquear an\u{00e1}lises do Discord",
        ru: "\u{0411}\u{043b}\u{043e}\u{043a}\u{0438}\u{0440}\u{043e}\u{0432}\u{0430}\u{0442}\u{044c} \u{0430}\u{043d}\u{0430}\u{043b}\u{0438}\u{0442}\u{0438}\u{043a}\u{0443} Discord",
    )
}

pub fn tr_block_analytics_desc() -> &'static str {
    tr_lang!(
        en: "Block Discord's tracking analytics (/science). Disable this if you want badges to track your progress.",
        zh_tw: "\u{5c01}\u{9396} Discord \u{8ffd}\u{8e64}\u{5206}\u{6790} (/science)\u{3002}\u{82e5}\u{9700}\u{8b93}\u{5fbd}\u{7ae0}\u{8a18}\u{9304}\u{9032}\u{5ea6}\u{8acb}\u{95dc}\u{9589}\u{6b64}\u{9805}\u{3002}",
        zh_cn: "\u{5c4f}\u{853d} Discord \u{8ffd}\u{8e2a}\u{5206}\u{6790} (/science)\u{3002}\u{5982}\u{9700}\u{8ba9}\u{5fbd}\u{7ae0}\u{8bb0}\u{5f55}\u{8fdb}\u{5ea6}\u{8bf7}\u{5173}\u{95ed}\u{6b64}\u{9879}\u{3002}",
        ja: "Discord \u{306e}\u{8ffd}\u{8de1}\u{5206}\u{6790} (/science) \u{3092}\u{30d6}\u{30ed}\u{30c3}\u{30af}\u{3057}\u{307e}\u{3059}\u{3002}\u{30d0}\u{30c3}\u{30b8}\u{9032}\u{6357}\u{3092}\u{8a18}\u{9332}\u{3057}\u{305f}\u{3044}\u{5834}\u{5408}\u{306f}\u{7121}\u{52b9}\u{306b}\u{3057}\u{3066}\u{304f}\u{3060}\u{3055}\u{3044}\u{3002}",
        ko: "Discord \u{cd94}\u{c801} \u{bd84}\u{c11d}(/science)\u{c744} \u{cc28}\u{b2e8}\u{d569}\u{b2c8}\u{b2e4}. \u{bc30}\u{c9c0} \u{c9c4}\u{d589}\u{b3c4}\u{b97c} \u{cd94}\u{c801}\u{d558}\u{b824}\u{ba74} \u{b044}\u{c138}\u{c694}.",
        de: "Blockiert Discords Tracking-Analyse (/science). F\u{00fc}r Abzeichen-Fortschritt deaktivieren.",
        fr: "Bloque l'analyse de suivi Discord (/science). D\u{00e9}sactivez pour le suivi des badges.",
        es: "Bloquea la anal\u{00ed}tica de seguimiento de Discord (/science).",
        pt_br: "Bloqueia a an\u{00e1}lise de rastreamento do Discord (/science).",
        ru: "\u{0411}\u{043b}\u{043e}\u{043a}\u{0438}\u{0440}\u{0443}\u{0435}\u{0442} \u{0442}\u{0440}\u{0435}\u{043a}\u{0438}\u{043d}\u{0433} Discord (/science).",
    )
}

pub fn tr_allow_badge_tracking() -> &'static str {
    tr_lang!(
        en: "Allow Badge Tracking",
        zh_tw: "\u{5141}\u{8a31}\u{5fbd}\u{7ae0}\u{8ffd}\u{8e64}",
        zh_cn: "\u{5141}\u{8bb8}\u{5fbd}\u{7ae0}\u{8ffd}\u{8e2a}",
        ja: "\u{30d0}\u{30c3}\u{30b8}\u{8ffd}\u{8e64}\u{3092}\u{8a31}\u{53ef}",
        ko: "\u{bc30}\u{c9c0} \u{cd94}\u{c801} \u{d5c8}\u{c6a9}",
        de: "Abzeichen-Tracking erlauben",
        fr: "Autoriser le suivi des badges",
        es: "Permitir seguimiento de insignias",
        pt_br: "Permitir rastreamento de ins\u{00ed}gnias",
        ru: "\u{0420}\u{0430}\u{0437}\u{0440}\u{0435}\u{0448}\u{0438}\u{0442}\u{044c} \u{043e}\u{0442}\u{0441}\u{043b}\u{0435}\u{0436}\u{0438}\u{0432}\u{0430}\u{043d}\u{0438}\u{0435} \u{0437}\u{043d}\u{0430}\u{0447}\u{043a}\u{043e}\u{0432}",
    )
}

pub fn tr_allow_badge_tracking_desc() -> &'static str {
    tr_lang!(
        en: "Still send events needed for badges (hours played / streamed).",
        zh_tw: "\u{4ecd}\u{50b3}\u{9001}\u{5fbd}\u{7ae0}\u{6240}\u{9700}\u{7684}\u{4e8b}\u{4ef6}\u{ff08}\u{904a}\u{73a9} / \u{76f4}\u{64ad}\u{6642}\u{6578}\u{ff09}\u{3002}",
        zh_cn: "\u{4ecd}\u{53d1}\u{9001}\u{5fbd}\u{7ae0}\u{6240}\u{9700}\u{7684}\u{4e8b}\u{4ef6}\u{ff08}\u{6e38}\u{73a9} / \u{76f4}\u{64ad}\u{65f6}\u{957f}\u{ff09}\u{3002}",
        ja: "\u{30d0}\u{30c3}\u{30b8}\u{306b}\u{5fc5}\u{8981}\u{306a}\u{30a4}\u{30d9}\u{30f3}\u{30c8}\u{ff08}\u{30d7}\u{30ec}\u{30a4}\u{30fb}\u{914d}\u{4fe1}\u{6642}\u{9593}\u{ff09}\u{306f}\u{9001}\u{4fe1}\u{3057}\u{307e}\u{3059}\u{3002}",
        ko: "\u{bc30}\u{c9c0}\u{c5d0} \u{d544}\u{c694}\u{d55c} \u{c774}\u{bca4}\u{d2b8}(\u{d50c}\u{b808}\u{c774} / \u{bc29}\u{c1a1} \u{c2dc}\u{ac04})\u{b294} \u{acc4}\u{c18d} \u{c804}\u{c1a1}\u{d569}\u{b2c8}\u{b2e4}.",
        de: "Sendet weiterhin Events f\u{00fc}r Abzeichen (Spiel- / Streamzeit).",
        fr: "Continue d'envoyer les \u{00e9}v\u{00e9}nements n\u{00e9}cessaires aux badges.",
        es: "Sigue enviando eventos necesarios para insignias.",
        pt_br: "Continua enviando eventos necess\u{00e1}rios para ins\u{00ed}gnias.",
        ru: "\u{041e}\u{0442}\u{043f}\u{0440}\u{0430}\u{0432}\u{043b}\u{044f}\u{0442}\u{044c} \u{0441}\u{043e}\u{0431}\u{044b}\u{0442}\u{0438}\u{044f}, \u{043d}\u{0435}\u{043e}\u{0431}\u{0445}\u{043e}\u{0434}\u{0438}\u{043c}\u{044b}\u{0435} \u{0434}\u{043b}\u{044f} \u{0437}\u{043d}\u{0430}\u{0447}\u{043a}\u{043e}\u{0432}.",
    )
}

pub fn tr_backend_url() -> &'static str {
    tr_lang!(
        en: "Backend URL",
        zh_tw: "\u{5f8c}\u{7aef}\u{7db2}\u{5740}",
        zh_cn: "\u{540e}\u{7aef}\u{7f51}\u{5740}",
        ja: "\u{30d0}\u{30c3}\u{30af}\u{30a8}\u{30f3}\u{30c9} URL",
        ko: "\u{bc31}\u{c5d4}\u{b4dc} URL",
        de: "Backend-URL",
        fr: "URL du backend",
        es: "URL del backend",
        pt_br: "URL do backend",
        ru: "URL \u{0441}\u{0435}\u{0440}\u{0432}\u{0435}\u{0440}\u{0430}",
    )
}

pub fn tr_cloud_desc() -> &'static str {
    tr_lang!(
        en: "Vencord comes with a cloud integration that adds goodies like settings sync across devices. It respects your privacy, and the source code is AGPL 3.0 licensed so you can host it yourself.",
        zh_tw: "Vencord \u{5167}\u{5efa}\u{96f2}\u{7aef}\u{6574}\u{5408}\u{529f}\u{80fd}\u{ff0c}\u{53ef}\u{8de8}\u{88dd}\u{7f6e}\u{540c}\u{6b65}\u{8a2d}\u{5b9a}\u{3002}\u{63a1}\u{7528} AGPL 3.0 \u{958b}\u{6e90}\u{6388}\u{6b0a}\u{ff0c}\u{5c0a}\u{91cd}\u{96b1}\u{79c1}\u{4e26}\u{53ef}\u{81ea}\u{884c}\u{67b6}\u{8a2d}\u{3002}",
        zh_cn: "Vencord \u{5185}\u{7f6e}\u{4e91}\u{7aef}\u{96c6}\u{6210}\u{529f}\u{80fd}\u{ff0c}\u{53ef}\u{8de8}\u{8bbe}\u{5907}\u{540c}\u{6b65}\u{8bbe}\u{7f6e}\u{3002}\u{91c7}\u{7528} AGPL 3.0 \u{5f00}\u{6e90}\u{8bb8}\u{53ef}\u{ff0c}\u{5c0a}\u{91cd}\u{9690}\u{79c1}\u{5e76}\u{53ef}\u{81ea}\u{884c}\u{6258}\u{7ba1}\u{3002}",
        ja: "Vencord \u{306b}\u{306f}\u{7aef}\u{672b}\u{9593}\u{3067}\u{8a2d}\u{5b9a}\u{3092}\u{540c}\u{671f}\u{3059}\u{308b}\u{30af}\u{30e9}\u{30a6}\u{30c9}\u{9023}\u{643a}\u{304c}\u{3042}\u{308a}\u{307e}\u{3059}\u{3002}AGPL 3.0 \u{3067}\u{81ea}\u{524d}\u{30db}\u{30b9}\u{30c8}\u{3082}\u{53ef}\u{80fd}\u{3067}\u{3059}\u{3002}",
        ko: "Vencord\u{b294} \u{ae30}\u{ae30} \u{ac04} \u{c124}\u{c815} \u{b3d9}\u{ae30}\u{d654} \u{b4f1} \u{d074}\u{b77c}\u{c6b0}\u{b4dc} \u{c5f0}\u{b3d9}\u{c744} \u{c81c}\u{acf5}\u{d569}\u{b2c8}\u{b2e4}. AGPL 3.0 \u{b77c}\u{c774}\u{c120}\u{c2a4}\u{b85c} \u{c9c1}\u{c811} \u{d638}\u{c2a4}\u{d305}\u{b3c4} \u{ac00}\u{b2a5}\u{d569}\u{b2c8}\u{b2e4}.",
        de: "Vencord bietet Cloud-Integration f\u{00fc}r Einstellungs-Sync (AGPL 3.0, selbst hostbar).",
        fr: "Vencord inclut une int\u{00e9}gration cloud pour synchroniser vos param\u{00e8}tres (AGPL 3.0).",
        es: "Vencord incluye integraci\u{00f3}n en la nube para sincronizar ajustes (AGPL 3.0).",
        pt_br: "O Vencord inclui integra\u{00e7}\u{00e3}o em nuvem para sincronizar configura\u{00e7}\u{00f5}es (AGPL 3.0).",
        ru: "Vencord \u{0432}\u{043a}\u{043b}\u{044e}\u{0447}\u{0430}\u{0435}\u{0442} \u{043e}\u{0431}\u{043b}\u{0430}\u{0447}\u{043d}\u{0443}\u{044e} \u{0441}\u{0438}\u{043d}\u{0445}\u{0440}\u{043e}\u{043d}\u{0438}\u{0437}\u{0430}\u{0446}\u{0438}\u{044e} (AGPL 3.0).",
    )
}

pub fn tr_enable_settings_sync() -> &'static str {
    tr_lang!(
        en: "Enable Settings Sync",
        zh_tw: "\u{555f}\u{7528}\u{8a2d}\u{5b9a}\u{540c}\u{6b65}",
        zh_cn: "\u{542f}\u{7528}\u{8bbe}\u{7f6e}\u{540c}\u{6b65}",
        ja: "\u{8a2d}\u{5b9a}\u{540c}\u{671f}\u{3092}\u{6709}\u{52b9}\u{5316}",
        ko: "\u{c124}\u{c815} \u{b3d9}\u{ae30}\u{d654} \u{c0ac}\u{c6a9}",
        de: "Einstellungs-Sync aktivieren",
        fr: "Activer la synchro des param\u{00e8}tres",
        es: "Activar sincronizaci\u{00f3}n",
        pt_br: "Ativar sincroniza\u{00e7}\u{00e3}o",
        ru: "\u{0412}\u{043a}\u{043b}\u{044e}\u{0447}\u{0438}\u{0442}\u{044c} \u{0441}\u{0438}\u{043d}\u{0445}\u{0440}\u{043e}\u{043d}\u{0438}\u{0437}\u{0430}\u{0446}\u{0438}\u{044e}",
    )
}

pub fn tr_enable_settings_sync_desc() -> &'static str {
    tr_lang!(
        en: "Save your Vencord settings to the cloud so you can easily keep them the same on all your devices.",
        zh_tw: "\u{5c07} Vencord \u{8a2d}\u{5b9a}\u{5132}\u{5b58}\u{81f3}\u{96f2}\u{7aef}\u{ff0c}\u{65b9}\u{4fbf}\u{5728}\u{6240}\u{6709}\u{88dd}\u{7f6e}\u{9593}\u{4fdd}\u{6301}\u{4e00}\u{81f4}\u{3002}",
        zh_cn: "\u{5c06} Vencord \u{8bbe}\u{7f6e}\u{4fdd}\u{5b58}\u{5230}\u{4e91}\u{7aef}\u{ff0c}\u{65b9}\u{4fbf}\u{5728}\u{6240}\u{6709}\u{8bbe}\u{5907}\u{95f4}\u{4fdd}\u{6301}\u{4e00}\u{81f4}\u{3002}",
        ja: "Vencord \u{306e}\u{8a2d}\u{5b9a}\u{3092}\u{30af}\u{30e9}\u{30a6}\u{30c9}\u{306b}\u{4fdd}\u{5b58}\u{3057}\u{3001}\u{5168}\u{7aef}\u{672b}\u{3067}\u{5171}\u{6709}\u{3057}\u{307e}\u{3059}\u{3002}",
        ko: "Vencord \u{c124}\u{c815}\u{c744} \u{d074}\u{b77c}\u{c6b0}\u{b4dc}\u{c5d0} \u{c800}\u{c7a5}\u{d558}\u{c5ec} \u{baa8}\u{b4e0} \u{ae30}\u{ae30}\u{c5d0}\u{c11c} \u{b3d9}\u{c77c}\u{d558}\u{ac8c} \u{c720}\u{c9c0}\u{d569}\u{b2c8}\u{b2e4}.",
        de: "Speichert Vencord-Einstellungen in der Cloud f\u{00fc}r alle Ger\u{00e4}te.",
        fr: "Enregistre vos param\u{00e8}tres Vencord dans le cloud pour tous vos appareils.",
        es: "Guarda tus ajustes de Vencord en la nube para todos tus dispositivos.",
        pt_br: "Salva suas configura\u{00e7}\u{00f5}es do Vencord na nuvem para todos os dispositivos.",
        ru: "\u{0421}\u{043e}\u{0445}\u{0440}\u{0430}\u{043d}\u{044f}\u{0435}\u{0442} \u{043d}\u{0430}\u{0441}\u{0442}\u{0440}\u{043e}\u{0439}\u{043a}\u{0438} Vencord \u{0432} \u{043e}\u{0431}\u{043b}\u{0430}\u{043a}\u{0435} \u{0434}\u{043b}\u{044f} \u{0432}\u{0441}\u{0435}\u{0445} \u{0443}\u{0441}\u{0442}\u{0440}\u{043e}\u{0439}\u{0441}\u{0442}\u{0432}.",
    )
}

pub fn tr_cloud_reauth() -> &'static str {
    tr_lang!(
        en: "Reauthorise (Not yet active on Phoenix)",
        zh_tw: "\u{91cd}\u{65b0}\u{6388}\u{6b0a} (Phoenix \u{5c1a}\u{672a}\u{555f}\u{7528})",
        zh_cn: "\u{91cd}\u{65b0}\u{6388}\u{6743} (Phoenix \u{5c1a}\u{672a}\u{542f}\u{7528})",
        ja: "\u{518d}\u{8a8d}\u{8a3c} (Phoenix \u{3067}\u{306f}\u{672a}\u{5bfe}\u{5fdc})",
        ko: "\u{c7ac}\u{c778}\u{c99d} (Phoenix\u{c5d0}\u{c11c} \u{c544}\u{c9c1} \u{be44}\u{d65c}\u{c131})",
        de: "Neu autorisieren (auf Phoenix noch nicht aktiv)",
        fr: "R\u{00e9}autoriser (pas encore actif sur Phoenix)",
        es: "Reautorizar (a\u{00fa}n no activo en Phoenix)",
        pt_br: "Reautorizar (ainda n\u{00e3}o ativo no Phoenix)",
        ru: "\u{041f}\u{043e}\u{0432}\u{0442}\u{043e}\u{0440}\u{043d}\u{0430}\u{044f} \u{0430}\u{0432}\u{0442}\u{043e}\u{0440}\u{0438}\u{0437}\u{0430}\u{0446}\u{0438}\u{044f} (\u{043d}\u{0435}\u{0434}\u{043e}\u{0441}\u{0442}\u{0443}\u{043f}\u{043d}\u{043e})",
    )
}

pub fn tr_reset_cloud_data() -> &'static str {
    tr_lang!(
        en: "Reset Cloud Data",
        zh_tw: "\u{91cd}\u{8a2d}\u{96f2}\u{7aef}\u{8cc7}\u{6599}",
        zh_cn: "\u{91cd}\u{7f6e}\u{4e91}\u{7aef}\u{6570}\u{636e}",
        ja: "\u{30af}\u{30e9}\u{30a6}\u{30c9}\u{30c7}\u{30fc}\u{30bf}\u{3092}\u{30ea}\u{30bb}\u{30c3}\u{30c8}",
        ko: "\u{d074}\u{b77c}\u{c6b0}\u{b4dc} \u{b370}\u{c774}\u{d130} \u{cd08}\u{ae30}\u{d654}",
        de: "Cloud-Daten zur\u{00fc}cksetzen",
        fr: "R\u{00e9}initialiser les donn\u{00e9}es cloud",
        es: "Restablecer datos en la nube",
        pt_br: "Redefinir dados na nuvem",
        ru: "\u{0421}\u{0431}\u{0440}\u{043e}\u{0441}\u{0438}\u{0442}\u{044c} \u{043e}\u{0431}\u{043b}\u{0430}\u{0447}\u{043d}\u{044b}\u{0435} \u{0434}\u{0430}\u{043d}\u{043d}\u{044b}\u{0435}",
    )
}

pub fn tr_delete_cloud_settings() -> &'static str {
    tr_lang!(
        en: "Delete Settings from Cloud",
        zh_tw: "\u{5f9e}\u{96f2}\u{7aef}\u{522a}\u{9664}\u{8a2d}\u{5b9a}",
        zh_cn: "\u{4ece}\u{4e91}\u{7aef}\u{5220}\u{9664}\u{8bbe}\u{7f6e}",
        ja: "\u{30af}\u{30e9}\u{30a6}\u{30c9}\u{304b}\u{3089}\u{8a2d}\u{5b9a}\u{3092}\u{524a}\u{9664}",
        ko: "\u{d074}\u{b77c}\u{c6b0}\u{b4dc}\u{c5d0}\u{c11c} \u{c124}\u{c815} \u{c0ad}\u{c81c}",
        de: "Einstellungen aus Cloud l\u{00f6}schen",
        fr: "Supprimer les param\u{00e8}tres du cloud",
        es: "Eliminar ajustes de la nube",
        pt_br: "Excluir configura\u{00e7}\u{00f5}es da nuvem",
        ru: "\u{0423}\u{0434}\u{0430}\u{043b}\u{0438}\u{0442}\u{044c} \u{043d}\u{0430}\u{0441}\u{0442}\u{0440}\u{043e}\u{0439}\u{043a}\u{0438} \u{0438}\u{0437} \u{043e}\u{0431}\u{043b}\u{0430}\u{043a}\u{0430}",
    )
}

pub fn tr_delete_cloud_account() -> &'static str {
    tr_lang!(
        en: "Delete your Cloud Account",
        zh_tw: "\u{522a}\u{9664}\u{96f2}\u{7aef}\u{5e33}\u{865f}",
        zh_cn: "\u{5220}\u{9664}\u{4e91}\u{7aef}\u{8d26}\u{53f7}",
        ja: "\u{30af}\u{30e9}\u{30a6}\u{30c9}\u{30a2}\u{30ab}\u{30a6}\u{30f3}\u{30c8}\u{3092}\u{524a}\u{9664}",
        ko: "\u{d074}\u{b77c}\u{c6b0}\u{b4dc} \u{acc4}\u{c815} \u{c0ad}\u{c81c}",
        de: "Cloud-Konto l\u{00f6}schen",
        fr: "Supprimer votre compte cloud",
        es: "Eliminar cuenta en la nube",
        pt_br: "Excluir conta na nuvem",
        ru: "\u{0423}\u{0434}\u{0430}\u{043b}\u{0438}\u{0442}\u{044c} \u{043e}\u{0431}\u{043b}\u{0430}\u{0447}\u{043d}\u{044b}\u{0439} \u{0430}\u{043a}\u{043a}\u{0430}\u{0443}\u{043d}\u{0442}",
    )
}

pub fn tr_view_source_code() -> &'static str {
    tr_lang!(
        en: "View Source Code",
        zh_tw: "\u{6aa2}\u{8996}\u{539f}\u{59cb}\u{78bc}",
        zh_cn: "\u{67e5}\u{770b}\u{6e90}\u{4ee3}\u{7801}",
        ja: "\u{30bd}\u{30fc}\u{30b9}\u{30b3}\u{30fc}\u{30c9}\u{3092}\u{8868}\u{793a}",
        ko: "\u{c18c}\u{c2a4} \u{cf54}\u{b4dc} \u{bcf4}\u{ae30}",
        de: "Quellcode ansehen",
        fr: "Voir le code source",
        es: "Ver c\u{00f3}digo fuente",
        pt_br: "Ver c\u{00f3}digo-fonte",
        ru: "\u{0418}\u{0441}\u{0445}\u{043e}\u{0434}\u{043d}\u{044b}\u{0439} \u{043a}\u{043e}\u{0434}",
    )
}

// --- Extended Translations (Direct UTF-8) ---

pub fn tr_notif_section_desc() -> &'static str {
    tr_lang!(
        en: "Settings for Notifications sent by Vencord. This does NOT include Discord notifications (messages, etc)",
        zh_tw: "由 Vencord 發送的通知設定。此設定不包含 Discord 原生通知（例如私訊、伺服器訊息等）。",
        zh_cn: "由 Vencord 发送的通知设置。此设置不包含 Discord 原生通知（如私信、服务器消息等）。",
        ja: "Vencord から送信される通知の設定です。Discord の通常通知（メッセージなど）は含まれません。",
        ko: "Vencord에서 보낸 알림 설정입니다. Discord 기본 알림(메시지 등)은 포함되지 않습니다.",
        de: "Einstellungen für von Vencord gesendete Benachrichtigungen. Beinhaltet keine Discord-Nachrichten.",
        fr: "Paramètres des notifications envoyées par Vencord. Ne concerne pas les notifications Discord.",
        es: "Ajustes para notificaciones enviadas por Vencord. No incluye notificaciones nativas de Discord.",
        pt_br: "Configurações de notificações enviadas pelo Vencord. Não inclui mensagens do Discord.",
        ru: "Настройки уведомлений Vencord. Не распространяются на стандартные уведомления Discord.",
    )
}

pub fn tr_log_sw_enabled_desc() -> &'static str {
    tr_lang!(
        en: "Master switch for structured project-wide logs written to pv-loader.log.",
        zh_tw: "結構化全專案日誌的主開關，寫入 pv-loader.log。",
        zh_cn: "结构化全项目日志的主开关，写入 pv-loader.log。",
        ja: "pv-loader.log に書き込まれるプロジェクト全体の構造化ログのメインスイッチ。",
        ko: "pv-loader.log에 기록되는 프로젝트 전체 구조화 로그의 마스터 스위치입니다.",
        de: "Hauptschalter für strukturierte protokollierte Protokolle in pv-loader.log.",
        fr: "Interrupteur principal des journaux structurés écrits dans pv-loader.log.",
        es: "Interruptor maestro para registros estructurados guardados en pv-loader.log.",
        pt_br: "Interruptor mestre para registros estruturados gravados em pv-loader.log.",
        ru: "Главный переключатель структурированных логов в pv-loader.log.",
    )
}

pub fn tr_log_sw_payloads_desc() -> &'static str {
    tr_lang!(
        en: "Adds up to 512 chars of redacted REST/Gateway bodies at Trace level. Tokens, Authorization and Cookie values are always redacted.",
        zh_tw: "在 Trace 層級記錄最多 512 個字元的 REST/Gateway 酬載預覽。權杖、授權標頭與 Cookie 均會被遮罩過濾。",
        zh_cn: "在 Trace 级别记录最多 512 字符的 REST/Gateway 负载预览。令牌、授权标头与 Cookie 均会被脱敏过滤。",
        ja: "Trace レベルで最大 512 文字の REST/Gateway ペイロードを記録。トークンや Cookie は常にマスクされます。",
        ko: "Trace 수준에서 최대 512자의 REST/Gateway 페이로드를 기록합니다. 토큰과 쿠키는 항상 마스킹됩니다.",
        de: "Fügt bis zu 512 Zeichen maskierte REST/Gateway-Inhalte bei Trace hinzu. Token und Cookies werden geschwärzt.",
        fr: "Ajoute jusqu'à 512 caractères de prévisualisation au niveau Trace. Les jetons et cookies sont toujours masqués.",
        es: "Añade hasta 512 caracteres de cargas útiles en Trace. Tokens y cookies siempre se ocultan.",
        pt_br: "Adiciona até 512 caracteres no nível Trace. Tokens e cookies são sempre ocultados.",
        ru: "Добавляет до 512 символов тел REST/Gateway на уровне Trace. Токены и Cookie маскируются.",
    )
}

pub fn tr_log_master_desc() -> &'static str {
    tr_lang!(
        en: "Covers startup, config, hooks, REST, Gateway, plugins, UI/settings, context menus, modals, MessageLogger, MCP, themes, access gate, memory and crash diagnostics. Verbose categories are opt-in.",
        zh_tw: "涵蓋啟動、設定、掛鉤、REST、Gateway、外掛、介面、右鍵選單、彈窗、訊息記錄器、MCP、主題與崩潰診斷。詳細類別為選擇性開啟。",
        zh_cn: "涵盖启动、配置、钩子、REST、Gateway、插件、界面、右键菜单、弹窗、消息记录器、MCP、主题与崩溃诊断。详细类别为选择性开启。",
        ja: "起動、設定、フック、REST、Gateway、プラグイン、UI、メニュー、MessageLogger、MCP、テーマ、診断を記録します。",
        ko: "시작, 구성, 후크, REST, Gateway, 플러그인, UI, 컨텍스트 메뉴, MessageLogger, MCP, 테마 및 진단을 포함합니다.",
        de: "Umfasst Start, Konfig, Hooks, REST, Gateway, Plugins, UI, Menüs, MessageLogger, MCP, Themen und Diagnose.",
        fr: "Couvre le démarrage, la configuration, les hooks, REST, Gateway, extensions, UI, menus, MessageLogger, MCP et diagnostics.",
        es: "Cubre inicio, config, hooks, REST, Gateway, plugins, UI, menús, MessageLogger, MCP, temas y diagnóstico.",
        pt_br: "Cobre inicialização, config, hooks, REST, Gateway, plugins, UI, menus, MessageLogger, MCP, temas e diagnósticos.",
        ru: "Охватывает запуск, конфигурацию, хуки, REST, Gateway, плагины, UI, меню, MessageLogger, MCP, темы и диагностику.",
    )
}

pub fn tr_log_level_desc() -> &'static str {
    tr_lang!(
        en: "Error < Warn < Info < Debug < Trace. Info is the default; Debug/Trace enable per-event hook, chain and UI detail.",
        zh_tw: "錯誤 < 警告 < 資訊 < 除錯 < 追蹤。預設為「資訊」；「除錯/追蹤」會輸出詳細事件掛鉤與介面細節。",
        zh_cn: "错误 < 警告 < 信息 < 调试 < 追踪。默认为“信息”；“调试/追踪”将输出详细事件钩子与界面细节。",
        ja: "Error < Warn < Info < Debug < Trace。標準は Info です。Debug/Trace で詳細なイベントとUI情報が出力されます。",
        ko: "Error < Warn < Info < Debug < Trace. 기본값은 Info이며, Debug/Trace는 상세 후크 및 UI 정보를 활성화합니다.",
        de: "Error < Warn < Info < Debug < Trace. Info ist Standard; Debug/Trace aktivieren detaillierte Protokollierung.",
        fr: "Error < Warn < Info < Debug < Trace. Info est la valeur par défaut; Debug/Trace affiche les détails complets.",
        es: "Error < Warn < Info < Debug < Trace. Info es el predeterminado; Debug/Trace activan detalles avanzados.",
        pt_br: "Error < Warn < Info < Debug < Trace. Info é o padrão; Debug/Trace ativam detalhes avançados.",
        ru: "Error < Warn < Info < Debug < Trace. По умолчанию Info; Debug/Trace включают подробные события.",
    )
}

pub fn tr_log_actions_desc() -> &'static str {
    tr_lang!(
        en: "Logs are appended to PV_LOG (default: %LOCALAPPDATA%\\PhoenixVencord\\pv-loader.log). Injector and crash-watcher lines use the same file and format.",
        zh_tw: "日誌將附加寫入 PV_LOG（預設：%LOCALAPPDATA%\\PhoenixVencord\\pv-loader.log）。注入器與崩潰監視器共用同一檔案與格式。",
        zh_cn: "日志将追加写入 PV_LOG（默认：%LOCALAPPDATA%\\PhoenixVencord\\pv-loader.log）。注入器与崩溃监视器共用同一文件与格式。",
        ja: "ログは PV_LOG（既定：%LOCALAPPDATA%\\PhoenixVencord\\pv-loader.log）に出力されます。インジェクター等も同一形式です。",
        ko: "로그는 PV_LOG(기본값: %LOCALAPPDATA%\\PhoenixVencord\\pv-loader.log)에 추가됩니다. 주입기와 감시기도 동일한 형식을 사용합니다.",
        de: "Protokolle werden an PV_LOG angehängt (Standard: %LOCALAPPDATA%\\PhoenixVencord\\pv-loader.log).",
        fr: "Les journaux sont ajoutés à PV_LOG (par défaut: %LOCALAPPDATA%\\PhoenixVencord\\pv-loader.log).",
        es: "Los registros se guardan en PV_LOG (predeterminado: %LOCALAPPDATA%\\PhoenixVencord\\pv-loader.log).",
        pt_br: "Os logs são gravados em PV_LOG (padrão: %LOCALAPPDATA%\\PhoenixVencord\\pv-loader.log).",
        ru: "Логи записываются в PV_LOG (по умолчанию: %LOCALAPPDATA%\\PhoenixVencord\\pv-loader.log).",
    )
}

pub fn tr_log_categories_header() -> &'static str {
    tr_lang!(
        en: "Categories (click to cycle Inherit / Off / Error / Warn / Info / Debug / Trace)",
        zh_tw: "日誌類別（點擊循環切換 繼承 / 關閉 / 錯誤 / 警告 / 資訊 / 除錯 / 追蹤）",
        zh_cn: "日志类别（点击循环切换 继承 / 关闭 / 错误 / 警告 / 信息 / 调试 / 追踪）",
        ja: "カテゴリ別設定（クリックで 継承 / 無効 / Error / Warn / Info / Debug / Trace を切替）",
        ko: "카테고리별 설정 (클릭하여 상속 / 끄기 / Error / Warn / Info / Debug / Trace 순환)",
        de: "Kategorien (Klicken zum Umschalten: Erben / Aus / Error / Warn / Info / Debug / Trace)",
        fr: "Catégories (Cliquer pour faire défiler : Hériter / Désactivé / Error / Warn / Info / Debug / Trace)",
        es: "Categorías (Clic para alternar: Heredar / Desactivado / Error / Warn / Info / Debug / Trace)",
        pt_br: "Categorias (Clique para alternar: Herdar / Desativado / Error / Warn / Info / Debug / Trace)",
        ru: "Категории (клик для переключения: Наследовать / Выкл / Error / Warn / Info / Debug / Trace)",
    )
}

pub fn tr_notif_pos_desc(is_always_desktop: bool) -> &'static str {
    if is_always_desktop {
        tr_lang!(
            en: "Position is managed by Windows when Always use Desktop notifications is selected.",
            zh_tw: "當選取「總是使用桌面通知」時，通知顯示位置由 Windows 系統管理。",
            zh_cn: "当勾选“总是使用桌面通知”时，通知显示位置由 Windows 系统统一管理。",
            ja: "「常にデスクトップ通知を使用」が有効な場合、表示位置は Windows によって管理されます。",
            ko: "'항상 데스크톱 알림 사용'을 선택하면 위치가 Windows에 의해 관리됩니다.",
            de: "Die Position wird von Windows verwaltet, wenn 'Immer Desktop-Benachrichtigungen verwenden' aktiv ist.",
            fr: "La position est gérée par Windows lorsque les notifications bureau permanentes sont actives.",
            es: "La posición es gestionada por Windows cuando se usa siempre notificaciones de escritorio.",
            pt_br: "A posição é gerenciada pelo Windows quando 'Sempre usar notificações de desktop' está ativo.",
            ru: "Позиция управляется Windows при включенном режиме 'Всегда системные уведомления'.",
        )
    } else {
        tr_lang!(
            en: "Corner of the Discord window where Vencord in-app notifications appear.",
            zh_tw: "Vencord 應用程式內通知在 Discord 視窗角落顯示的位置。",
            zh_cn: "Vencord 应用内通知在 Discord 窗口角落显示的位置。",
            ja: "Vencord のアプリ内通知が表示される Discord ウィンドウの隅の位置です。",
            ko: "Vencord 인앱 알림이 표시될 Discord 창의 모서리 위치입니다.",
            de: "Ecke des Discord-Fensters, in der Vencord-In-App-Benachrichtigungen erscheinen.",
            fr: "Coin de la fenêtre Discord où s'affichent les notifications intégrées Vencord.",
            es: "Esquina de la ventana de Discord donde aparecen las notificaciones de Vencord.",
            pt_br: "Canto da janela do Discord onde as notificações do Vencord aparecem.",
            ru: "Угол окна Discord, в котором отображаются встроенные уведомления Vencord.",
        )
    }
}

pub fn tr_notif_timeout_never() -> &'static str {
    tr_lang!(
        en: "Never (0s)",
        zh_tw: "從不關閉 (0秒)",
        zh_cn: "永不关闭 (0秒)",
        ja: "自動で閉じない (0秒)",
        ko: "닫지 않음 (0초)",
        de: "Nie (0s)",
        fr: "Jamais (0s)",
        es: "Nunca (0s)",
        pt_br: "Nunca (0s)",
        ru: "Никогда (0с)",
    )
}

pub fn tr_notif_dismiss_desc() -> &'static str {
    tr_lang!(
        en: "Set to 0s to never automatically dismiss in-app notifications.",
        zh_tw: "設為 0 秒以永遠不自動關閉應用程式內通知。",
        zh_cn: "设为 0 秒以永不自动关闭应用内通知。",
        ja: "0 秒に設定するとアプリ内通知が自動で消去されなくなります。",
        ko: "0초로 설정하면 인앱 알림이 자동으로 닫히지 않습니다.",
        de: "Auf 0s setzen, um In-App-Benachrichtigungen nie automatisch zu schließen.",
        fr: "Définir sur 0s pour ne jamais fermer automatiquement les notifications intégrées.",
        es: "Configura a 0s para no cerrar automáticamente las notificaciones de la app.",
        pt_br: "Defina como 0s para nunca fechar automaticamente as notificações do app.",
        ru: "Установите 0с, чтобы уведомления не закрывались автоматически.",
    )
}

pub fn tr_notif_limit_disabled() -> &'static str {
    tr_lang!(
        en: "Disabled (0)",
        zh_tw: "停用記錄 (0)",
        zh_cn: "禁用记录 (0)",
        ja: "無効 (0)",
        ko: "비활성화 (0)",
        de: "Deaktiviert (0)",
        fr: "Désactivé (0)",
        es: "Desactivado (0)",
        pt_br: "Desativado (0)",
        ru: "Отключено (0)",
    )
}

pub fn tr_notif_limit_unlimited() -> &'static str {
    tr_lang!(
        en: "Unlimited (200+)",
        zh_tw: "無限制 (200+)",
        zh_cn: "无限制 (200+)",
        ja: "無制限 (200+)",
        ko: "무제한 (200+)",
        de: "Unbegrenzt (200+)",
        fr: "Illimité (200+)",
        es: "Ilimitado (200+)",
        pt_br: "Ilimitado (200+)",
        ru: "Без ограничений (200+)",
    )
}

pub fn tr_notif_unlimited_badge() -> &'static str {
    tr_lang!(
        en: "Unlimited",
        zh_tw: "無限制",
        zh_cn: "无限制",
        ja: "無制限",
        ko: "무제한",
        de: "Unbegrenzt",
        fr: "Illimité",
        es: "Ilimitado",
        pt_br: "Ilimitado",
        ru: "Без ограничений",
    )
}

pub fn tr_notif_limit_desc() -> &'static str {
    tr_lang!(
        en: "Maximum notifications retained in the Notification Log. Set to 0 to disable or Unlimited to keep all.",
        zh_tw: "通知記錄中最多保留的通知數量。設為 0 可停用記錄，或設為「無限制」保留全部。",
        zh_cn: "通知日志中最多保留的通知条数。设为 0 可禁用记录，或设为“无限制”保留全部。",
        ja: "通知ログに保持する最大件数。0 で無効化、または無制限に設定できます。",
        ko: "알림 로그에 보관할 최대 알림 수입니다. 0으로 설정하면 비활성화되고, 무제한으로 모든 항목을 유지합니다.",
        de: "Maximale Anzahl gespeicherter Benachrichtigungen. 0 zum Deaktivieren oder Unbegrenzt.",
        fr: "Nombre maximal de notifications conservées dans le journal. 0 pour désactiver ou Illimité.",
        es: "Número máximo de notificaciones retenidas en el registro. 0 para desactivar o Ilimitado.",
        pt_br: "Número máximo de notificações mantidas no registro. 0 para desativar ou Ilimitado.",
        ru: "Максимум уведомлений в журнале. 0 для отключения или 'Без ограничений'.",
    )
}

pub fn tr_notif_test() -> &'static str {
    tr_lang!(
        en: "Test",
        zh_tw: "測試",
        zh_cn: "测试",
        ja: "テスト",
        ko: "테스트",
        de: "Test",
        fr: "Test",
        es: "Probar",
        pt_br: "Testar",
        ru: "Тест",
    )
}

pub fn tr_notif_empty_desc(is_disabled: bool) -> &'static str {
    if is_disabled {
        tr_lang!(
            en: "Notification Log Limit is set to 0 in Notification Settings. Increase it to record notifications.",
            zh_tw: "通知設定中的記錄上限已設為 0。請提高上限以開始記錄通知。",
            zh_cn: "通知设置中的记录上限已设为 0。请调高上限以开始记录通知。",
            ja: "通知設定でログ上限が 0 に設定されています。通知を記録するには上限を増やしてください。",
            ko: "알림 설정에서 알림 로그 제한이 0으로 설정되어 있습니다. 알림을 기록하려면 숫자를 늘리세요.",
            de: "Das Benachrichtigungsprotokoll-Limit ist auf 0 gesetzt. Erhöhe es, um Benachrichtigungen aufzuzeichnen.",
            fr: "La limite du journal est définie sur 0. Augmentez-la pour enregistrer les notifications.",
            es: "El límite de registro está en 0. Auméntalo para guardar notificaciones.",
            pt_br: "O limite de registro está definido como 0. Aumente-o para gravar notificações.",
            ru: "Лимит журнала уведомлений равен 0. Увеличьте его для сохранения уведомлений.",
        )
    } else {
        tr_lang!(
            en: "Notifications sent by PhoenixVencord plugins and system events will appear here.",
            zh_tw: "由 PhoenixVencord 外掛程式與系統事件發送的通知將會顯示於此處。",
            zh_cn: "由 PhoenixVencord 插件与系统事件发送的通知将会显示在此处。",
            ja: "PhoenixVencord プラグインやシステムから送信された通知がここに表示されます。",
            ko: "PhoenixVencord 플러그인 및 시스템 이벤트에서 보낸 알림이 여기에 표시됩니다.",
            de: "Von PhoenixVencord-Plugins und Systemereignissen gesendete Benachrichtigungen erscheinen hier.",
            fr: "Les notifications envoyées par les extensions PhoenixVencord et les événements système apparaîtront ici.",
            es: "Las notificaciones enviadas por plugins de PhoenixVencord y eventos del sistema aparecerán aquí.",
            pt_br: "As notificações enviadas por plugins do PhoenixVencord e eventos do sistema aparecerão aqui.",
            ru: "Уведомления от плагинов PhoenixVencord и системных событий появятся здесь.",
        )
    }
}

pub fn tr_ml_empty_log() -> &'static str {
    tr_lang!(
        en: "Deleted and edited messages observed during this session will appear here.",
        zh_tw: "此工作階段中觀測到的已刪除與已編輯訊息將會顯示於此處。",
        zh_cn: "此会话期间观察到的已删除和已编辑消息将会显示在此处。",
        ja: "このセッション中に検出された削除・編集されたメッセージがここに表示されます。",
        ko: "이 세션 동안 감지된 삭제 및 편집된 메시지가 여기에 표시됩니다.",
        de: "In dieser Sitzung beobachtete gelöschte und bearbeitete Nachrichten erscheinen hier.",
        fr: "Les messages supprimés et modifiés observés pendant cette session apparaîtront ici.",
        es: "Los mensajes eliminados y editados durante esta sesión aparecerán aquí.",
        pt_br: "Mensagens apagadas e editadas observadas nesta sessão aparecerão aqui.",
        ru: "Удалённые и отредактированные сообщения за эту сессию появятся здесь.",
    )
}

pub fn tr_ml_empty_edits() -> &'static str {
    tr_lang!(
        en: "When a message is edited, its version timeline will appear here for inspection.",
        zh_tw: "當訊息被編輯時，其各版本的時間軸歷史紀錄將會顯示於此處供檢視。",
        zh_cn: "当消息被编辑时，其各版本的历史记录将显示在此处供查看。",
        ja: "メッセージが編集されると、その履歴タイムラインがここに表示されます。",
        ko: "메시지가 수정되면 버전별 타임라인이 여기에 표시되어 확인할 수 있습니다.",
        de: "Wenn eine Nachricht bearbeitet wird, erscheint der Änderungsverlauf hier zur Überprüfung.",
        fr: "Lorsqu'un message est modifié, l'historique de ses versions apparaît ici.",
        es: "Cuando un mensaje se edita, su historial de versiones aparecerá aquí para revisarlo.",
        pt_br: "Quando uma mensagem é editada, o histórico de versões aparecerá aqui.",
        ru: "При редактировании сообщения здесь появится хронология его версий.",
    )
}

pub fn tr_ml_edited_messages() -> &'static str {
    tr_lang!(
        en: "Edited Messages",
        zh_tw: "已編輯的訊息",
        zh_cn: "已编辑的消息",
        ja: "編集されたメッセージ",
        ko: "편집된 메시지",
        de: "Bearbeitete Nachrichten",
        fr: "Messages modifiés",
        es: "Mensajes editados",
        pt_br: "Mensagens editadas",
        ru: "Отредактированные сообщения",
    )
}

pub fn tr_ml_version_original() -> &'static str {
    tr_lang!(
        en: "Original",
        zh_tw: "原始訊息",
        zh_cn: "原始消息",
        ja: "元メッセージ",
        ko: "원본",
        de: "Original",
        fr: "Original",
        es: "Original",
        pt_br: "Original",
        ru: "Оригинал",
    )
}

pub fn tr_ml_version_edit(idx: usize) -> String {
    match pv_core::current_lang() {
        Lang::ZhTw => format!("第 {idx} 次編輯"),
        Lang::ZhCn => format!("第 {idx} 次编辑"),
        Lang::Ja => format!("編集 {idx}"),
        Lang::Ko => format!("수정 {idx}"),
        Lang::De => format!("Bearbeitung {idx}"),
        Lang::Fr => format!("Modif. {idx}"),
        Lang::Es => format!("Edición {idx}"),
        Lang::PtBr => format!("Edição {idx}"),
        Lang::Ru => format!("Правка {idx}"),
        Lang::En => format!("Edit {idx}"),
    }
}

pub fn tr_ml_version_deleted() -> &'static str {
    tr_lang!(
        en: "Final (Deleted)",
        zh_tw: "最終版本 (已刪除)",
        zh_cn: "最终版本 (已删除)",
        ja: "最終 (削除済み)",
        ko: "최종 (삭제됨)",
        de: "Endgültig (Gelöscht)",
        fr: "Final (Supprimé)",
        es: "Final (Eliminado)",
        pt_br: "Final (Apagado)",
        ru: "Итог (Удалено)",
    )
}

pub fn tr_ml_version_current() -> &'static str {
    tr_lang!(
        en: "Current",
        zh_tw: "目前版本",
        zh_cn: "当前版本",
        ja: "現在",
        ko: "현재",
        de: "Aktuell",
        fr: "Actuel",
        es: "Actual",
        pt_br: "Atual",
        ru: "Текущая",
    )
}

pub fn tr_themes_empty(folder: &str) -> String {
    match pv_core::current_lang() {
        Lang::ZhTw => format!("尚未找到任何 .theme.css 主題檔案。請將檔案放入「{folder}」並點擊「重新載入主題」。"),
        Lang::ZhCn => format!("尚未找到任何 .theme.css 主题文件。请将文件放入“{folder}”并点击“重新加载主题”。"),
        Lang::Ja => format!(".theme.css ファイルが見つかりません。ファイルを {folder} に配置し、「テーマを再読み込み」を押してください。"),
        Lang::Ko => format!(".theme.css 테마 파일이 없습니다. 파일을 {folder}에 넣고 '테마 다시 불러오기'를 누르세요."),
        Lang::De => format!("Keine .theme.css-Dateien gefunden. Lege Dateien in {folder} ab und klicke auf 'Fehlende Themen laden'."),
        Lang::Fr => format!("Aucun fichier .theme.css trouvé. Placez les fichiers dans {folder} et cliquez sur 'Charger les thèmes manquants'."),
        Lang::Es => format!("No se encontraron archivos .theme.css. Coloca archivos en {folder} y haz clic en 'Cargar temas faltantes'."),
        Lang::PtBr => format!("Nenhum arquivo .theme.css encontrado. Coloque os arquivos em {folder} e clique em 'Carregar temas ausentes'."),
        Lang::Ru => format!("Файлы .theme.css не найдены. Поместите файлы в {folder} и нажмите 'Загрузить темы'."),
        Lang::En => format!("No .theme.css files found yet. Place files in {folder} and click \"Load missing Themes\"."),
    }
}

pub fn tr_themes_found(count: usize) -> String {
    match pv_core::current_lang() {
        Lang::ZhTw => format!("找到 {count} 個主題檔案。點擊即可切換啟用。"),
        Lang::ZhCn => format!("找到 {count} 个主题文件。点击即可切换启用。"),
        Lang::Ja => format!("{count} 個のテーマファイルが見つかりました。クリックして有効/無効を切り替えます。"),
        Lang::Ko => format!("{count}개의 테마 파일을 찾았습니다. 클릭하여 활성화 여부를 전환하세요."),
        Lang::De => format!("{count} Theme-Datei(en) gefunden. Klicke zum Aktivieren."),
        Lang::Fr => format!("{count} fichier(s) de thème trouvé(s). Cliquez pour activer/désactiver."),
        Lang::Es => format!("Se encontraron {count} archivo(s) de temas. Haz clic para activarlo."),
        Lang::PtBr => format!("{count} arquivo(s) de tema encontrado(s). Clique para ativar/desativar."),
        Lang::Ru => format!("Найдено файлов тем: {count}. Кликните для переключения."),
        Lang::En => format!("Found {count} theme file(s). Click one to toggle it active."),
    }
}

pub fn tr_cloud_enable_title() -> &'static str {
    tr_lang!(
        en: "Enable Cloud Integrations",
        zh_tw: "啟用雲端整合",
        zh_cn: "启用云端集成",
        ja: "クラウド連携を有効化",
        ko: "클라우드 통합 활성화",
        de: "Cloud-Integrationen aktivieren",
        fr: "Activer les intégrations cloud",
        es: "Activar integraciones en la nube",
        pt_br: "Ativar integrações na nuvem",
        ru: "Включить облачные интеграции",
    )
}

pub fn tr_cloud_enable_desc() -> &'static str {
    tr_lang!(
        en: "This will request authorization if you have not yet set up cloud integrations (not active in PhoenixVencord yet).",
        zh_tw: "若尚未設定雲端整合，此選項將請求授權（PhoenixVencord 移植版目前暫未連接遠端）。",
        zh_cn: "若尚未设置云端集成，此选项将请求授权（PhoenixVencord 移植版目前暂未连接远端）。",
        ja: "クラウド連携が未設定の場合、認証をリクエストします（PhoenixVencord では現在未稼働）。",
        ko: "클라우드 연동이 설정되지 않은 경우 인증을 요청합니다 (PhoenixVencord에서는 아직 비활성).",
        de: "Fordert Autorisierung an, falls die Cloud-Integration noch nicht eingerichtet ist (in PhoenixVencord noch nicht aktiv).",
        fr: "Demande une autorisation si l'intégration n'est pas encore configurée (pas encore active).",
        es: "Solicitará autorización si aún no has configurado la nube (aún no activo en PhoenixVencord).",
        pt_br: "Solicitará autorização se você ainda não configurou as integrações (ainda inativo).",
        ru: "Запросит авторизацию, если облако еще не настроено (пока недоступно в PhoenixVencord).",
    )
}

pub fn tr_patch_helper() -> &'static str {
    tr_lang!(
        en: "Patch Helper",
        zh_tw: "修補助手",
        zh_cn: "修补助手",
        ja: "パッチヘルパー",
        ko: "패치 도우미",
        de: "Patch-Helfer",
        fr: "Assistant de patch",
        es: "Asistente de parches",
        pt_br: "Assistente de patches",
        ru: "Помощник патчей",
    )
}

pub fn tr_patch_helper_desc() -> &'static str {
    tr_lang!(
        en: "Upstream Vencord webpack Patch Helper applies to JS bundles. On Discord Phoenix (native Rust + GPUI), PhoenixVencord uses RVA/prologue-verified native detours and REST/Gateway observers.",
        zh_tw: "上游 Vencord 的 webpack 修補助手適用於 JS 封裝檔案。而在原生 Discord Phoenix (Rust + GPUI) 架構下，PhoenixVencord 採用經過 RVA/prologue 驗證的原生 Detours 與 REST/Gateway 攔截器。",
        zh_cn: "上游 Vencord 的 webpack 修补助手适用于 JS 封装文件。而在原生 Discord Phoenix (Rust + GPUI) 架构下，PhoenixVencord 采用经过 RVA/prologue 验证的原生 Detours 与 REST/Gateway 拦截器。",
        ja: "上流 Vencord の webpack パッチヘルパーは JS 向けです。Discord Phoenix (Rust + GPUI) では、PhoenixVencord は RVA 検証済みのネイティブ Detour と REST/Gateway オブザーバーを採用しています。",
        ko: "업스트림 Vencord의 webpack 패치 도우미는 JS 번들에 적용됩니다. Discord Phoenix(Rust + GPUI)에서 PhoenixVencord는 RVA/프롤로그 검증된 네이티브 디투어 및 REST/Gateway 관찰자를 사용합니다.",
        de: "Der Vencord Webpack-Patch-Helfer gilt für JS-Bundles. Auf Discord Phoenix nutzt PhoenixVencord native Detours und REST/Gateway-Hooks.",
        fr: "L'assistant de patch Vencord webpack s'applique aux paquets JS. Sur Discord Phoenix, PhoenixVencord utilise des detours natifs et écouteurs REST/Gateway.",
        es: "El asistente de parches de Vencord aplica a bundles JS. En Discord Phoenix, usamos detours nativos verificados por RVA.",
        pt_br: "O assistente de patch do Vencord aplica-se a bundles JS. No Discord Phoenix, usamos detours nativos verificados por RVA.",
        ru: "Патч-помощник Vencord относится к JS. В Discord Phoenix (Rust + GPUI) используются нативные Detours и перехватчики REST/Gateway.",
    )
}

pub fn tr_active_hooks() -> &'static str {
    tr_lang!(
        en: "Active Native Hooks",
        zh_tw: "目前已啟用的原生掛鉤",
        zh_cn: "当前已启用的原生钩子",
        ja: "有効なネイティブフック",
        ko: "활성 네이티브 후크",
        de: "Aktive native Hooks",
        fr: "Hooks natifs actifs",
        es: "Hooks nativos activos",
        pt_br: "Hooks nativos ativos",
        ru: "Активные нативные хуки",
    )
}

// --- MCP Page Translations ---

pub fn tr_mcp_experimental() -> &'static str {
    tr_lang!(
        en: "Experimental",
        zh_tw: "實驗性",
        zh_cn: "实验性",
        ja: "実験的",
        ko: "실험적",
        de: "Experimentell",
        fr: "Expérimental",
        es: "Experimental",
        pt_br: "Experimental",
        ru: "Экспериментально",
    )
}

pub fn tr_mcp_ui_tools_desc() -> &'static str {
    tr_lang!(
        en: "Controls native Discord UI in-process.",
        zh_tw: "於行程內控制原生 Discord 介面。",
        zh_cn: "在进程内控制原生 Discord 界面。",
        ja: "インプロセスでネイティブ Discord UI を制御します。",
        ko: "프로세스 내에서 네이티브 Discord UI를 제어합니다.",
        de: "Steuert native Discord-Benutzeroberfläche in-process.",
        fr: "Contrôle l'interface native de Discord en processus.",
        es: "Controla la interfaz nativa de Discord en el proceso.",
        pt_br: "Controla a interface nativa do Discord no processo.",
        ru: "Управление нативным интерфейсом Discord внутри процесса.",
    )
}

pub fn tr_mcp_recommended() -> &'static str {
    tr_lang!(
        en: "Recommended",
        zh_tw: "推薦",
        zh_cn: "推荐",
        ja: "推奨",
        ko: "권장",
        de: "Empfohlen",
        fr: "Recommandé",
        es: "Recomendado",
        pt_br: "Recomendado",
        ru: "Рекомендуется",
    )
}

pub fn tr_mcp_read_only_desc() -> &'static str {
    tr_lang!(
        en: "Block all mutating tools (POST/PUT/PATCH/DELETE).",
        zh_tw: "封鎖所有會修改資料的工具操作（POST/PUT/PATCH/DELETE）。",
        zh_cn: "拦截所有会修改数据的工具操作（POST/PUT/PATCH/DELETE）。",
        ja: "変更を行うツール（POST/PUT/PATCH/DELETE）をすべてブロックします。",
        ko: "모든 변경 도구(POST/PUT/PATCH/DELETE)를 차단합니다.",
        de: "Blockiert alle ändernden Aktionen (POST/PUT/PATCH/DELETE).",
        fr: "Bloque tous les outils de modification (POST/PUT/PATCH/DELETE).",
        es: "Bloquea todas las herramientas que modifiquen datos (POST/PUT/PATCH/DELETE).",
        pt_br: "Bloqueia todas as ferramentas de modificação (POST/PUT/PATCH/DELETE).",
        ru: "Блокировать все изменяющие действия (POST/PUT/PATCH/DELETE).",
    )
}

pub fn tr_mcp_approval_desc() -> &'static str {
    tr_lang!(
        en: "Hold mutating calls until approved here.",
        zh_tw: "暫停所有修改呼叫，直到於此處獲得手動核准。",
        zh_cn: "暂停所有修改调用，直到在此处获得手动批准。",
        ja: "ここで承認されるまで変更リクエストを保留します。",
        ko: "여기에서 승인될 때까지 변경 호출을 보류합니다.",
        de: "Hält ändernde Aufrufe an, bis sie hier genehmigt werden.",
        fr: "Suspend les appels de modification jusqu'à approbation ici.",
        es: "Retiene llamadas de modificación hasta que se aprueben aquí.",
        pt_br: "Retém chamadas de modificação até aprovação manual aqui.",
        ru: "Удерживать изменяющие вызовы до одобрения здесь.",
    )
}

pub fn tr_mcp_audit_desc() -> &'static str {
    tr_lang!(
        en: "Record redacted JSONL events.",
        zh_tw: "記錄脫敏過濾後的 JSONL 事件日誌。",
        zh_cn: "记录脱敏过滤后的 JSONL 事件日志。",
        ja: "マスク処理された JSONL イベントを記録します。",
        ko: "마스킹된 JSONL 이벤트를 기록합니다.",
        de: "Zeichnet maskierte JSONL-Ereignisse auf.",
        fr: "Enregistre les événements JSONL caviardés.",
        es: "Registra eventos JSONL con datos ocultos.",
        pt_br: "Registra eventos JSONL ocultos.",
        ru: "Запись очищенных событий в JSONL.",
    )
}

pub fn tr_mcp_ttl_label() -> &'static str {
    tr_lang!(
        en: "Approval TTL:",
        zh_tw: "核准逾時時間 (TTL)：",
        zh_cn: "审批超时时间 (TTL)：",
        ja: "承認有効期限 (TTL):",
        ko: "승인 만료 시간 (TTL):",
        de: "Genehmigungs-TTL:",
        fr: "TTL d'approbation :",
        es: "TTL de aprobación:",
        pt_br: "TTL de aprovação:",
        ru: "Срок одобрения (TTL):",
    )
}

pub fn tr_mcp_scope_title() -> &'static str {
    tr_lang!(
        en: "Scope Allow-List",
        zh_tw: "範圍允許清單",
        zh_cn: "范围白名单",
        ja: "スコープ許可リスト",
        ko: "범위 허용 목록",
        de: "Geltungsbereichs-Whitelist",
        fr: "Liste d'autorisation de portée",
        es: "Lista blanca de alcance",
        pt_br: "Lista de permissões de escopo",
        ru: "Белый список разрешений",
    )
}

pub fn tr_mcp_scope_desc() -> &'static str {
    tr_lang!(
        en: "Empty list allows all targets.",
        zh_tw: "清單為空時允許存取所有目標。",
        zh_cn: "列表为空时允许访问所有目标。",
        ja: "空の場合はすべてのターゲットが許可されます。",
        ko: "목록이 비어 있으면 모든 대상을 허용합니다.",
        de: "Eine leere Liste erlaubt alle Ziele.",
        fr: "Une liste vide autorise toutes les cibles.",
        es: "Una lista vacía permite todos los objetivos.",
        pt_br: "Lista vazia permite todos os alvos.",
        ru: "Пустой список разрешает все цели.",
    )
}

pub fn tr_mcp_scope_user_singular() -> &'static str {
    tr_lang!(
        en: "User",
        zh_tw: "使用者",
        zh_cn: "用户",
        ja: "ユーザー",
        ko: "사용자",
        de: "Benutzer",
        fr: "Utilisateur",
        es: "Usuario",
        pt_br: "Usuário",
        ru: "Пользователь",
    )
}

pub fn tr_mcp_scope_channel_singular() -> &'static str {
    tr_lang!(
        en: "Channel",
        zh_tw: "頻道",
        zh_cn: "频道",
        ja: "チャンネル",
        ko: "채널",
        de: "Kanal",
        fr: "Salon",
        es: "Canal",
        pt_br: "Canal",
        ru: "Канал",
    )
}

pub fn tr_mcp_scope_guild_singular() -> &'static str {
    tr_lang!(
        en: "Guild",
        zh_tw: "伺服器",
        zh_cn: "服务器",
        ja: "サーバー",
        ko: "서버",
        de: "Server",
        fr: "Serveur",
        es: "Servidor",
        pt_br: "Servidor",
        ru: "Сервер",
    )
}

pub fn tr_mcp_scope_users_tab(count: usize) -> String {
    match pv_core::current_lang() {
        Lang::ZhTw => format!("使用者 ({count})"),
        Lang::ZhCn => format!("用户 ({count})"),
        Lang::Ja => format!("ユーザー ({count})"),
        Lang::Ko => format!("사용자 ({count})"),
        Lang::De => format!("Benutzer ({count})"),
        Lang::Fr => format!("Utilisateurs ({count})"),
        Lang::Es => format!("Usuarios ({count})"),
        Lang::PtBr => format!("Usuários ({count})"),
        Lang::Ru => format!("Пользователи ({count})"),
        Lang::En => format!("Users ({count})"),
    }
}

pub fn tr_mcp_scope_channels_tab(count: usize) -> String {
    match pv_core::current_lang() {
        Lang::ZhTw => format!("頻道 ({count})"),
        Lang::ZhCn => format!("频道 ({count})"),
        Lang::Ja => format!("チャンネル ({count})"),
        Lang::Ko => format!("채널 ({count})"),
        Lang::De => format!("Kanäle ({count})"),
        Lang::Fr => format!("Salons ({count})"),
        Lang::Es => format!("Canales ({count})"),
        Lang::PtBr => format!("Canais ({count})"),
        Lang::Ru => format!("Каналы ({count})"),
        Lang::En => format!("Channels ({count})"),
    }
}

pub fn tr_mcp_scope_guilds_tab(count: usize) -> String {
    match pv_core::current_lang() {
        Lang::ZhTw => format!("伺服器 ({count})"),
        Lang::ZhCn => format!("服务器 ({count})"),
        Lang::Ja => format!("サーバー ({count})"),
        Lang::Ko => format!("서버 ({count})"),
        Lang::De => format!("Server ({count})"),
        Lang::Fr => format!("Serveurs ({count})"),
        Lang::Es => format!("Servidores ({count})"),
        Lang::PtBr => format!("Servidores ({count})"),
        Lang::Ru => format!("Серверы ({count})"),
        Lang::En => format!("Guilds ({count})"),
    }
}

pub fn tr_mcp_scope_input_hint(label: &str) -> String {
    match pv_core::current_lang() {
        Lang::ZhTw => format!("點擊並輸入 {label} 數值 ID（支援 Ctrl+V）"),
        Lang::ZhCn => format!("点击并输入 {label} 数值 ID（支持 Ctrl+V）"),
        Lang::Ja => format!("クリックして {label} の数値 ID を入力（Ctrl+V 対応）"),
        Lang::Ko => format!("클릭하여 {label} 숫자 ID 입력 (Ctrl+V 지원)"),
        Lang::De => format!("Klicken und numerische {label}-ID eingeben (Strg+V unterstützt)"),
        Lang::Fr => format!("Cliquez et entrez l'ID numérique {label} (Ctrl+V pris en charge)"),
        Lang::Es => format!("Haz clic e introduce el ID numérico de {label} (Ctrl+V soportado)"),
        Lang::PtBr => format!("Clique e insira o ID numérico de {label} (Ctrl+V suportado)"),
        Lang::Ru => format!("Кликните и введите числовой ID {label} (поддерживается Ctrl+V)"),
        Lang::En => format!("Click and enter numeric {label} ID (Ctrl+V supported)"),
    }
}

pub fn tr_mcp_scope_empty_hint(label: &str) -> String {
    match pv_core::current_lang() {
        Lang::ZhTw => format!("無限制 — 允許存取所有 {label}。在上方輸入 ID 可建立限制。"),
        Lang::ZhCn => format!("无限制 — 允许访问所有 {label}。在上方输入 ID 可建立限制。"),
        Lang::Ja => format!("制限なし — すべての {label} が許可されます。制限するには上で ID を追加してください。"),
        Lang::Ko => format!("제한 없음 — 모든 {label} 허용됨. 제한하려면 위에서 ID를 추가하세요."),
        Lang::De => format!("Uneingeschränkt — alle {label} erlaubt. Oben IDs hinzufügen zum Beschränken."),
        Lang::Fr => format!("Sans restriction — tous les {label} autorisés. Ajoutez des ID ci-dessus pour restreindre."),
        Lang::Es => format!("Sin restricciones — todos los {label} permitidos. Agrega ID arriba para restringir."),
        Lang::PtBr => format!("Sem restrições — todos os {label} permitidos. Adicione IDs acima para restringir."),
        Lang::Ru => format!("Без ограничений — все {label} разрешены. Добавьте ID выше для ограничения."),
        Lang::En => format!("Unrestricted — all {label}s allowed. Add IDs above to restrict."),
    }
}

pub fn tr_mcp_1click() -> &'static str {
    tr_lang!(
        en: "1-Click",
        zh_tw: "一鍵核准",
        zh_cn: "一键批准",
        ja: "ワンクリック",
        ko: "원클릭",
        de: "1-Klick",
        fr: "1-Clic",
        es: "1-Clic",
        pt_br: "1-Clique",
        ru: "В 1 клик",
    )
}

pub fn tr_mcp_left_seconds(secs: u64) -> String {
    match pv_core::current_lang() {
        Lang::ZhTw => format!("剩餘 {secs} 秒"),
        Lang::ZhCn => format!("剩余 {secs} 秒"),
        Lang::Ja => format!("残り {secs} 秒"),
        Lang::Ko => format!("{secs}초 남음"),
        Lang::De => format!("{secs}s verbleibend"),
        Lang::Fr => format!("{secs}s restantes"),
        Lang::Es => format!("{secs}s restantes"),
        Lang::PtBr => format!("{secs}s restantes"),
        Lang::Ru => format!("Осталось {secs}с"),
        Lang::En => format!("{secs}s left"),
    }
}

pub fn tr_mcp_target_args(target: &str, args: &str) -> String {
    match pv_core::current_lang() {
        Lang::ZhTw => format!("目標：{target} · 參數：{args}"),
        Lang::ZhCn => format!("目标：{target} · 参数：{args}"),
        Lang::Ja => format!("ターゲット: {target} · 引数: {args}"),
        Lang::Ko => format!("대상: {target} · 인수: {args}"),
        Lang::De => format!("Ziel: {target} · Argumente: {args}"),
        Lang::Fr => format!("Cible : {target} · Paramètres : {args}"),
        Lang::Es => format!("Objetivo: {target} · Argumentos: {args}"),
        Lang::PtBr => format!("Alvo: {target} · Argumentos: {args}"),
        Lang::Ru => format!("Цель: {target} · Аргументы: {args}"),
        Lang::En => format!("Target: {target} · Args: {args}"),
    }
}

pub fn tr_mcp_decided_by(user: &str) -> String {
    match pv_core::current_lang() {
        Lang::ZhTw => format!("決定者：{user}"),
        Lang::ZhCn => format!("决定者：{user}"),
        Lang::Ja => format!("決定者: {user}"),
        Lang::Ko => format!("결정자: {user}"),
        Lang::De => format!("Entschieden durch {user}"),
        Lang::Fr => format!("Décidé par {user}"),
        Lang::Es => format!("Decidido por {user}"),
        Lang::PtBr => format!("Decidido por {user}"),
        Lang::Ru => format!("Решено пользователем {user}"),
        Lang::En => format!("Decided by {user}"),
    }
}

pub fn tr_mcp_result(res: &str) -> String {
    match pv_core::current_lang() {
        Lang::ZhTw => format!("結果：{res}"),
        Lang::ZhCn => format!("结果：{res}"),
        Lang::Ja => format!("結果: {res}"),
        Lang::Ko => format!("결과: {res}"),
        Lang::De => format!("Ergebnis: {res}"),
        Lang::Fr => format!("Résultat : {res}"),
        Lang::Es => format!("Resultado: {res}"),
        Lang::PtBr => format!("Resultado: {res}"),
        Lang::Ru => format!("Результат: {res}"),
        Lang::En => format!("Result: {res}"),
    }
}

pub fn tr_mcp_phrase_hint() -> &'static str {
    tr_lang!(
        en: "Click and type APPROVE for high-risk actions",
        zh_tw: "點擊並輸入 APPROVE 以核准高風險操作",
        zh_cn: "点击并输入 APPROVE 以批准高风险操作",
        ja: "高リスクな操作を承認するにはクリックして APPROVE と入力",
        ko: "고위험 작업을 승인하려면 클릭하고 APPROVE를 입력하세요",
        de: "Klicken und APPROVE eingeben für Aktionen mit hohem Risiko",
        fr: "Cliquez et tapez APPROVE pour les actions à haut risque",
        es: "Haz clic y escribe APPROVE para acciones de alto riesgo",
        pt_br: "Clique e digite APPROVE para ações de alto risco",
        ru: "Кликните и введите APPROVE для опасных действий",
    )
}

pub fn tr_mcp_pending_empty() -> &'static str {
    tr_lang!(
        en: "No pending requests. Mutating tool calls pause here until reviewed.",
        zh_tw: "目前沒有待處理的請求。會修改資料的工具呼叫將會在此處暫停等待審核。",
        zh_cn: "当前没有待处理的请求。修改数据的工具调用将在此处暂停等待审核。",
        ja: "保留中のリクエストはありません。変更を行うツール呼び出しはレビューされるまでここで待機します。",
        ko: "대기 중인 요청이 없습니다. 변경 작업 도구 호출은 검토될 때까지 여기서 일시 중지됩니다.",
        de: "Keine ausstehenden Anfragen. Modifizierende Aufrufe pausieren hier bis zur Überprüfung.",
        fr: "Aucune requête en attente. Les appels modificateurs s'arrêtent ici jusqu'à révision.",
        es: "No hay solicitudes pendientes. Las llamadas que modifican datos se pausarán aquí hasta su revisión.",
        pt_br: "Nenhuma solicitação pendente. Chamadas modificadoras pausam aqui até a revisão.",
        ru: "Нет ожидающих запросов. Изменяющие вызовы приостанавливаются здесь до проверки.",
    )
}

pub fn tr_mcp_queue_synthetic_test() -> &'static str {
    tr_lang!(
        en: "Queue Synthetic Test",
        zh_tw: "排入模擬測試請求",
        zh_cn: "排入模拟测试请求",
        ja: "テストリクエストを追加",
        ko: "가상 테스트 요청 추가",
        de: "Testanfrage anreihen",
        fr: "Ajouter un test synthétique",
        es: "Encolar prueba sintética",
        pt_br: "Enfileirar teste sintético",
        ru: "Очередь тестового запроса",
    )
}

pub fn tr_mcp_needs_approve() -> &'static str {
    tr_lang!(
        en: "Needs APPROVE",
        zh_tw: "需要輸入 APPROVE",
        zh_cn: "需要输入 APPROVE",
        ja: "APPROVE が必要",
        ko: "APPROVE 입력 필요",
        de: "Erfordert APPROVE",
        fr: "APPROVE requis",
        es: "Requiere APPROVE",
        pt_br: "Requer APPROVE",
        ru: "Требует APPROVE",
    )
}

pub fn tr_mcp_recent_decisions() -> &'static str {
    tr_lang!(
        en: "Recent Decisions",
        zh_tw: "近期審核決定",
        zh_cn: "近期审批决定",
        ja: "最近の決定",
        ko: "최근 결정",
        de: "Kürzliche Entscheidungen",
        fr: "Décisions récentes",
        es: "Decisiones recientes",
        pt_br: "Decisões recentes",
        ru: "Недавние решения",
    )
}

pub fn tr_mcp_recent_decisions_desc() -> &'static str {
    tr_lang!(
        en: "Last 6 decided requests (newest first).",
        zh_tw: "最近 6 筆已決定的請求（由新至舊）。",
        zh_cn: "最近 6 条已决定的请求（由新至旧）。",
        ja: "直近 6 件の決定済みリクエスト（新しい順）。",
        ko: "최근 결정된 6개 요청(최신순).",
        de: "Die letzten 6 entschiedenen Anfragen (neueste zuerst).",
        fr: "Les 6 dernières requêtes traitées (les plus récentes en premier).",
        es: "Últimas 6 solicitudes decididas (más recientes primero).",
        pt_br: "Últimas 6 solicitações decididas (mais recentes primeiro).",
        ru: "Последние 6 решенных запросов (сначала новые).",
    )
}

pub fn tr_mcp_tool_perms_title() -> &'static str {
    tr_lang!(
        en: "Tool Permissions",
        zh_tw: "工具權限管理",
        zh_cn: "工具权限管理",
        ja: "ツール権限",
        ko: "도구 권한",
        de: "Werkzeugberechtigungen",
        fr: "Permissions des outils",
        es: "Permisos de herramientas",
        pt_br: "Permissões de ferramentas",
        ru: "Права инструментов",
    )
}

pub fn tr_off() -> &'static str {
    tr_lang!(
        en: "Off",
        zh_tw: "關閉",
        zh_cn: "关闭",
        ja: "オフ",
        ko: "끄기",
        de: "Aus",
        fr: "Désactivé",
        es: "Desactivado",
        pt_br: "Desativado",
        ru: "Выкл",
    )
}

pub fn tr_mcp_tool_perms_desc(enabled: usize, total: usize) -> String {
    match pv_core::current_lang() {
        Lang::ZhTw => format!("已啟用 {enabled}/{total} 個工具 · 敏感與破壞性工具預設關閉"),
        Lang::ZhCn => format!("已启用 {enabled}/{total} 个工具 · 敏感与破坏性工具默认关闭"),
        Lang::Ja => format!("{enabled}/{total} 個のツールが有効 · 機密・破壊的ツールは既定で無効"),
        Lang::Ko => format!("{enabled}/{total}개 도구 활성화됨 · 민감 및 파괴적 도구는 기본적으로 꺼짐"),
        Lang::De => format!("{enabled}/{total} aktiviert · Sensible & destruktive Werkzeuge standardmäßig aus"),
        Lang::Fr => format!("{enabled}/{total} activés · Les outils sensibles/destructeurs sont désactivés par défaut"),
        Lang::Es => format!("{enabled}/{total} activados · Las herramientas destructivas están desactivadas por defecto"),
        Lang::PtBr => format!("{enabled}/{total} ativados · Ferramentas sensíveis vêm desativadas por padrão"),
        Lang::Ru => format!("Включено {enabled}/{total} · Опасные инструменты по умолчанию выключены"),
        Lang::En => format!("{enabled}/{total} enabled · Sensitive & destructive tools default off"),
    }
}

pub fn tr_mcp_audit_log_title() -> &'static str {
    tr_lang!(
        en: "Audit Log (Redacted, Newest First)",
        zh_tw: "稽核日誌 (已脫敏，由新至舊)",
        zh_cn: "审计日志 (已脱敏，由新至旧)",
        ja: "監査ログ (マスク済み、新しい順)",
        ko: "감사 로그 (마스킹됨, 최신순)",
        de: "Überwachungsprotokoll (Maskiert, Neueste zuerst)",
        fr: "Journal d'audit (Caviardé, plus récents en premier)",
        es: "Registro de auditoría (Datos ocultos, más recientes primero)",
        pt_br: "Log de auditoria (Oculto, mais recentes primeiro)",
        ru: "Журнал аудита (Очищен, сначала новые)",
    )
}

pub fn tr_mcp_risk_read(count: u64) -> String {
    match pv_core::current_lang() {
        Lang::ZhTw => format!("讀取 {count}"),
        Lang::ZhCn => format!("读取 {count}"),
        Lang::Ja => format!("読み取り {count}"),
        Lang::Ko => format!("읽기 {count}"),
        Lang::De => format!("Lesen {count}"),
        Lang::Fr => format!("Lecture {count}"),
        Lang::Es => format!("Lectura {count}"),
        Lang::PtBr => format!("Leitura {count}"),
        Lang::Ru => format!("Чтение {count}"),
        Lang::En => format!("Read {count}"),
    }
}

pub fn tr_mcp_risk_write(count: u64) -> String {
    match pv_core::current_lang() {
        Lang::ZhTw => format!("寫入 {count}"),
        Lang::ZhCn => format!("写入 {count}"),
        Lang::Ja => format!("書き込み {count}"),
        Lang::Ko => format!("쓰기 {count}"),
        Lang::De => format!("Schreiben {count}"),
        Lang::Fr => format!("Écriture {count}"),
        Lang::Es => format!("Escritura {count}"),
        Lang::PtBr => format!("Escrita {count}"),
        Lang::Ru => format!("Запись {count}"),
        Lang::En => format!("Write {count}"),
    }
}

pub fn tr_mcp_risk_admin(count: u64) -> String {
    match pv_core::current_lang() {
        Lang::ZhTw => format!("管理 {count}"),
        Lang::ZhCn => format!("管理 {count}"),
        Lang::Ja => format!("管理者 {count}"),
        Lang::Ko => format!("관리 {count}"),
        Lang::De => format!("Admin {count}"),
        Lang::Fr => format!("Admin {count}"),
        Lang::Es => format!("Admin {count}"),
        Lang::PtBr => format!("Admin {count}"),
        Lang::Ru => format!("Админ {count}"),
        Lang::En => format!("Admin {count}"),
    }
}

pub fn tr_mcp_risk_destructive(count: u64) -> String {
    match pv_core::current_lang() {
        Lang::ZhTw => format!("破壞性 {count}"),
        Lang::ZhCn => format!("破坏性 {count}"),
        Lang::Ja => format!("破壊的 {count}"),
        Lang::Ko => format!("파괴적 {count}"),
        Lang::De => format!("Destruktiv {count}"),
        Lang::Fr => format!("Destructeur {count}"),
        Lang::Es => format!("Destructivo {count}"),
        Lang::PtBr => format!("Destrutivo {count}"),
        Lang::Ru => format!("Опасные {count}"),
        Lang::En => format!("Destructive {count}"),
    }
}

pub fn tr_mcp_risk_sensitive(count: u64) -> String {
    match pv_core::current_lang() {
        Lang::ZhTw => format!("敏感 {count}"),
        Lang::ZhCn => format!("敏感 {count}"),
        Lang::Ja => format!("機密 {count}"),
        Lang::Ko => format!("민감 {count}"),
        Lang::De => format!("Sensibel {count}"),
        Lang::Fr => format!("Sensible {count}"),
        Lang::Es => format!("Sensible {count}"),
        Lang::PtBr => format!("Sensível {count}"),
        Lang::Ru => format!("Чувствительные {count}"),
        Lang::En => format!("Sensitive {count}"),
    }
}

pub fn tr_mcp_registry_stats(total: usize, implemented: usize, documented: usize, unsupported: usize) -> String {
    match pv_core::current_lang() {
        Lang::ZhTw => format!("註冊表（共 {total} 個）：{implemented} 個已實作 · {documented} 個有文檔 · {unsupported} 個暫不支援"),
        Lang::ZhCn => format!("注册表（共 {total} 个）：{implemented} 个已实现 · {documented} 个有文档 · {unsupported} 个暂不支持"),
        Lang::Ja => format!("レジストリ (計 {total} 件): {implemented} 件実装済 · {documented} 件文書化済 · {unsupported} 件非対応"),
        Lang::Ko => format!("레지스트리 (총 {total}개): {implemented}개 구현됨 · {documented}개 문서화됨 · {unsupported}개 미지원"),
        Lang::De => format!("Register ({total} gesamt): {implemented} implementiert · {documented} dokumentiert · {unsupported} nicht unterstützt"),
        Lang::Fr => format!("Registre ({total} au total) : {implemented} implémentés · {documented} documentés · {unsupported} non pris en charge"),
        Lang::Es => format!("Registro ({total} en total): {implemented} implementados · {documented} documentados · {unsupported} no admitidos"),
        Lang::PtBr => format!("Registro ({total} no total): {implemented} implementados · {documented} documentados · {unsupported} não suportados"),
        Lang::Ru => format!("Реестр (всего {total}): реализовано {implemented} · документировано {documented} · не поддерживается {unsupported}"),
        Lang::En => format!("Registry ({total} total): {implemented} implemented · {documented} documented · {unsupported} unsupported"),
    }
}

pub fn tr_mcp_top_categories(cats: &str) -> String {
    match pv_core::current_lang() {
        Lang::ZhTw => format!("熱門分類：{cats}"),
        Lang::ZhCn => format!("热门分类：{cats}"),
        Lang::Ja => format!("主要カテゴリ: {cats}"),
        Lang::Ko => format!("상위 카테고리: {cats}"),
        Lang::De => format!("Hauptkategorien: {cats}"),
        Lang::Fr => format!("Principales catégories : {cats}"),
        Lang::Es => format!("Categorías principales: {cats}"),
        Lang::PtBr => format!("Principais categorias: {cats}"),
        Lang::Ru => format!("Основные категории: {cats}"),
        Lang::En => format!("Top categories: {cats}"),
    }
}

// --- Context Menu Translations ---

pub fn tr_context_view_raw() -> &'static str {
    tr_lang!(
        en: "View Raw",
        zh_tw: "檢視原始資料",
        zh_cn: "查看原始数据",
        ja: "生データを表示",
        ko: "원본 데이터 보기",
        de: "Rohdaten anzeigen",
        fr: "Voir les données brutes",
        es: "Ver datos sin procesar",
        pt_br: "Ver dados brutos",
        ru: "Просмотр исходных данных",
    )
}

pub fn tr_context_view_avatar() -> &'static str {
    tr_lang!(
        en: "View Avatar",
        zh_tw: "檢視頭像",
        zh_cn: "查看头像",
        ja: "アバターを表示",
        ko: "아바타 보기",
        de: "Avatar anzeigen",
        fr: "Voir l'avatar",
        es: "Ver avatar",
        pt_br: "Ver avatar",
        ru: "Просмотр аватара",
    )
}

pub fn tr_context_view_banner() -> &'static str {
    tr_lang!(
        en: "View Banner",
        zh_tw: "檢視橫幅",
        zh_cn: "查看横幅",
        ja: "バナーを表示",
        ko: "배너 보기",
        de: "Banner anzeigen",
        fr: "Voir la bannière",
        es: "Ver banner",
        pt_br: "Ver banner",
        ru: "Просмотр баннера",
    )
}

pub fn tr_context_view_server_icon() -> &'static str {
    tr_lang!(
        en: "View Server Icon",
        zh_tw: "檢視伺服器圖示",
        zh_cn: "查看服务器图标",
        ja: "サーバーアイコンを表示",
        ko: "서버 아이콘 보기",
        de: "Serversymbol anzeigen",
        fr: "Voir l'icône du serveur",
        es: "Ver icono del servidor",
        pt_br: "Ver ícone do servidor",
        ru: "Просмотр значка сервера",
    )
}

pub fn tr_context_view_server_banner() -> &'static str {
    tr_lang!(
        en: "View Server Banner",
        zh_tw: "檢視伺服器橫幅",
        zh_cn: "查看服务器横幅",
        ja: "サーバーバナーを表示",
        ko: "서버 배너 보기",
        de: "Serverbanner anzeigen",
        fr: "Voir la bannière du serveur",
        es: "Ver banner del servidor",
        pt_br: "Ver banner do servidor",
        ru: "Просмотр баннера сервера",
    )
}

pub fn tr_context_unsuppress_embeds() -> &'static str {
    tr_lang!(
        en: "Unsuppress Embeds",
        zh_tw: "取消隱藏內嵌內容",
        zh_cn: "取消隐藏嵌入内容",
        ja: "埋め込みの非表示を解除",
        ko: "임베드 숨김 해제",
        de: "Einbettungen wieder einblenden",
        fr: "Réafficher les intégrations",
        es: "Mostrar incrustaciones",
        pt_br: "Mostrar incorporações",
        ru: "Показать вложения",
    )
}

pub fn tr_context_suppress_embeds() -> &'static str {
    tr_lang!(
        en: "Suppress Embeds",
        zh_tw: "隱藏內嵌內容",
        zh_cn: "隐藏嵌入内容",
        ja: "埋め込みを非表示",
        ko: "임베드 숨기기",
        de: "Einbettungen ausblenden",
        fr: "Masquer les intégrations",
        es: "Ocultar incrustaciones",
        pt_br: "Ocultar incorporações",
        ru: "Скрыть вложения",
    )
}

pub fn tr_context_copy_user_url() -> &'static str {
    tr_lang!(
        en: "Copy User URL",
        zh_tw: "複製使用者連結",
        zh_cn: "复制用户链接",
        ja: "ユーザーURLをコピー",
        ko: "사용자 URL 복사",
        de: "Benutzer-URL kopieren",
        fr: "Copier l'URL de l'utilisateur",
        es: "Copiar URL de usuario",
        pt_br: "Copiar URL do usuário",
        ru: "Копировать URL пользователя",
    )
}

pub fn tr_context_copy_avatar_url() -> &'static str {
    tr_lang!(
        en: "Copy Avatar URL",
        zh_tw: "複製頭像連結",
        zh_cn: "复制头像链接",
        ja: "アバターURLをコピー",
        ko: "아바타 URL 복사",
        de: "Avatar-URL kopieren",
        fr: "Copier l'URL de l'avatar",
        es: "Copiar URL del avatar",
        pt_br: "Copiar URL do avatar",
        ru: "Копировать URL аватара",
    )
}

pub fn tr_context_copy_banner_url() -> &'static str {
    tr_lang!(
        en: "Copy Banner URL",
        zh_tw: "複製橫幅連結",
        zh_cn: "复制横幅链接",
        ja: "バナーURLをコピー",
        ko: "배너 URL 복사",
        de: "Banner-URL kopieren",
        fr: "Copier l'URL de la bannière",
        es: "Copiar URL del banner",
        pt_br: "Copiar URL do banner",
        ru: "Копировать URL баннера",
    )
}

pub fn tr_context_apply_new_guild_settings() -> &'static str {
    tr_lang!(
        en: "Apply NewGuildSettings",
        zh_tw: "套用預設伺服器設定",
        zh_cn: "应用默认服务器设置",
        ja: "デフォルトサーバー設定を適用",
        ko: "기본 서버 설정 적용",
        de: "Standard-Servereinstellungen anwenden",
        fr: "Appliquer les paramètres par défaut",
        es: "Aplicar ajustes predeterminados",
        pt_br: "Aplicar configurações padrão",
        ru: "Применить стандартные настройки",
    )
}

// --- Plugin Tags Localized ---

pub fn tr_plugin_tag(tag: &str) -> &'static str {
    match tag {
        "Appearance" => tr_lang!(
            en: "Appearance",
            zh_tw: "外觀",
            zh_cn: "外观",
            ja: "外観",
            ko: "모양",
            de: "Aussehen",
            fr: "Apparence",
            es: "Apariencia",
            pt_br: "Aparência",
            ru: "Внешний вид",
        ),
        "Chat" => tr_lang!(
            en: "Chat",
            zh_tw: "聊天",
            zh_cn: "聊天",
            ja: "チャット",
            ko: "채팅",
            de: "Chat",
            fr: "Chat",
            es: "Chat",
            pt_br: "Chat",
            ru: "Чат",
        ),
        "Utility" => tr_lang!(
            en: "Utility",
            zh_tw: "實用工具",
            zh_cn: "实用工具",
            ja: "ユーティリティ",
            ko: "유틸리티",
            de: "Werkzeuge",
            fr: "Utilitaires",
            es: "Utilidades",
            pt_br: "Utilidades",
            ru: "Утилиты",
        ),
        "Privacy" => tr_lang!(
            en: "Privacy",
            zh_tw: "隱私",
            zh_cn: "隐私",
            ja: "プライバシー",
            ko: "개인정보",
            de: "Datenschutz",
            fr: "Confidentialité",
            es: "Privacidad",
            pt_br: "Privacidade",
            ru: "Конфиденциальность",
        ),
        "Servers" => tr_lang!(
            en: "Servers",
            zh_tw: "伺服器",
            zh_cn: "服务器",
            ja: "サーバー",
            ko: "서버",
            de: "Server",
            fr: "Serveurs",
            es: "Servidores",
            pt_br: "Servidores",
            ru: "Серверы",
        ),
        "Media" => tr_lang!(
            en: "Media",
            zh_tw: "媒體",
            zh_cn: "媒体",
            ja: "メディア",
            ko: "미디어",
            de: "Medien",
            fr: "Médias",
            es: "Medios",
            pt_br: "Mídia",
            ru: "Медиа",
        ),
        "Activity" => tr_lang!(
            en: "Activity",
            zh_tw: "活動",
            zh_cn: "活动",
            ja: "アクティビティ",
            ko: "활동",
            de: "Aktivität",
            fr: "Activité",
            es: "Actividad",
            pt_br: "Atividade",
            ru: "Активность",
        ),
        "Emotes" => tr_lang!(
            en: "Emotes",
            zh_tw: "表情符號",
            zh_cn: "表情符号",
            ja: "絵文字",
            ko: "이모티콘",
            de: "Emotes",
            fr: "Émoticônes",
            es: "Emojis",
            pt_br: "Emojis",
            ru: "Эмодзи",
        ),
        "Roles" => tr_lang!(
            en: "Roles",
            zh_tw: "身分組",
            zh_cn: "身份组",
            ja: "ロール",
            ko: "역할",
            de: "Rollen",
            fr: "Rôles",
            es: "Roles",
            pt_br: "Cargos",
            ru: "Роли",
        ),
        "Reactions" => tr_lang!(
            en: "Reactions",
            zh_tw: "反應",
            zh_cn: "反应",
            ja: "リアクション",
            ko: "반응",
            de: "Reaktionen",
            fr: "Réactions",
            es: "Reacciones",
            pt_br: "Reações",
            ru: "Реакции",
        ),
        "Commands" => tr_lang!(
            en: "Commands",
            zh_tw: "指令",
            zh_cn: "指令",
            ja: "コマンド",
            ko: "명령어",
            de: "Befehle",
            fr: "Commandes",
            es: "Comandos",
            pt_br: "Comandos",
            ru: "Команды",
        ),
        "Customisation" => tr_lang!(
            en: "Customisation",
            zh_tw: "自訂外觀",
            zh_cn: "自定义",
            ja: "カスタマイズ",
            ko: "커스터마이징",
            de: "Anpassung",
            fr: "Personnalisation",
            es: "Personalización",
            pt_br: "Personalização",
            ru: "Настройка",
        ),
        "Developers" => tr_lang!(
            en: "Developers",
            zh_tw: "開發者",
            zh_cn: "开发者",
            ja: "開発者",
            ko: "개발자",
            de: "Entwickler",
            fr: "Développeurs",
            es: "Desarrolladores",
            pt_br: "Desenvolvedores",
            ru: "Разработчики",
        ),
        "Friends" => tr_lang!(
            en: "Friends",
            zh_tw: "好友",
            zh_cn: "好友",
            ja: "フレンド",
            ko: "친구",
            de: "Freunde",
            fr: "Amis",
            es: "Amigos",
            pt_br: "Amigos",
            ru: "Друзья",
        ),
        "Voice" => tr_lang!(
            en: "Voice",
            zh_tw: "語音",
            zh_cn: "语音",
            ja: "ボイス",
            ko: "음성",
            de: "Sprache",
            fr: "Vocal",
            es: "Voz",
            pt_br: "Voz",
            ru: "Голос",
        ),
        "Notifications" => tr_lang!(
            en: "Notifications",
            zh_tw: "通知",
            zh_cn: "通知",
            ja: "通知",
            ko: "알림",
            de: "Benachrichtigungen",
            fr: "Notifications",
            es: "Notificaciones",
            pt_br: "Notificações",
            ru: "Уведомления",
        ),
        "Shortcuts" => tr_lang!(
            en: "Shortcuts",
            zh_tw: "捷徑",
            zh_cn: "快捷键",
            ja: "ショートカット",
            ko: "단축키",
            de: "Tastenkürzel",
            fr: "Raccourcis",
            es: "Atajos",
            pt_br: "Atalhos",
            ru: "Горячие клавиши",
        ),
        "Accessibility" => tr_lang!(
            en: "Accessibility",
            zh_tw: "無障礙輔助",
            zh_cn: "无障碍",
            ja: "アクセシビリティ",
            ko: "접근성",
            de: "Barrierefreiheit",
            fr: "Accessibilité",
            es: "Accesibilidad",
            pt_br: "Acessibilidade",
            ru: "Специальные возможности",
        ),
        "Fun" => tr_lang!(
            en: "Fun",
            zh_tw: "趣味",
            zh_cn: "趣味",
            ja: "お楽しみ",
            ko: "재미",
            de: "Spaß",
            fr: "Divertissement",
            es: "Diversión",
            pt_br: "Diversão",
            ru: "Развлечения",
        ),
        _ => "Plugin",
    }
}

// ---------------------------------------------------------------------------
// Theme presets & overrides
// ---------------------------------------------------------------------------

pub fn tr_theme_preset(idx: usize) -> &'static str {
    match idx {
        1 => tr_lang!(
            en: "Dark",
            zh_tw: "深色",
            zh_cn: "深色",
            ja: "ダーク",
            ko: "다크",
            de: "Dunkel",
            fr: "Sombre",
            es: "Oscuro",
            pt_br: "Escuro",
            ru: "Тёмная",
        ),
        2 => tr_lang!(
            en: "Light",
            zh_tw: "淺色",
            zh_cn: "浅色",
            ja: "ライト",
            ko: "라이트",
            de: "Hell",
            fr: "Clair",
            es: "Claro",
            pt_br: "Claro",
            ru: "Светлая",
        ),
        3 => tr_lang!(
            en: "Midnight",
            zh_tw: "午夜",
            zh_cn: "午夜",
            ja: "ミッドナイト",
            ko: "미드나이트",
            de: "Mitternacht",
            fr: "Minuit",
            es: "Medianoche",
            pt_br: "Meia-noite",
            ru: "Полночь",
        ),
        _ => tr_lang!(
            en: "Default (None)",
            zh_tw: "預設（無）",
            zh_cn: "默认（无）",
            ja: "デフォルト（なし）",
            ko: "기본 (없음)",
            de: "Standard (Keine)",
            fr: "Par défaut (Aucun)",
            es: "Predeterminado (Ninguno)",
            pt_br: "Padrão (Nenhum)",
            ru: "По умолчанию (нет)",
        ),
    }
}

pub fn tr_theme_overrides_summary(css_file: &str, base_theme: &str, accent: &str) -> String {
    tr_fmt!(
            en: "Theme CSS file: {css_file} | Base theme: {base_theme} | Accent: {accent}",
            zh_tw: "主題 CSS 檔案：{css_file} | 基礎主題：{base_theme} | 強調色：{accent}",
            zh_cn: "主题 CSS 文件：{css_file} | 基础主题：{base_theme} | 强调色：{accent}",
            ja: "テーマ CSS ファイル：{css_file} | ベーステーマ：{base_theme} | アクセント：{accent}",
            ko: "테마 CSS 파일: {css_file} | 기본 테마: {base_theme} | 강조색: {accent}",
            de: "Theme-CSS-Datei: {css_file} | Basis-Design: {base_theme} | Akzent: {accent}",
            fr: "Fichier CSS du thème : {css_file} | Thème de base : {base_theme} | Accent : {accent}",
            es: "Archivo CSS del tema: {css_file} | Tema base: {base_theme} | Acento: {accent}",
            pt_br: "Arquivo CSS do tema: {css_file} | Tema base: {base_theme} | Destaque: {accent}",
            ru: "Файл CSS темы: {css_file} | Базовая тема: {base_theme} | Акцент: {accent}",
        css_file = css_file,
        base_theme = base_theme,
        accent = accent,
    )
}

// ---------------------------------------------------------------------------
// Common buttons / states
// ---------------------------------------------------------------------------

pub fn tr_cancel() -> &'static str {
    tr_lang!(
        en: "Cancel",
        zh_tw: "取消",
        zh_cn: "取消",
        ja: "キャンセル",
        ko: "취소",
        de: "Abbrechen",
        fr: "Annuler",
        es: "Cancelar",
        pt_br: "Cancelar",
        ru: "Отмена",
    )
}

pub fn tr_restore() -> &'static str {
    tr_lang!(
        en: "Restore",
        zh_tw: "還原",
        zh_cn: "恢复",
        ja: "復元",
        ko: "복원",
        de: "Wiederherstellen",
        fr: "Restaurer",
        es: "Restaurar",
        pt_br: "Restaurar",
        ru: "Восстановить",
    )
}

pub fn tr_state_enabled() -> &'static str {
    tr_lang!(
        en: "enabled",
        zh_tw: "啟用",
        zh_cn: "启用",
        ja: "有効",
        ko: "활성화됨",
        de: "aktiviert",
        fr: "activé",
        es: "activado",
        pt_br: "ativado",
        ru: "включено",
    )
}

pub fn tr_state_disabled() -> &'static str {
    tr_lang!(
        en: "disabled",
        zh_tw: "停用",
        zh_cn: "禁用",
        ja: "無効",
        ko: "비활성화됨",
        de: "deaktiviert",
        fr: "désactivé",
        es: "desactivado",
        pt_br: "desativado",
        ru: "отключено",
    )
}

pub fn tr_state_enabled_redacted() -> &'static str {
    tr_lang!(
        en: "enabled (redacted)",
        zh_tw: "啟用（已遮蔽）",
        zh_cn: "启用（已脱敏）",
        ja: "有効（秘匿化）",
        ko: "활성화됨 (가림 처리)",
        de: "aktiviert (geschwärzt)",
        fr: "activé (masqué)",
        es: "activado (oculto)",
        pt_br: "ativado (ocultado)",
        ru: "включено (скрыто)",
    )
}

pub fn tr_state_on() -> &'static str {
    tr_lang!(
        en: "ON",
        zh_tw: "開啟",
        zh_cn: "开启",
        ja: "オン",
        ko: "켜짐",
        de: "AN",
        fr: "ACTIVÉ",
        es: "ACTIVADO",
        pt_br: "ATIVADO",
        ru: "ВКЛ",
    )
}

pub fn tr_state_off() -> &'static str {
    tr_lang!(
        en: "OFF",
        zh_tw: "關閉",
        zh_cn: "关闭",
        ja: "オフ",
        ko: "꺼짐",
        de: "AUS",
        fr: "DÉSACTIVÉ",
        es: "DESACTIVADO",
        pt_br: "DESATIVADO",
        ru: "ВЫКЛ",
    )
}

// ---------------------------------------------------------------------------
// MCP enable risk warning modal
// ---------------------------------------------------------------------------

pub fn tr_mcp_risk_title() -> &'static str {
    tr_lang!(
        en: "Enable Local MCP Server? (Self-Bot & Ban Risk)",
        zh_tw: "啟用本機 MCP 伺服器？（自機器人與封鎖風險）",
        zh_cn: "启用本地 MCP 服务器？（自机器人封号风险）",
        ja: "ローカル MCP サーバーを有効にしますか？（セルフボット・BAN リスク）",
        ko: "로컬 MCP 서버를 활성화하시겠습니까? (셀프봇 및 차단 위험)",
        de: "Lokalen MCP-Server aktivieren? (Self-Bot- & Sperrrisiko)",
        fr: "Activer le serveur MCP local ? (Risque de self-bot et de bannissement)",
        es: "¿Activar el servidor MCP local? (Riesgo de self-bot y baneo)",
        pt_br: "Ativar servidor MCP local? (Risco de self-bot e banimento)",
        ru: "Включить локальный MCP-сервер? (Риск селф-бота и блокировки)",
    )
}

pub fn tr_mcp_risk_body() -> &'static str {
    tr_lang!(
        en: "Automating a user account violates Discord's Terms of Service. Using the MCP server — especially in API Requests mode — may be detected as self-botting and can result in your account being suspended or permanently banned.\n\nIn addition, local AI/MCP clients connected to 127.0.0.1 will be able to read your Discord messages, channels, and account data (and perform actions if enabled).\n\nKeep Read-Only Mode, Require Approval, and Scope Allow-List enabled, and only enable MCP if you accept these risks.",
        zh_tw: "自動化使用者帳號違反 Discord 服務條款。使用 MCP 伺服器——尤其是在 API Requests 模式下——可能會被偵測為自機器人，導致帳號被停用或永久封鎖。\n\n此外，連線到 127.0.0.1 的本機 AI/MCP 用戶端將能讀取您的 Discord 訊息、頻道與帳號資料（若已啟用也能執行操作）。\n\n請保持唯讀模式、需要核准與範圍允許清單啟用，並僅在您接受這些風險時才啟用 MCP。",
        zh_cn: "自动化用户账号违反 Discord 服务条款。使用 MCP 服务器——尤其是在 API Requests 模式下——可能被检测为自机器人，导致账号被停用或永久封禁。\n\n此外，连接到 127.0.0.1 的本地 AI/MCP 客户端将能够读取您的 Discord 消息、频道和账号数据（如已启用也可执行操作）。\n\n请保持只读模式、需要批准和范围允许列表启用，并仅在您接受这些风险时才启用 MCP。",
        ja: "ユーザーアカウントの自動化は Discord の利用規約に違反します。MCP サーバーを使用すると——特に API Requests モードでは——セルフボットと検出され、アカウントが停止または永久 BAN される可能性があります。\n\nさらに、127.0.0.1 に接続されたローカルの AI/MCP クライアントは、Discord のメッセージ、チャンネル、アカウントデータを読み取れるようになります（有効な場合は操作も実行可能）。\n\n読み取り専用モード、承認必須、スコープ許可リストを有効のままにし、これらのリスクを承諾する場合のみ MCP を有効にしてください。",
        ko: "사용자 계정 자동화는 Discord 서비스 약관을 위반합니다. MCP 서버를 사용하면 — 특히 API Requests 모드에서 — 셀프봇으로 감지되어 계정이 정지되거나 영구 차단될 수 있습니다.\n\n또한 127.0.0.1에 연결된 로컬 AI/MCP 클라이언트가 Discord 메시지, 채널, 계정 데이터를 읽을 수 있게 됩니다(활성화 시 작업 수행도 가능).\n\n읽기 전용 모드, 승인 필요, 범위 허용 목록을 활성 상태로 유지하고 이러한 위험을 수용하는 경우에만 MCP를 활성화하세요.",
        de: "Die Automatisierung eines Benutzerkontos verstößt gegen die Discord-Nutzungsbedingungen. Die Verwendung des MCP-Servers — besonders im API-Requests-Modus — kann als Self-Botting erkannt werden und zur Sperrung oder permanenten Bannung deines Kontos führen.\n\nAußerdem können lokale AI/MCP-Clients, die mit 127.0.0.1 verbunden sind, deine Discord-Nachrichten, Kanäle und Kontodaten lesen (und bei Aktivierung Aktionen ausführen).\n\nLass den Nur-Lese-Modus, die Genehmigungspflicht und die Bereichs-Allowlist aktiviert und aktiviere MCP nur, wenn du diese Risiken akzeptierst.",
        fr: "L'automatisation d'un compte utilisateur viole les conditions d'utilisation de Discord. L'utilisation du serveur MCP — en particulier en mode API Requests — peut être détectée comme du self-bot et entraîner la suspension ou le bannissement permanent de votre compte.\n\nDe plus, les clients IA/MCP locaux connectés à 127.0.0.1 pourront lire vos messages, canaux et données de compte Discord (et effectuer des actions si activé).\n\nLaissez le mode lecture seule, l'approbation requise et la liste blanche de portée activés, et n'activez MCP que si vous acceptez ces risques.",
        es: "Automatizar una cuenta de usuario viola los Términos de servicio de Discord. Usar el servidor MCP —especialmente en modo API Requests— puede detectarse como self-bot y provocar la suspensión o el baneo permanente de tu cuenta.\n\nAdemás, los clientes locales de IA/MCP conectados a 127.0.0.1 podrán leer tus mensajes, canales y datos de cuenta de Discord (y realizar acciones si está activado).\n\nMantén activados el modo de solo lectura, la aprobación obligatoria y la lista de permitidos de alcance, y activa MCP solo si aceptas estos riesgos.",
        pt_br: "Automatizar uma conta de usuário viola os Termos de Serviço do Discord. Usar o servidor MCP — especialmente no modo API Requests — pode ser detectado como self-bot e resultar na suspensão ou banimento permanente da sua conta.\n\nAlém disso, clientes locais de IA/MCP conectados a 127.0.0.1 poderão ler suas mensagens, canais e dados da conta do Discord (e executar ações se ativado).\n\nMantenha o modo somente leitura, a aprovação obrigatória e a lista de permissões de escopo ativados, e só ative o MCP se aceitar esses riscos.",
        ru: "Автоматизация пользовательского аккаунта нарушает Условия использования Discord. Использование MCP-сервера — особенно в режиме API Requests — может быть обнаружено как селф-бот и привести к приостановке или постоянной блокировке аккаунта.\n\nКроме того, локальные AI/MCP-клиенты, подключённые к 127.0.0.1, смогут читать ваши сообщения, каналы и данные аккаунта Discord (а при включении — выполнять действия).\n\nОставляйте включёнными режим только чтения, обязательное подтверждение и белый список области действия, и включайте MCP только если принимаете эти риски.",
    )
}

pub fn tr_mcp_risk_confirm() -> &'static str {
    tr_lang!(
        en: "I Understand, Enable MCP",
        zh_tw: "我了解，啟用 MCP",
        zh_cn: "我了解，启用 MCP",
        ja: "理解しました、MCP を有効にする",
        ko: "이해했습니다, MCP 활성화",
        de: "Verstanden, MCP aktivieren",
        fr: "Je comprends, activer MCP",
        es: "Entiendo, activar MCP",
        pt_br: "Entendo, ativar MCP",
        ru: "Понимаю, включить MCP",
    )
}

pub fn tr_mcp_risk_checkbox() -> &'static str {
    tr_lang!(
        en: "Don't show this warning again",
        zh_tw: "不要再顯示此警告",
        zh_cn: "不再显示此警告",
        ja: "この警告を今後表示しない",
        ko: "이 경고를 다시 표시하지 않음",
        de: "Diese Warnung nicht mehr anzeigen",
        fr: "Ne plus afficher cet avertissement",
        es: "No volver a mostrar esta advertencia",
        pt_br: "Não mostrar este aviso novamente",
        ru: "Больше не показывать это предупреждение",
    )
}

// ---------------------------------------------------------------------------
// Misc tabs (Updater / Patch Helper / Backup)
// ---------------------------------------------------------------------------

pub fn tr_updater_repo_desc(build: &str) -> String {
    tr_fmt!(
            en: "Nickyangtpe/PhoenixVencord — Native Rust/GPUI build (pv-loader / pv-proxy). Target client: Discord Phoenix {build}.",
            zh_tw: "Nickyangtpe/PhoenixVencord — 原生 Rust/GPUI 版本（pv-loader / pv-proxy）。目標用戶端：Discord Phoenix {build}。",
            zh_cn: "Nickyangtpe/PhoenixVencord — 原生 Rust/GPUI 构建（pv-loader / pv-proxy）。目标客户端：Discord Phoenix {build}。",
            ja: "Nickyangtpe/PhoenixVencord — ネイティブ Rust/GPUI ビルド（pv-loader / pv-proxy）。対象クライアント：Discord Phoenix {build}。",
            ko: "Nickyangtpe/PhoenixVencord — 네이티브 Rust/GPUI 빌드(pv-loader / pv-proxy). 대상 클라이언트: Discord Phoenix {build}.",
            de: "Nickyangtpe/PhoenixVencord — Nativer Rust/GPUI-Build (pv-loader / pv-proxy). Ziel-Client: Discord Phoenix {build}.",
            fr: "Nickyangtpe/PhoenixVencord — version native Rust/GPUI (pv-loader / pv-proxy). Client cible : Discord Phoenix {build}.",
            es: "Nickyangtpe/PhoenixVencord — compilación nativa Rust/GPUI (pv-loader / pv-proxy). Cliente objetivo: Discord Phoenix {build}.",
            pt_br: "Nickyangtpe/PhoenixVencord — build nativo Rust/GPUI (pv-loader / pv-proxy). Cliente alvo: Discord Phoenix {build}.",
            ru: "Nickyangtpe/PhoenixVencord — нативная сборка Rust/GPUI (pv-loader / pv-proxy). Целевой клиент: Discord Phoenix {build}.",
        build = build,
    )
}

pub fn tr_patch_helper_target(build: &str, hooks_body: &str) -> String {
    tr_fmt!(
            en: "Target build: Discord Phoenix {build}\n{hooks_body}",
            zh_tw: "目標版本：Discord Phoenix {build}\n{hooks_body}",
            zh_cn: "目标版本：Discord Phoenix {build}\n{hooks_body}",
            ja: "対象ビルド：Discord Phoenix {build}\n{hooks_body}",
            ko: "대상 빌드: Discord Phoenix {build}\n{hooks_body}",
            de: "Ziel-Build: Discord Phoenix {build}\n{hooks_body}",
            fr: "Version cible : Discord Phoenix {build}\n{hooks_body}",
            es: "Compilación objetivo: Discord Phoenix {build}\n{hooks_body}",
            pt_br: "Build alvo: Discord Phoenix {build}\n{hooks_body}",
            ru: "Целевая сборка: Discord Phoenix {build}\n{hooks_body}",
        build = build,
        hooks_body = hooks_body,
    )
}

pub fn tr_backup_desc(json_len: usize) -> String {
    tr_fmt!(
            en: "You can import and export your Vencord settings as a JSON file. This allows you to easily transfer your settings to another device, or recover your settings after reinstalling Vencord or Discord.\nCurrent serialized PV_CONFIG size: {json_len} bytes.",
            zh_tw: "您可以將 Vencord 設定匯入或匯出為 JSON 檔案。這讓您能輕鬆將設定轉移到其他裝置，或在重新安裝 Vencord 或 Discord 後恢復設定。\n目前序列化的 PV_CONFIG 大小：{json_len} 位元組。",
            zh_cn: "您可以将 Vencord 设置导入或导出为 JSON 文件。这使您能够轻松将设置转移到其他设备，或在重新安装 Vencord 或 Discord 后恢复设置。\n当前序列化的 PV_CONFIG 大小：{json_len} 字节。",
            ja: "Vencord の設定を JSON ファイルとしてインポート/エクスポートできます。別のデバイスへの移行や、Vencord または Discord の再インストール後の復元が簡単になります。\n現在のシリアライズ済み PV_CONFIG サイズ：{json_len} バイト。",
            ko: "Vencord 설정을 JSON 파일로 가져오거나 내보낼 수 있습니다. 다른 기기로 쉽게 옮기거나 Vencord 또는 Discord를 재설치한 후 설정을 복구할 수 있습니다.\n현재 직렬화된 PV_CONFIG 크기: {json_len}바이트.",
            de: "Du kannst deine Vencord-Einstellungen als JSON-Datei importieren und exportieren. So kannst du sie einfach auf ein anderes Gerät übertragen oder nach einer Neuinstallation von Vencord oder Discord wiederherstellen.\nAktuelle serialisierte PV_CONFIG-Größe: {json_len} Bytes.",
            fr: "Vous pouvez importer et exporter vos paramètres Vencord au format JSON. Cela facilite le transfert vers un autre appareil ou la récupération après une réinstallation de Vencord ou Discord.\nTaille actuelle de PV_CONFIG sérialisé : {json_len} octets.",
            es: "Puedes importar y exportar tus ajustes de Vencord como archivo JSON. Así puedes transferirlos fácilmente a otro dispositivo o recuperarlos tras reinstalar Vencord o Discord.\nTamaño actual de PV_CONFIG serializado: {json_len} bytes.",
            pt_br: "Você pode importar e exportar suas configurações do Vencord como um arquivo JSON. Isso permite transferi-las facilmente para outro dispositivo ou recuperá-las após reinstalar o Vencord ou o Discord.\nTamanho atual do PV_CONFIG serializado: {json_len} bytes.",
            ru: "Вы можете импортировать и экспортировать настройки Vencord в виде JSON-файла. Это позволяет легко перенести настройки на другое устройство или восстановить их после переустановки Vencord или Discord.\nТекущий размер сериализованного PV_CONFIG: {json_len} байт.",
        json_len = json_len,
    )
}

pub fn tr_backup_list_text() -> &'static str {
    tr_lang!(
        en: "— Custom QuickCSS\n— Theme Links\n— Plugin Settings",
        zh_tw: "— 自訂 QuickCSS\n— 主題連結\n— 外掛設定",
        zh_cn: "— 自定义 QuickCSS\n— 主题链接\n— 插件设置",
        ja: "— カスタム QuickCSS\n— テーマリンク\n— プラグイン設定",
        ko: "— 사용자 지정 QuickCSS\n— 테마 링크\n— 플러그인 설정",
        de: "— Benutzerdefiniertes QuickCSS\n— Theme-Links\n— Plugin-Einstellungen",
        fr: "— QuickCSS personnalisé\n— Liens de thèmes\n— Paramètres des extensions",
        es: "— QuickCSS personalizado\n— Enlaces de temas\n— Ajustes de complementos",
        pt_br: "— QuickCSS personalizado\n— Links de temas\n— Configurações de plugins",
        ru: "— Пользовательский QuickCSS\n— Ссылки на темы\n— Настройки плагинов",
    )
}

// ---------------------------------------------------------------------------
// Logging tab & handlers
// ---------------------------------------------------------------------------

pub fn tr_log_inherit(level: &str) -> String {
    tr_fmt!(
            en: "inherit ({level})",
            zh_tw: "繼承（{level}）",
            zh_cn: "继承（{level}）",
            ja: "継承（{level}）",
            ko: "상속 ({level})",
            de: "erben ({level})",
            fr: "hériter ({level})",
            es: "heredar ({level})",
            pt_br: "herdar ({level})",
            ru: "наследовать ({level})",
        level = level,
    )
}

pub fn tr_log_level_title(level: &str) -> &'static str {
    match level {
        "off" => tr_lang!(
            en: "Off",
            zh_tw: "關閉",
            zh_cn: "关闭",
            ja: "オフ",
            ko: "끄기",
            de: "Aus",
            fr: "Désactivé",
            es: "Desactivado",
            pt_br: "Desativado",
            ru: "Выкл",
        ),
        "error" => tr_lang!(
            en: "Error",
            zh_tw: "錯誤",
            zh_cn: "错误",
            ja: "エラー",
            ko: "오류",
            de: "Fehler",
            fr: "Erreur",
            es: "Error",
            pt_br: "Erro",
            ru: "Ошибка",
        ),
        "warn" => tr_lang!(
            en: "Warn",
            zh_tw: "警告",
            zh_cn: "警告",
            ja: "警告",
            ko: "경고",
            de: "Warnung",
            fr: "Avertissement",
            es: "Advertencia",
            pt_br: "Aviso",
            ru: "Предупр",
        ),
        "debug" => tr_lang!(
            en: "Debug",
            zh_tw: "除錯",
            zh_cn: "调试",
            ja: "デバッグ",
            ko: "디버그",
            de: "Debug",
            fr: "Débogage",
            es: "Depuración",
            pt_br: "Depuração",
            ru: "Отладка",
        ),
        "trace" => tr_lang!(
            en: "Trace",
            zh_tw: "追蹤",
            zh_cn: "追踪",
            ja: "トレース",
            ko: "추적",
            de: "Trace",
            fr: "Trace",
            es: "Rastreo",
            pt_br: "Rastreamento",
            ru: "Трассировка",
        ),
        _ => tr_lang!(
            en: "Info",
            zh_tw: "資訊",
            zh_cn: "信息",
            ja: "情報",
            ko: "정보",
            de: "Info",
            fr: "Info",
            es: "Info",
            pt_br: "Info",
            ru: "Инфо",
        ),
    }
}

pub fn tr_log_plugin_levels_title() -> &'static str {
    tr_lang!(
        en: "Per-Plugin Log Levels (click to cycle Inherit / Off / Error / Warn / Info / Debug / Trace)",
        zh_tw: "個別外掛日誌等級（點擊切換 繼承 / 關閉 / 錯誤 / 警告 / 資訊 / 除錯 / 追蹤）",
        zh_cn: "单个插件日志级别（点击切换 继承 / 关闭 / 错误 / 警告 / 信息 / 调试 / 追踪）",
        ja: "プラグイン別ログレベル（クリックで 継承 / オフ / エラー / 警告 / 情報 / デバッグ / トレース を切替）",
        ko: "플러그인별 로그 수준 (클릭하여 상속 / 끄기 / 오류 / 경고 / 정보 / 디버그 / 추적 순환)",
        de: "Protokollstufen pro Plugin (klicken zum Wechseln: Erben / Aus / Fehler / Warnung / Info / Debug / Trace)",
        fr: "Niveaux de journal par extension (cliquer pour alterner Hériter / Désactivé / Erreur / Avertissement / Info / Débogage / Trace)",
        es: "Niveles de registro por complemento (clic para alternar Heredar / Desactivado / Error / Advertencia / Info / Depuración / Rastreo)",
        pt_br: "Níveis de log por plugin (clique para alternar Herdar / Desativado / Erro / Aviso / Info / Depuração / Rastreamento)",
        ru: "Уровни журнала для плагинов (нажмите для переключения: Наследовать / Выкл / Ошибка / Предупр / Инфо / Отладка / Трассировка)",
    )
}

pub fn tr_log_plugin_levels_desc() -> &'static str {
    tr_lang!(
        en: "Overrides the plugin chain log level for one plugin id. Inherit uses the global level for plugin events.",
        zh_tw: "覆寫單一外掛 ID 的外掛鏈日誌等級。繼承會使用全域等級處理外掛事件。",
        zh_cn: "覆盖单个插件 ID 的插件链日志级别。继承会使用全局级别处理插件事件。",
        ja: "1 つのプラグイン ID に対するプラグインチェーンのログレベルを上書きします。継承はプラグインイベントにグローバルレベルを使用します。",
        ko: "하나의 플러그인 ID에 대한 플러그인 체인 로그 수준을 재정의합니다. 상속은 플러그인 이벤트에 전역 수준을 사용합니다.",
        de: "Überschreibt die Protokollstufe der Plugin-Kette für eine Plugin-ID. Erben verwendet die globale Stufe für Plugin-Ereignisse.",
        fr: "Remplace le niveau de journal de la chaîne d'extensions pour un ID d'extension. Hériter utilise le niveau global pour les événements d'extension.",
        es: "Anula el nivel de registro de la cadena de complementos para un ID de complemento. Heredar usa el nivel global para los eventos de complementos.",
        pt_br: "Substitui o nível de log da cadeia de plugins para um ID de plugin. Herdar usa o nível global para eventos de plugins.",
        ru: "Переопределяет уровень журнала цепочки плагинов для одного ID плагина. Наследовать использует глобальный уровень для событий плагинов.",
    )
}

pub fn tr_logging_paths_title() -> &'static str {
    tr_lang!(
        en: "Logging Paths",
        zh_tw: "日誌路徑",
        zh_cn: "日志路径",
        ja: "ログパス",
        ko: "로그 경로",
        de: "Protokollpfade",
        fr: "Chemins de journalisation",
        es: "Rutas de registro",
        pt_br: "Caminhos de log",
        ru: "Пути журналов",
    )
}

pub fn tr_logging_paths_body(log_path: &str, cfg_path: &str) -> String {
    tr_fmt!(
            en: "Loader log file:\n{log}\n\nConfig file:\n{cfg}\n\nInjector/crash watcher use PV_LOG when set; otherwise the loader log path above.\n\nEdit [logging] in config.toml or use this Logging tab to change the master switch, global level, categories, and per-plugin levels.",
            zh_tw: "載入器日誌檔案：\n{log}\n\n設定檔：\n{cfg}\n\n注入器/當機監看程式在設定 PV_LOG 時使用它；否則使用上方的載入器日誌路徑。\n\n編輯 config.toml 中的 [logging] 或使用此日誌分頁來變更主開關、全域等級、分類與個別外掛等級。",
            zh_cn: "加载器日志文件：\n{log}\n\n配置文件：\n{cfg}\n\n注入器/崩溃监视器在设置 PV_LOG 时使用它；否则使用上方的加载器日志路径。\n\n编辑 config.toml 中的 [logging] 或使用此日志标签页更改主开关、全局级别、分类和单个插件级别。",
            ja: "ローダーログファイル：\n{log}\n\n設定ファイル：\n{cfg}\n\nインジェクター/クラッシュ監視は PV_LOG が設定されている場合それを使用し、それ以外は上記のローダーログパスを使用します。\n\nconfig.toml の [logging] を編集するか、このログタブでマスタースイッチ、グローバルレベル、カテゴリ、プラグイン別レベルを変更してください。",
            ko: "로더 로그 파일:\n{log}\n\n설정 파일:\n{cfg}\n\n인젝터/충돌 감시기는 PV_LOG가 설정되면 이를 사용하고, 그렇지 않으면 위의 로더 로그 경로를 사용합니다.\n\nconfig.toml의 [logging]을 편집하거나 이 로그 탭에서 마스터 스위치, 전역 수준, 카테고리, 플러그인별 수준을 변경하세요.",
            de: "Loader-Protokolldatei:\n{log}\n\nKonfigurationsdatei:\n{cfg}\n\nInjector/Crash-Watcher verwenden PV_LOG, wenn gesetzt; andernfalls den obigen Loader-Protokollpfad.\n\nBearbeite [logging] in config.toml oder nutze diesen Logging-Tab, um den Hauptschalter, die globale Stufe, Kategorien und Plugin-Stufen zu ändern.",
            fr: "Fichier journal du chargeur :\n{log}\n\nFichier de configuration :\n{cfg}\n\nL'injecteur/surveillance des plantages utilise PV_LOG s'il est défini ; sinon le chemin du journal du chargeur ci-dessus.\n\nModifiez [logging] dans config.toml ou utilisez cet onglet Journalisation pour changer l'interrupteur principal, le niveau global, les catégories et les niveaux par extension.",
            es: "Archivo de registro del cargador:\n{log}\n\nArchivo de configuración:\n{cfg}\n\nEl inyector/vigilante de fallos usa PV_LOG si está definido; de lo contrario, la ruta del registro del cargador anterior.\n\nEdita [logging] en config.toml o usa esta pestaña de Registro para cambiar el interruptor maestro, el nivel global, las categorías y los niveles por complemento.",
            pt_br: "Arquivo de log do carregador:\n{log}\n\nArquivo de configuração:\n{cfg}\n\nO injetor/monitor de falhas usa PV_LOG quando definido; caso contrário, o caminho de log do carregador acima.\n\nEdite [logging] em config.toml ou use esta aba de Log para alterar o interruptor mestre, o nível global, as categorias e os níveis por plugin.",
            ru: "Файл журнала загрузчика:\n{log}\n\nФайл конфигурации:\n{cfg}\n\nИнжектор/наблюдатель сбоев использует PV_LOG, если он задан; иначе используется путь журнала загрузчика выше.\n\nОтредактируйте [logging] в config.toml или используйте эту вкладку «Журнал», чтобы изменить главный переключатель, глобальный уровень, категории и уровни плагинов.",
        log = log_path,
        cfg = cfg_path,
    )
}

pub fn tr_logging_reset_done() -> &'static str {
    tr_lang!(
        en: "Logging configuration reset to defaults.",
        zh_tw: "日誌設定已重設為預設值。",
        zh_cn: "日志设置已重置为默认值。",
        ja: "ログ設定を既定値にリセットしました。",
        ko: "로그 설정이 기본값으로 재설정되었습니다.",
        de: "Protokollkonfiguration auf Standardwerte zurückgesetzt.",
        fr: "Configuration de journalisation réinitialisée par défaut.",
        es: "Configuración de registro restablecida a los valores predeterminados.",
        pt_br: "Configuração de log redefinida para o padrão.",
        ru: "Конфигурация журналирования сброшена по умолчанию.",
    )
}

pub fn tr_log_global_level(level: &str) -> String {
    tr_fmt!(
            en: "Global log level: {level}",
            zh_tw: "全域日誌等級：{level}",
            zh_cn: "全局日志级别：{level}",
            ja: "グローバルログレベル：{level}",
            ko: "전역 로그 수준: {level}",
            de: "Globale Protokollstufe: {level}",
            fr: "Niveau de journal global : {level}",
            es: "Nivel de registro global: {level}",
            pt_br: "Nível de log global: {level}",
            ru: "Глобальный уровень журнала: {level}",
        level = level,
    )
}

pub fn tr_log_category_level(cat: &str, level: &str) -> String {
    tr_fmt!(
            en: "Category {cat} log level: {level}",
            zh_tw: "分類 {cat} 日誌等級：{level}",
            zh_cn: "分类 {cat} 日志级别：{level}",
            ja: "カテゴリ {cat} のログレベル：{level}",
            ko: "카테고리 {cat} 로그 수준: {level}",
            de: "Protokollstufe für Kategorie {cat}: {level}",
            fr: "Niveau de journal de la catégorie {cat} : {level}",
            es: "Nivel de registro de la categoría {cat}: {level}",
            pt_br: "Nível de log da categoria {cat}: {level}",
            ru: "Уровень журнала категории {cat}: {level}",
        cat = cat,
        level = level,
    )
}

pub fn tr_log_category_inherit(cat: &str) -> String {
    tr_fmt!(
            en: "Category {cat} log level: inherit global",
            zh_tw: "分類 {cat} 日誌等級：繼承全域",
            zh_cn: "分类 {cat} 日志级别：继承全局",
            ja: "カテゴリ {cat} のログレベル：グローバルを継承",
            ko: "카테고리 {cat} 로그 수준: 전역 상속",
            de: "Protokollstufe für Kategorie {cat}: global erben",
            fr: "Niveau de journal de la catégorie {cat} : hériter du global",
            es: "Nivel de registro de la categoría {cat}: heredar global",
            pt_br: "Nível de log da categoria {cat}: herdar global",
            ru: "Уровень журнала категории {cat}: наследовать глобальный",
        cat = cat,
    )
}

pub fn tr_log_plugin_level(plugin_id: &str, level: &str) -> String {
    tr_fmt!(
            en: "Plugin {plugin_id} log level: {level}",
            zh_tw: "外掛 {plugin_id} 日誌等級：{level}",
            zh_cn: "插件 {plugin_id} 日志级别：{level}",
            ja: "プラグイン {plugin_id} のログレベル：{level}",
            ko: "플러그인 {plugin_id} 로그 수준: {level}",
            de: "Protokollstufe für Plugin {plugin_id}: {level}",
            fr: "Niveau de journal de l'extension {plugin_id} : {level}",
            es: "Nivel de registro del complemento {plugin_id}: {level}",
            pt_br: "Nível de log do plugin {plugin_id}: {level}",
            ru: "Уровень журнала плагина {plugin_id}: {level}",
        plugin_id = plugin_id,
        level = level,
    )
}

pub fn tr_log_plugin_inherit(plugin_id: &str) -> String {
    tr_fmt!(
            en: "Plugin {plugin_id} log level: inherit global",
            zh_tw: "外掛 {plugin_id} 日誌等級：繼承全域",
            zh_cn: "插件 {plugin_id} 日志级别：继承全局",
            ja: "プラグイン {plugin_id} のログレベル：グローバルを継承",
            ko: "플러그인 {plugin_id} 로그 수준: 전역 상속",
            de: "Protokollstufe für Plugin {plugin_id}: global erben",
            fr: "Niveau de journal de l'extension {plugin_id} : hériter du global",
            es: "Nivel de registro del complemento {plugin_id}: heredar global",
            pt_br: "Nível de log do plugin {plugin_id}: herdar global",
            ru: "Уровень журнала плагина {plugin_id}: наследовать глобальный",
        plugin_id = plugin_id,
    )
}

pub fn tr_log_file_logging(on: bool) -> String {
    tr_fmt!(
            en: "File logging {}",
            zh_tw: "檔案日誌 {}",
            zh_cn: "文件日志 {}",
            ja: "ファイルログ {}",
            ko: "파일 로깅 {}",
            de: "Dateiprotokollierung {}",
            fr: "Journalisation fichier {}",
            es: "Registro en archivo {}",
            pt_br: "Log em arquivo {}",
            ru: "Журнал в файл {}",
        if on { tr_state_enabled() } else { tr_state_disabled() },
    )
}

pub fn tr_log_payload_previews(on: bool) -> String {
    tr_fmt!(
            en: "Log payload previews {}",
            zh_tw: "記錄載荷預覽 {}",
            zh_cn: "记录载荷预览 {}",
            ja: "ペイロードプレビューを記録 {}",
            ko: "페이로드 미리보기 기록 {}",
            de: "Payload-Vorschau protokollieren {}",
            fr: "Aperçus de charge utile {}",
            es: "Vistas previas de carga {}",
            pt_br: "Pré-visualizações de payload {}",
            ru: "Предпросмотр полезной нагрузки {}",
        if on { tr_state_enabled_redacted() } else { tr_state_disabled() },
    )
}

// ---------------------------------------------------------------------------
// Click-dispatch dialogs & status toasts
// ---------------------------------------------------------------------------

pub fn tr_opened_settings_log_folder(path: &str) -> String {
    tr_fmt!(
            en: "Opened settings/log folder: {path}",
            zh_tw: "已開啟設定/日誌資料夾：{path}",
            zh_cn: "已打开设置/日志文件夹：{path}",
            ja: "設定/ログフォルダーを開きました：{path}",
            ko: "설정/로그 폴더를 열었습니다: {path}",
            de: "Einstellungs-/Protokollordner geöffnet: {path}",
            fr: "Dossier paramètres/journaux ouvert : {path}",
            es: "Carpeta de ajustes/registros abierta: {path}",
            pt_br: "Pasta de configurações/logs aberta: {path}",
            ru: "Открыта папка настроек/журналов: {path}",
        path = path,
    )
}

pub fn tr_opened_settings_folder(path: &str) -> String {
    tr_fmt!(
            en: "Opened settings folder: {path}",
            zh_tw: "已開啟設定資料夾：{path}",
            zh_cn: "已打开设置文件夹：{path}",
            ja: "設定フォルダーを開きました：{path}",
            ko: "설정 폴더를 열었습니다: {path}",
            de: "Einstellungsordner geöffnet: {path}",
            fr: "Dossier de paramètres ouvert : {path}",
            es: "Carpeta de ajustes abierta: {path}",
            pt_br: "Pasta de configurações aberta: {path}",
            ru: "Открыта папка настроек: {path}",
        path = path,
    )
}

pub fn tr_opened_themes_folder(path: &str) -> String {
    tr_fmt!(
            en: "Opened themes folder: {path}",
            zh_tw: "已開啟主題資料夾：{path}",
            zh_cn: "已打开主题文件夹：{path}",
            ja: "テーマフォルダーを開きました：{path}",
            ko: "테마 폴더를 열었습니다: {path}",
            de: "Theme-Ordner geöffnet: {path}",
            fr: "Dossier des thèmes ouvert : {path}",
            es: "Carpeta de temas abierta: {path}",
            pt_br: "Pasta de temas aberta: {path}",
            ru: "Открыта папка тем: {path}",
        path = path,
    )
}

pub fn tr_opened_quickcss(path: &str) -> String {
    tr_fmt!(
            en: "Opened QuickCSS: {path}",
            zh_tw: "已開啟 QuickCSS：{path}",
            zh_cn: "已打开 QuickCSS：{path}",
            ja: "QuickCSS を開きました：{path}",
            ko: "QuickCSS를 열었습니다: {path}",
            de: "QuickCSS geöffnet: {path}",
            fr: "QuickCSS ouvert : {path}",
            es: "QuickCSS abierto: {path}",
            pt_br: "QuickCSS aberto: {path}",
            ru: "Открыт QuickCSS: {path}",
        path = path,
    )
}

pub fn tr_opened_standalone_settings() -> &'static str {
    tr_lang!(
        en: "Opened standalone Vencord Settings window (Ctrl+Shift+V).",
        zh_tw: "已開啟獨立 Vencord 設定視窗（Ctrl+Shift+V）。",
        zh_cn: "已打开独立 Vencord 设置窗口（Ctrl+Shift+V）。",
        ja: "独立 Vencord 設定ウィンドウを開きました（Ctrl+Shift+V）。",
        ko: "독립 Vencord 설정 창을 열었습니다 (Ctrl+Shift+V).",
        de: "Eigenständiges Vencord-Einstellungsfenster geöffnet (Strg+Umschalt+V).",
        fr: "Fenêtre de paramètres Vencord autonome ouverte (Ctrl+Maj+V).",
        es: "Ventana independiente de ajustes de Vencord abierta (Ctrl+Mayús+V).",
        pt_br: "Janela independente de configurações do Vencord aberta (Ctrl+Shift+V).",
        ru: "Открыто отдельное окно настроек Vencord (Ctrl+Shift+V).",
    )
}

pub fn tr_donate_title() -> &'static str {
    tr_lang!(
        en: "Support Vencord / PhoenixVencord",
        zh_tw: "支持 Vencord / PhoenixVencord",
        zh_cn: "支持 Vencord / PhoenixVencord",
        ja: "Vencord / PhoenixVencord を支援",
        ko: "Vencord / PhoenixVencord 후원",
        de: "Vencord / PhoenixVencord unterstützen",
        fr: "Soutenir Vencord / PhoenixVencord",
        es: "Apoyar a Vencord / PhoenixVencord",
        pt_br: "Apoiar Vencord / PhoenixVencord",
        ru: "Поддержать Vencord / PhoenixVencord",
    )
}

pub fn tr_donate_body() -> &'static str {
    tr_lang!(
        en: "PhoenixVencord is an independent native Rust + GPUI port inspired by upstream Vencord (GPL-3.0-or-later).\n\nUpstream Vencord: https://github.com/Vendicated/Vencord\nPhoenixVencord: https://github.com/Nickyangtpe/PhoenixVencord",
        zh_tw: "PhoenixVencord 是受上游 Vencord（GPL-3.0-or-later）啟發的獨立原生 Rust + GPUI 移植版本。\n\n上游 Vencord：https://github.com/Vendicated/Vencord\nPhoenixVencord：https://github.com/Nickyangtpe/PhoenixVencord",
        zh_cn: "PhoenixVencord 是受上游 Vencord（GPL-3.0-or-later）启发的独立原生 Rust + GPUI 移植版本。\n\n上游 Vencord：https://github.com/Vendicated/Vencord\nPhoenixVencord：https://github.com/Nickyangtpe/PhoenixVencord",
        ja: "PhoenixVencord は上流の Vencord（GPL-3.0-or-later）に触発された独立したネイティブ Rust + GPUI ポートです。\n\n上流 Vencord：https://github.com/Vendicated/Vencord\nPhoenixVencord：https://github.com/Nickyangtpe/PhoenixVencord",
        ko: "PhoenixVencord는 업스트림 Vencord(GPL-3.0-or-later)에서 영감을 받은 독립적인 네이티브 Rust + GPUI 포트입니다.\n\n업스트림 Vencord: https://github.com/Vendicated/Vencord\nPhoenixVencord: https://github.com/Nickyangtpe/PhoenixVencord",
        de: "PhoenixVencord ist ein unabhängiger nativer Rust + GPUI-Port, inspiriert vom Upstream-Vencord (GPL-3.0-or-later).\n\nUpstream-Vencord: https://github.com/Vendicated/Vencord\nPhoenixVencord: https://github.com/Nickyangtpe/PhoenixVencord",
        fr: "PhoenixVencord est un port natif indépendant Rust + GPUI inspiré du Vencord amont (GPL-3.0-or-later).\n\nVencord amont : https://github.com/Vendicated/Vencord\nPhoenixVencord : https://github.com/Nickyangtpe/PhoenixVencord",
        es: "PhoenixVencord es un port nativo independiente de Rust + GPUI inspirado en el Vencord original (GPL-3.0-or-later).\n\nVencord original: https://github.com/Vendicated/Vencord\nPhoenixVencord: https://github.com/Nickyangtpe/PhoenixVencord",
        pt_br: "PhoenixVencord é um port nativo independente em Rust + GPUI inspirado no Vencord original (GPL-3.0-or-later).\n\nVencord original: https://github.com/Vendicated/Vencord\nPhoenixVencord: https://github.com/Nickyangtpe/PhoenixVencord",
        ru: "PhoenixVencord — независимый нативный порт на Rust + GPUI, вдохновлённый оригинальным Vencord (GPL-3.0-or-later).\n\nОригинальный Vencord: https://github.com/Vendicated/Vencord\nPhoenixVencord: https://github.com/Nickyangtpe/PhoenixVencord",
    )
}

pub fn tr_opened_github() -> &'static str {
    tr_lang!(
        en: "Opened PhoenixVencord GitHub repository.",
        zh_tw: "已開啟 PhoenixVencord GitHub 儲存庫。",
        zh_cn: "已打开 PhoenixVencord GitHub 仓库。",
        ja: "PhoenixVencord の GitHub リポジトリを開きました。",
        ko: "PhoenixVencord GitHub 저장소를 열었습니다.",
        de: "PhoenixVencord-GitHub-Repository geöffnet.",
        fr: "Dépôt GitHub PhoenixVencord ouvert.",
        es: "Repositorio de GitHub de PhoenixVencord abierto.",
        pt_br: "Repositório do PhoenixVencord no GitHub aberto.",
        ru: "Открыт репозиторий PhoenixVencord на GitHub.",
    )
}

pub fn tr_language_status(label: &str) -> String {
    tr_fmt!(
            en: "Language: {label}",
            zh_tw: "語言：{label}",
            zh_cn: "语言：{label}",
            ja: "言語：{label}",
            ko: "언어: {label}",
            de: "Sprache: {label}",
            fr: "Langue : {label}",
            es: "Idioma: {label}",
            pt_br: "Idioma: {label}",
            ru: "Язык: {label}",
        label = label,
    )
}

pub fn tr_build_info_title() -> &'static str {
    tr_lang!(
        en: "Build Information",
        zh_tw: "建置資訊",
        zh_cn: "构建信息",
        ja: "ビルド情報",
        ko: "빌드 정보",
        de: "Build-Informationen",
        fr: "Informations de version",
        es: "Información de compilación",
        pt_br: "Informações da build",
        ru: "Информация о сборке",
    )
}

#[allow(clippy::too_many_arguments)]
pub fn tr_build_info_body(
    build: &str,
    timestamp: &str,
    size_of_image: &str,
    enabled: &str,
    total: &str,
    sidebar_rva: &str,
    settings_rva: &str,
) -> String {
    tr_fmt!(
            en: "PhoenixVencord Native (pv-loader)\nTarget Client: Discord Phoenix {build}\nPE TimeDateStamp: {timestamp}\nPE SizeOfImage: {size_of_image}\nEnabled Plugins: {enabled}/{total}\nSidebar Hook RVA: {sidebar_rva}\nSettings Section RVA: {settings_rva}",
            zh_tw: "PhoenixVencord 原生版（pv-loader）\n目標用戶端：Discord Phoenix {build}\nPE TimeDateStamp：{timestamp}\nPE SizeOfImage：{size_of_image}\n已啟用外掛：{enabled}/{total}\n側欄 Hook RVA：{sidebar_rva}\n設定區段 RVA：{settings_rva}",
            zh_cn: "PhoenixVencord 原生版（pv-loader）\n目标客户端：Discord Phoenix {build}\nPE TimeDateStamp：{timestamp}\nPE SizeOfImage：{size_of_image}\n已启用插件：{enabled}/{total}\n侧栏 Hook RVA：{sidebar_rva}\n设置区段 RVA：{settings_rva}",
            ja: "PhoenixVencord ネイティブ (pv-loader)\n対象クライアント：Discord Phoenix {build}\nPE TimeDateStamp：{timestamp}\nPE SizeOfImage：{size_of_image}\n有効なプラグイン：{enabled}/{total}\nサイドバー Hook RVA：{sidebar_rva}\n設定セクション RVA：{settings_rva}",
            ko: "PhoenixVencord 네이티브 (pv-loader)\n대상 클라이언트: Discord Phoenix {build}\nPE TimeDateStamp: {timestamp}\nPE SizeOfImage: {size_of_image}\n활성화된 플러그인: {enabled}/{total}\n사이드바 Hook RVA: {sidebar_rva}\n설정 섹션 RVA: {settings_rva}",
            de: "PhoenixVencord Native (pv-loader)\nZiel-Client: Discord Phoenix {build}\nPE TimeDateStamp: {timestamp}\nPE SizeOfImage: {size_of_image}\nAktivierte Plugins: {enabled}/{total}\nSidebar-Hook-RVA: {sidebar_rva}\nEinstellungsbereich-RVA: {settings_rva}",
            fr: "PhoenixVencord natif (pv-loader)\nClient cible : Discord Phoenix {build}\nPE TimeDateStamp : {timestamp}\nPE SizeOfImage : {size_of_image}\nExtensions activées : {enabled}/{total}\nRVA du hook de barre latérale : {sidebar_rva}\nRVA de la section Paramètres : {settings_rva}",
            es: "PhoenixVencord nativo (pv-loader)\nCliente objetivo: Discord Phoenix {build}\nPE TimeDateStamp: {timestamp}\nPE SizeOfImage: {size_of_image}\nComplementos activados: {enabled}/{total}\nRVA del hook de barra lateral: {sidebar_rva}\nRVA de la sección de ajustes: {settings_rva}",
            pt_br: "PhoenixVencord Nativo (pv-loader)\nCliente alvo: Discord Phoenix {build}\nPE TimeDateStamp: {timestamp}\nPE SizeOfImage: {size_of_image}\nPlugins ativados: {enabled}/{total}\nRVA do hook da barra lateral: {sidebar_rva}\nRVA da seção de configurações: {settings_rva}",
            ru: "PhoenixVencord Native (pv-loader)\nЦелевой клиент: Discord Phoenix {build}\nPE TimeDateStamp: {timestamp}\nPE SizeOfImage: {size_of_image}\nВключённые плагины: {enabled}/{total}\nRVA хука боковой панели: {sidebar_rva}\nRVA раздела настроек: {settings_rva}",
        build = build,
        timestamp = timestamp,
        size_of_image = size_of_image,
        enabled = enabled,
        total = total,
        sidebar_rva = sidebar_rva,
        settings_rva = settings_rva,
    )
}

pub fn tr_cloud_inactive_title() -> &'static str {
    tr_lang!(
        en: "Cloud Integrations",
        zh_tw: "雲端整合",
        zh_cn: "云端集成",
        ja: "クラウド連携",
        ko: "클라우드 연동",
        de: "Cloud-Integrationen",
        fr: "Intégrations cloud",
        es: "Integraciones en la nube",
        pt_br: "Integrações em nuvem",
        ru: "Облачные интеграции",
    )
}

pub fn tr_cloud_inactive_body() -> &'static str {
    tr_lang!(
        en: "Vencord Cloud sync is not yet active on native Discord Phoenix builds.\n\nUse 'Backup & Restore' to export or import your settings as JSON locally.",
        zh_tw: "Vencord 雲端同步在原生 Discord Phoenix 版本尚未啟用。\n\n請使用「備份與還原」在本機匯出或匯入 JSON 設定。",
        zh_cn: "Vencord 云端同步在原生 Discord Phoenix 构建中尚未启用。\n\n请使用“备份与恢复”在本地导出或导入 JSON 设置。",
        ja: "Vencord クラウド同期はネイティブ Discord Phoenix ビルドではまだ有効ではありません。\n\n「バックアップと復元」を使って設定をローカルで JSON としてエクスポートまたはインポートしてください。",
        ko: "Vencord 클라우드 동기화는 네이티브 Discord Phoenix 빌드에서 아직 활성화되지 않았습니다.\n\n'백업 및 복원'을 사용하여 설정을 로컬 JSON으로 내보내거나 가져오세요.",
        de: "Die Vencord-Cloud-Synchronisierung ist in nativen Discord-Phoenix-Builds noch nicht aktiv.\n\nVerwende „Sichern & Wiederherstellen“, um deine Einstellungen lokal als JSON zu exportieren oder zu importieren.",
        fr: "La synchronisation Vencord Cloud n'est pas encore active sur les versions natives Discord Phoenix.\n\nUtilisez « Sauvegarde et restauration » pour exporter ou importer vos paramètres en JSON localement.",
        es: "La sincronización de Vencord Cloud aún no está activa en las compilaciones nativas de Discord Phoenix.\n\nUsa «Copia de seguridad y restauración» para exportar o importar tus ajustes como JSON localmente.",
        pt_br: "A sincronização do Vencord Cloud ainda não está ativa em builds nativos do Discord Phoenix.\n\nUse 'Backup e Restauração' para exportar ou importar suas configurações como JSON localmente.",
        ru: "Облачная синхронизация Vencord ещё не активна в нативных сборках Discord Phoenix.\n\nИспользуйте «Резервное копирование и восстановление», чтобы экспортировать или импортировать настройки в виде JSON локально.",
    )
}

pub fn tr_reset_plugin_settings(name: &str) -> String {
    tr_fmt!(
            en: "Reset {name} settings to defaults.",
            zh_tw: "已將 {name} 設定重設為預設值。",
            zh_cn: "已将 {name} 设置重置为默认值。",
            ja: "{name} の設定を既定値にリセットしました。",
            ko: "{name} 설정을 기본값으로 재설정했습니다.",
            de: "{name}-Einstellungen auf Standardwerte zurückgesetzt.",
            fr: "Paramètres de {name} réinitialisés par défaut.",
            es: "Ajustes de {name} restablecidos a los valores predeterminados.",
            pt_br: "Configurações de {name} redefinidas para o padrão.",
            ru: "Настройки {name} сброшены по умолчанию.",
        name = name,
    )
}

pub fn tr_plugin_ui_elements_title() -> &'static str {
    tr_lang!(
        en: "Manage plugin UI elements",
        zh_tw: "管理外掛 UI 元素",
        zh_cn: "管理插件 UI 元素",
        ja: "プラグイン UI 要素を管理",
        ko: "플러그인 UI 요소 관리",
        de: "Plugin-UI-Elemente verwalten",
        fr: "Gérer les éléments d'interface des extensions",
        es: "Gestionar elementos de UI de complementos",
        pt_br: "Gerenciar elementos de UI de plugins",
        ru: "Управление элементами интерфейса плагинов",
    )
}

pub fn tr_plugin_ui_elements_body() -> &'static str {
    tr_lang!(
        en: "Chatbar Buttons & Message Popover Buttons\n\nOn Discord Phoenix (native Rust + GPUI), plugin UI actions are integrated directly into native context menus and the Plugins tab.\n\nNo extra chatbar or hover popover buttons are currently registered.",
        zh_tw: "聊天列按鈕與訊息彈出按鈕\n\n在 Discord Phoenix（原生 Rust + GPUI）上，外掛 UI 操作已直接整合至原生右鍵選單與外掛分頁。\n\n目前未註冊額外的聊天列或懸停彈出按鈕。",
        zh_cn: "聊天栏按钮与消息弹出按钮\n\n在 Discord Phoenix（原生 Rust + GPUI）上，插件 UI 操作已直接集成到原生右键菜单和插件标签页。\n\n目前未注册额外的聊天栏或悬停弹出按钮。",
        ja: "チャットバーのボタンとメッセージポップオーバーのボタン\n\nDiscord Phoenix（ネイティブ Rust + GPUI）では、プラグインの UI アクションはネイティブのコンテキストメニューとプラグインタブに直接統合されています。\n\n現在、追加のチャットバーやホバーポップオーバーのボタンは登録されていません。",
        ko: "채팅바 버튼 및 메시지 팝오버 버튼\n\nDiscord Phoenix(네이티브 Rust + GPUI)에서는 플러그인 UI 작업이 네이티브 컨텍스트 메뉴와 플러그인 탭에 직접 통합되어 있습니다.\n\n현재 등록된 추가 채팅바 또는 호버 팝오버 버튼은 없습니다.",
        de: "Chatleisten-Schaltflächen & Nachrichten-Popover-Schaltflächen\n\nUnter Discord Phoenix (native Rust + GPUI) sind Plugin-UI-Aktionen direkt in native Kontextmenüs und den Plugins-Tab integriert.\n\nDerzeit sind keine zusätzlichen Chatleisten- oder Hover-Popover-Schaltflächen registriert.",
        fr: "Boutons de la barre de chat et boutons du popover de message\n\nSur Discord Phoenix (natif Rust + GPUI), les actions d'interface des extensions sont intégrées directement dans les menus contextuels natifs et l'onglet Extensions.\n\nAucun bouton supplémentaire de barre de chat ou de popover au survol n'est actuellement enregistré.",
        es: "Botones de la barra de chat y del popover de mensaje\n\nEn Discord Phoenix (Rust + GPUI nativo), las acciones de UI de los complementos están integradas directamente en los menús contextuales nativos y la pestaña de Complementos.\n\nActualmente no hay botones adicionales de barra de chat o popover registrados.",
        pt_br: "Botões da barra de chat e botões do popover de mensagem\n\nNo Discord Phoenix (Rust + GPUI nativo), as ações de UI dos plugins são integradas diretamente aos menus de contexto nativos e à aba Plugins.\n\nNenhum botão extra de barra de chat ou popover de hover está registrado no momento.",
        ru: "Кнопки панели чата и кнопки всплывающего окна сообщений\n\nВ Discord Phoenix (нативные Rust + GPUI) действия интерфейса плагинов интегрированы непосредственно в нативные контекстные меню и вкладку «Плагины».\n\nДополнительные кнопки панели чата или всплывающих окон при наведении сейчас не зарегистрированы.",
    )
}

pub fn tr_restart_required_title() -> &'static str {
    tr_lang!(
        en: "Restart Required",
        zh_tw: "需要重新啟動",
        zh_cn: "需要重新启动",
        ja: "再起動が必要です",
        ko: "재시작 필요",
        de: "Neustart erforderlich",
        fr: "Redémarrage requis",
        es: "Reinicio necesario",
        pt_br: "Reinício necessário",
        ru: "Требуется перезапуск",
    )
}

pub fn tr_restart_required_body() -> &'static str {
    tr_lang!(
        en: "One or more changed plugin settings require restarting Discord Phoenix to take full effect.\n\nPlease close and reopen Discord Phoenix when ready.",
        zh_tw: "一項或多項外掛設定變更需要重新啟動 Discord Phoenix 才能完全生效。\n\n準備好時請關閉並重新開啟 Discord Phoenix。",
        zh_cn: "一项或多项插件设置更改需要重新启动 Discord Phoenix 才能完全生效。\n\n准备好后请关闭并重新打开 Discord Phoenix。",
        ja: "変更されたプラグイン設定を完全に反映するには、Discord Phoenix の再起動が必要です。\n\n準備ができたら Discord Phoenix を閉じて再度開いてください。",
        ko: "변경된 플러그인 설정을 완전히 적용하려면 Discord Phoenix를 재시작해야 합니다.\n\n준비되면 Discord Phoenix를 닫고 다시 여세요.",
        de: "Eine oder mehrere geänderte Plugin-Einstellungen erfordern einen Neustart von Discord Phoenix, um vollständig wirksam zu werden.\n\nBitte schließe Discord Phoenix und öffne es wieder, wenn du bereit bist.",
        fr: "Un ou plusieurs paramètres d'extension modifiés nécessitent de redémarrer Discord Phoenix pour prendre pleinement effet.\n\nVeuillez fermer puis rouvrir Discord Phoenix lorsque vous êtes prêt.",
        es: "Uno o más ajustes de complementos modificados requieren reiniciar Discord Phoenix para surtir efecto completo.\n\nCierra y vuelve a abrir Discord Phoenix cuando estés listo.",
        pt_br: "Uma ou mais configurações de plugin alteradas exigem reiniciar o Discord Phoenix para ter efeito completo.\n\nFeche e reabra o Discord Phoenix quando estiver pronto.",
        ru: "Одно или несколько изменённых настроек плагинов требуют перезапуска Discord Phoenix для полного применения.\n\nЗакройте и снова откройте Discord Phoenix, когда будете готовы.",
    )
}

pub fn tr_reloaded_themes(count: usize, css_len: usize) -> String {
    tr_fmt!(
            en: "Reloaded {count} local theme(s) & QuickCSS ({css_len} bytes).",
            zh_tw: "已重新載入 {count} 個本機主題與 QuickCSS（{css_len} 位元組）。",
            zh_cn: "已重新加载 {count} 个本地主题和 QuickCSS（{css_len} 字节）。",
            ja: "ローカルテーマ {count} 件と QuickCSS を再読み込みしました（{css_len} バイト）。",
            ko: "로컬 테마 {count}개와 QuickCSS를 다시 불러왔습니다 ({css_len}바이트).",
            de: "{count} lokale Theme(s) & QuickCSS neu geladen ({css_len} Bytes).",
            fr: "{count} thème(s) local(aux) et QuickCSS rechargés ({css_len} octets).",
            es: "{count} tema(s) local(es) y QuickCSS recargados ({css_len} bytes).",
            pt_br: "{count} tema(s) local(is) e QuickCSS recarregados ({css_len} bytes).",
            ru: "Перезагружено локальных тем: {count}, QuickCSS ({css_len} байт).",
        count = count,
        css_len = css_len,
    )
}

pub fn tr_exported_status(path: &str) -> String {
    tr_fmt!(
            en: "Exported settings JSON to {path}",
            zh_tw: "已將設定 JSON 匯出至 {path}",
            zh_cn: "已将设置 JSON 导出至 {path}",
            ja: "設定 JSON を {path} にエクスポートしました",
            ko: "설정 JSON을 {path}에 내보냈습니다",
            de: "Einstellungs-JSON nach {path} exportiert",
            fr: "Paramètres JSON exportés vers {path}",
            es: "Ajustes JSON exportados a {path}",
            pt_br: "Configurações JSON exportadas para {path}",
            ru: "Настройки JSON экспортированы в {path}",
        path = path,
    )
}

pub fn tr_backup_exported_title() -> &'static str {
    tr_lang!(
        en: "Backup Exported",
        zh_tw: "備份已匯出",
        zh_cn: "备份已导出",
        ja: "バックアップをエクスポートしました",
        ko: "백업 내보내기 완료",
        de: "Sicherung exportiert",
        fr: "Sauvegarde exportée",
        es: "Copia de seguridad exportada",
        pt_br: "Backup exportado",
        ru: "Резервная копия экспортирована",
    )
}

pub fn tr_backup_exported_body(path: &str) -> String {
    tr_fmt!(
            en: "Settings successfully exported to:\n{path}",
            zh_tw: "設定已成功匯出至：\n{path}",
            zh_cn: "设置已成功导出至：\n{path}",
            ja: "設定を正常にエクスポートしました：\n{path}",
            ko: "설정을 성공적으로 내보냈습니다:\n{path}",
            de: "Einstellungen erfolgreich exportiert nach:\n{path}",
            fr: "Paramètres exportés avec succès vers :\n{path}",
            es: "Ajustes exportados correctamente a:\n{path}",
            pt_br: "Configurações exportadas com sucesso para:\n{path}",
            ru: "Настройки успешно экспортированы в:\n{path}",
        path = path,
    )
}

pub fn tr_export_failed_status(e: &str) -> String {
    tr_fmt!(
            en: "Export failed: {e}",
            zh_tw: "匯出失敗：{e}",
            zh_cn: "导出失败：{e}",
            ja: "エクスポートに失敗しました：{e}",
            ko: "내보내기 실패: {e}",
            de: "Export fehlgeschlagen: {e}",
            fr: "Échec de l'exportation : {e}",
            es: "Error al exportar: {e}",
            pt_br: "Falha ao exportar: {e}",
            ru: "Ошибка экспорта: {e}",
        e = e,
    )
}

pub fn tr_export_failed_title() -> &'static str {
    tr_lang!(
        en: "Export Failed",
        zh_tw: "匯出失敗",
        zh_cn: "导出失败",
        ja: "エクスポート失敗",
        ko: "내보내기 실패",
        de: "Export fehlgeschlagen",
        fr: "Échec de l'exportation",
        es: "Error de exportación",
        pt_br: "Falha na exportação",
        ru: "Ошибка экспорта",
    )
}

pub fn tr_export_failed_body(e: &str) -> String {
    tr_fmt!(
            en: "Failed to export settings:\n{e}",
            zh_tw: "匯出設定失敗：\n{e}",
            zh_cn: "导出设置失败：\n{e}",
            ja: "設定のエクスポートに失敗しました：\n{e}",
            ko: "설정 내보내기 실패:\n{e}",
            de: "Einstellungen konnten nicht exportiert werden:\n{e}",
            fr: "Échec de l'exportation des paramètres :\n{e}",
            es: "Error al exportar los ajustes:\n{e}",
            pt_br: "Falha ao exportar as configurações:\n{e}",
            ru: "Не удалось экспортировать настройки:\n{e}",
        e = e,
    )
}

pub fn tr_restore_backup_title() -> &'static str {
    tr_lang!(
        en: "Restore Settings Backup",
        zh_tw: "還原設定備份",
        zh_cn: "恢复设置备份",
        ja: "設定バックアップを復元",
        ko: "설정 백업 복원",
        de: "Einstellungssicherung wiederherstellen",
        fr: "Restaurer la sauvegarde des paramètres",
        es: "Restaurar copia de seguridad de ajustes",
        pt_br: "Restaurar backup de configurações",
        ru: "Восстановить резервную копию настроек",
    )
}

pub fn tr_restore_backup_body() -> &'static str {
    tr_lang!(
        en: "Are you sure you want to restore settings from vencord-backup.json? Current settings will be overwritten.",
        zh_tw: "您確定要從 vencord-backup.json 還原設定嗎？目前的設定將被覆寫。",
        zh_cn: "您确定要从 vencord-backup.json 恢复设置吗？当前设置将被覆盖。",
        ja: "vencord-backup.json から設定を復元してもよろしいですか？現在の設定は上書きされます。",
        ko: "vencord-backup.json에서 설정을 복원하시겠습니까? 현재 설정을 덮어쓰게 됩니다.",
        de: "Möchtest du die Einstellungen wirklich aus vencord-backup.json wiederherstellen? Aktuelle Einstellungen werden überschrieben.",
        fr: "Voulez-vous vraiment restaurer les paramètres depuis vencord-backup.json ? Les paramètres actuels seront écrasés.",
        es: "¿Seguro que quieres restaurar los ajustes desde vencord-backup.json? Los ajustes actuales se sobrescribirán.",
        pt_br: "Tem certeza de que deseja restaurar as configurações de vencord-backup.json? As configurações atuais serão substituídas.",
        ru: "Вы уверены, что хотите восстановить настройки из vencord-backup.json? Текущие настройки будут перезаписаны.",
    )
}

pub fn tr_imported_status(path: &str) -> String {
    tr_fmt!(
            en: "Imported settings JSON from {path}",
            zh_tw: "已從 {path} 匯入設定 JSON",
            zh_cn: "已从 {path} 导入设置 JSON",
            ja: "{path} から設定 JSON をインポートしました",
            ko: "{path}에서 설정 JSON을 가져왔습니다",
            de: "Einstellungs-JSON aus {path} importiert",
            fr: "Paramètres JSON importés depuis {path}",
            es: "Ajustes JSON importados desde {path}",
            pt_br: "Configurações JSON importadas de {path}",
            ru: "Настройки JSON импортированы из {path}",
        path = path,
    )
}

pub fn tr_settings_restored_title() -> &'static str {
    tr_lang!(
        en: "Settings Restored",
        zh_tw: "設定已還原",
        zh_cn: "设置已恢复",
        ja: "設定を復元しました",
        ko: "설정 복원 완료",
        de: "Einstellungen wiederhergestellt",
        fr: "Paramètres restaurés",
        es: "Ajustes restaurados",
        pt_br: "Configurações restauradas",
        ru: "Настройки восстановлены",
    )
}

pub fn tr_settings_restored_body(path: &str) -> String {
    tr_fmt!(
            en: "Settings successfully restored from:\n{path}",
            zh_tw: "設定已成功從以下位置還原：\n{path}",
            zh_cn: "设置已成功从以下位置恢复：\n{path}",
            ja: "設定を正常に復元しました：\n{path}",
            ko: "설정을 성공적으로 복원했습니다:\n{path}",
            de: "Einstellungen erfolgreich wiederhergestellt aus:\n{path}",
            fr: "Paramètres restaurés avec succès depuis :\n{path}",
            es: "Ajustes restaurados correctamente desde:\n{path}",
            pt_br: "Configurações restauradas com sucesso de:\n{path}",
            ru: "Настройки успешно восстановлены из:\n{path}",
        path = path,
    )
}

pub fn tr_import_failed_status(e: &str) -> String {
    tr_fmt!(
            en: "Import failed: {e}",
            zh_tw: "匯入失敗：{e}",
            zh_cn: "导入失败：{e}",
            ja: "インポートに失敗しました：{e}",
            ko: "가져오기 실패: {e}",
            de: "Import fehlgeschlagen: {e}",
            fr: "Échec de l'importation : {e}",
            es: "Error al importar: {e}",
            pt_br: "Falha ao importar: {e}",
            ru: "Ошибка импорта: {e}",
        e = e,
    )
}

pub fn tr_restore_failed_title() -> &'static str {
    tr_lang!(
        en: "Restore Failed",
        zh_tw: "還原失敗",
        zh_cn: "恢复失败",
        ja: "復元失敗",
        ko: "복원 실패",
        de: "Wiederherstellung fehlgeschlagen",
        fr: "Échec de la restauration",
        es: "Error de restauración",
        pt_br: "Falha na restauração",
        ru: "Ошибка восстановления",
    )
}

pub fn tr_restore_failed_body(e: &str) -> String {
    tr_fmt!(
            en: "Failed to restore settings:\n{e}",
            zh_tw: "還原設定失敗：\n{e}",
            zh_cn: "恢复设置失败：\n{e}",
            ja: "設定の復元に失敗しました：\n{e}",
            ko: "설정 복원 실패:\n{e}",
            de: "Einstellungen konnten nicht wiederhergestellt werden:\n{e}",
            fr: "Échec de la restauration des paramètres :\n{e}",
            es: "Error al restaurar los ajustes:\n{e}",
            pt_br: "Falha ao restaurar as configurações:\n{e}",
            ru: "Не удалось восстановить настройки:\n{e}",
        e = e,
    )
}

pub fn tr_cleared_theme_overrides() -> &'static str {
    tr_lang!(
        en: "Cleared active theme overrides.",
        zh_tw: "已清除作用中的主題覆寫。",
        zh_cn: "已清除活动中的主题覆盖。",
        ja: "有効なテーマの上書きをクリアしました。",
        ko: "활성 테마 재정의를 지웠습니다.",
        de: "Aktive Theme-Überschreibungen gelöscht.",
        fr: "Surcharges de thème actives effacées.",
        es: "Anulaciones de tema activas borradas.",
        pt_br: "Substituições de tema ativas limpas.",
        ru: "Активные переопределения темы очищены.",
    )
}

pub fn tr_manatheme_preset_status(preset: &str) -> String {
    tr_fmt!(
            en: "ManaTheme preset set to {preset}",
            zh_tw: "ManaTheme 預設已設為 {preset}",
            zh_cn: "ManaTheme 预设已设为 {preset}",
            ja: "ManaTheme プリセットを {preset} に設定しました",
            ko: "ManaTheme 프리셋이 {preset}(으)로 설정되었습니다",
            de: "ManaTheme-Voreinstellung auf {preset} gesetzt",
            fr: "Préréglage ManaTheme défini sur {preset}",
            es: "Preajuste de ManaTheme establecido en {preset}",
            pt_br: "Predefinição ManaTheme definida como {preset}",
            ru: "Пресет ManaTheme установлен: {preset}",
        preset = preset,
    )
}

pub fn tr_local_theme_status(active: bool, name: &str) -> String {
    let state = if active {
        tr_lang!(
            en: "Enabled",
            zh_tw: "已啟用",
            zh_cn: "已启用",
            ja: "有効",
            ko: "활성화됨",
            de: "Aktiviert",
            fr: "Activé",
            es: "Activado",
            pt_br: "Ativado",
            ru: "Включена",
        )
    } else {
        tr_lang!(
            en: "Disabled",
            zh_tw: "已停用",
            zh_cn: "已禁用",
            ja: "無効",
            ko: "비활성화됨",
            de: "Deaktiviert",
            fr: "Désactivé",
            es: "Desactivado",
            pt_br: "Desativado",
            ru: "Отключена",
        )
    };
    tr_fmt!(
            en: "{state} local theme: {name}",
            zh_tw: "{state} 本機主題：{name}",
            zh_cn: "{state} 本地主题：{name}",
            ja: "{state} ローカルテーマ：{name}",
            ko: "{state} 로컬 테마: {name}",
            de: "{state} lokales Theme: {name}",
            fr: "Thème local {state} : {name}",
            es: "Tema local {state}: {name}",
            pt_br: "Tema local {state}: {name}",
            ru: "Локальная тема {state}: {name}",
        state = state,
        name = name,
    )
}

pub fn tr_plugin_restart_needed_suffix(desc: &str) -> String {
    tr_fmt!(
            en: "{desc} (Restart needed)",
            zh_tw: "{desc}（需要重新啟動）",
            zh_cn: "{desc}（需要重新启动）",
            ja: "{desc}（再起動が必要）",
            ko: "{desc} (재시작 필요)",
            de: "{desc} (Neustart erforderlich)",
            fr: "{desc} (Redémarrage requis)",
            es: "{desc} (Reinicio necesario)",
            pt_br: "{desc} (Reinício necessário)",
            ru: "{desc} (Требуется перезапуск)",
        desc = desc,
    )
}

pub fn tr_sidebar_category(cat: u8) -> &'static str {
    match cat {
        0 => tr_lang!(
            en: "Appearance",
            zh_tw: "外觀",
            zh_cn: "外观",
            ja: "外観",
            ko: "외관",
            de: "Darstellung",
            fr: "Apparence",
            es: "Apariencia",
            pt_br: "Aparência",
            ru: "Внешний вид",
        ),
        _ => tr_lang!(
            en: "Other",
            zh_tw: "其他",
            zh_cn: "其他",
            ja: "その他",
            ko: "기타",
            de: "Sonstiges",
            fr: "Autre",
            es: "Otro",
            pt_br: "Outro",
            ru: "Другое",
        ),
    }
}

// ---------------------------------------------------------------------------
// MCP handlers & status strings
// ---------------------------------------------------------------------------

pub fn tr_mcp_start_failed(e: &str) -> String {
    tr_fmt!(
        en: "MCP start failed: {e}",
        zh_tw: "MCP 啟動失敗：{e}",
        zh_cn: "MCP 启动失败：{e}",
        ja: "MCP の起動に失敗しました：{e}",
        ko: "MCP 시작 실패: {e}",
        de: "MCP-Start fehlgeschlagen: {e}",
        fr: "Échec du démarrage de MCP : {e}",
        es: "Error al iniciar MCP: {e}",
        pt_br: "Falha ao iniciar o MCP: {e}",
        ru: "Не удалось запустить MCP: {e}",
        e = e,
    )
}

pub fn tr_mcp_stopped() -> &'static str {
    tr_lang!(
        en: "MCP server stopped.",
        zh_tw: "MCP 伺服器已停止。",
        zh_cn: "MCP 服务器已停止。",
        ja: "MCP サーバーを停止しました。",
        ko: "MCP 서버가 중지되었습니다.",
        de: "MCP-Server gestoppt.",
        fr: "Serveur MCP arrêté.",
        es: "Servidor MCP detenido.",
        pt_br: "Servidor MCP parado.",
        ru: "MCP-сервер остановлен.",
    )
}

pub fn tr_mcp_mode_set_ui() -> &'static str {
    tr_lang!(
        en: "Interaction method set to UI Interaction (Beta).",
        zh_tw: "互動方式已設為 UI Interaction（Beta）。",
        zh_cn: "交互方式已设为 UI Interaction（Beta）。",
        ja: "操作方式を UI Interaction（ベータ）に設定しました。",
        ko: "상호작용 방식이 UI Interaction (베타)로 설정되었습니다.",
        de: "Interaktionsmethode auf UI Interaction (Beta) gesetzt.",
        fr: "Méthode d'interaction définie sur UI Interaction (Bêta).",
        es: "Método de interacción establecido en UI Interaction (Beta).",
        pt_br: "Método de interação definido como UI Interaction (Beta).",
        ru: "Способ взаимодействия установлен: UI Interaction (бета).",
    )
}

pub fn tr_mcp_mode_set_api() -> &'static str {
    tr_lang!(
        en: "Interaction method set to API Requests (Default). Mutating actions still require approval.",
        zh_tw: "互動方式已設為 API Requests（預設）。變更操作仍需要核准。",
        zh_cn: "交互方式已设为 API Requests（默认）。变更操作仍需要批准。",
        ja: "操作方式を API Requests（既定）に設定しました。変更操作には引き続き承認が必要です。",
        ko: "상호작용 방식이 API Requests(기본)로 설정되었습니다. 변경 작업은 여전히 승인이 필요합니다.",
        de: "Interaktionsmethode auf API Requests (Standard) gesetzt. Ändernde Aktionen erfordern weiterhin eine Genehmigung.",
        fr: "Méthode d'interaction définie sur API Requests (Par défaut). Les actions de modification nécessitent toujours une approbation.",
        es: "Método de interacción establecido en API Requests (Predeterminado). Las acciones de modificación aún requieren aprobación.",
        pt_br: "Método de interação definido como API Requests (Padrão). Ações de alteração ainda exigem aprovação.",
        ru: "Способ взаимодействия установлен: API Requests (по умолчанию). Изменяющие действия по-прежнему требуют подтверждения.",
    )
}

pub fn tr_mcp_readonly_status(on: bool) -> String {
    let state = if on {
        tr_lang!(
            en: "ON (mutating tools blocked)",
            zh_tw: "開啟（封鎖變更工具）",
            zh_cn: "开启（阻止变更工具）",
            ja: "オン（変更ツールをブロック）",
            ko: "켜짐 (변경 도구 차단)",
            de: "AN (ändernde Tools blockiert)",
            fr: "ACTIVÉ (outils de modification bloqués)",
            es: "ACTIVADO (herramientas de modificación bloqueadas)",
            pt_br: "ATIVADO (ferramentas de alteração bloqueadas)",
            ru: "ВКЛ (изменяющие инструменты заблокированы)",
        )
    } else {
        tr_lang!(
            en: "OFF (mutating tools need approval)",
            zh_tw: "關閉（變更工具需要核准）",
            zh_cn: "关闭（变更工具需要批准）",
            ja: "オフ（変更ツールに承認が必要）",
            ko: "꺼짐 (변경 도구에 승인 필요)",
            de: "AUS (ändernde Tools benötigen Genehmigung)",
            fr: "DÉSACTIVÉ (les outils de modification nécessitent une approbation)",
            es: "DESACTIVADO (las herramientas de modificación requieren aprobación)",
            pt_br: "DESATIVADO (ferramentas de alteração precisam de aprovação)",
            ru: "ВЫКЛ (изменяющие инструменты требуют подтверждения)",
        )
    };
    tr_fmt!(
            en: "Read-Only mode {state}.",
            zh_tw: "唯讀模式{state}。",
            zh_cn: "只读模式{state}。",
            ja: "読み取り専用モード{state}。",
            ko: "읽기 전용 모드 {state}.",
            de: "Nur-Lese-Modus {state}.",
            fr: "Mode lecture seule {state}.",
            es: "Modo de solo lectura {state}.",
            pt_br: "Modo somente leitura {state}.",
            ru: "Режим только чтения {state}.",
        state = state,
    )
}

pub fn tr_mcp_approval_status(on: bool) -> String {
    let state = if on {
        tr_lang!(
            en: "ON (recommended)",
            zh_tw: "開啟（建議）",
            zh_cn: "开启（推荐）",
            ja: "オン（推奨）",
            ko: "켜짐 (권장)",
            de: "AN (empfohlen)",
            fr: "ACTIVÉ (recommandé)",
            es: "ACTIVADO (recomendado)",
            pt_br: "ATIVADO (recomendado)",
            ru: "ВКЛ (рекомендуется)",
        )
    } else {
        tr_lang!(
            en: "OFF (mutating tools execute immediately)",
            zh_tw: "關閉（變更工具會立即執行）",
            zh_cn: "关闭（变更工具会立即执行）",
            ja: "オフ（変更ツールが即時実行される）",
            ko: "꺼짐 (변경 도구가 즉시 실행됨)",
            de: "AUS (ändernde Tools werden sofort ausgeführt)",
            fr: "DÉSACTIVÉ (les outils de modification s'exécutent immédiatement)",
            es: "DESACTIVADO (las herramientas de modificación se ejecutan de inmediato)",
            pt_br: "DESATIVADO (ferramentas de alteração executam imediatamente)",
            ru: "ВЫКЛ (изменяющие инструменты выполняются сразу)",
        )
    };
    tr_fmt!(
            en: "Require Approval {state}.",
            zh_tw: "需要核准：{state}。",
            zh_cn: "需要批准：{state}。",
            ja: "承認必須：{state}。",
            ko: "승인 필요: {state}.",
            de: "Genehmigung erforderlich: {state}.",
            fr: "Approbation requise : {state}.",
            es: "Aprobación requerida: {state}.",
            pt_br: "Aprovação obrigatória: {state}.",
            ru: "Требовать подтверждение: {state}.",
        state = state,
    )
}

pub fn tr_mcp_audit_status(on: bool) -> String {
    tr_fmt!(
            en: "Audit Log {}.",
            zh_tw: "稽核日誌：{}。",
            zh_cn: "审计日志：{}。",
            ja: "監査ログ：{}。",
            ko: "감사 로그: {}.",
            de: "Prüfprotokoll: {}.",
            fr: "Journal d'audit : {}.",
            es: "Registro de auditoría: {}.",
            pt_br: "Log de auditoria: {}.",
            ru: "Журнал аудита: {}.",
        if on { tr_state_on() } else { tr_state_off() },
    )
}

pub fn tr_mcp_synthetic_desc() -> &'static str {
    tr_lang!(
        en: "synthetic test approval (no channel_id; cannot send)",
        zh_tw: "合成的測試核准（沒有 channel_id；無法傳送）",
        zh_cn: "合成的测试批准（没有 channel_id；无法发送）",
        ja: "合成テスト承認（channel_id なし、送信不可）",
        ko: "합성 테스트 승인 (channel_id 없음, 전송 불가)",
        de: "synthetische Testgenehmigung (keine channel_id; kein Senden möglich)",
        fr: "approbation de test synthétique (aucun channel_id ; envoi impossible)",
        es: "aprobación de prueba sintética (sin channel_id; no se puede enviar)",
        pt_br: "aprovação de teste sintética (sem channel_id; não é possível enviar)",
        ru: "синтетическое тестовое подтверждение (нет channel_id; отправка невозможна)",
    )
}

pub fn tr_mcp_synthetic_queued(id: &str) -> String {
    tr_fmt!(
            en: "Queued synthetic test approval {id}. Approving it only produces a validation error.",
            zh_tw: "已排入合成的測試核准 {id}。核准它只會產生驗證錯誤。",
            zh_cn: "已加入合成的测试批准 {id}。批准它只会产生验证错误。",
            ja: "合成テスト承認 {id} をキューに追加しました。承認しても検証エラーになるだけです。",
            ko: "합성 테스트 승인 {id}을(를) 대기열에 추가했습니다. 승인해도 유효성 검사 오류만 발생합니다.",
            de: "Synthetische Testgenehmigung {id} eingereiht. Eine Genehmigung führt nur zu einem Validierungsfehler.",
            fr: "Approbation de test synthétique {id} mise en file. L'approuver ne produit qu'une erreur de validation.",
            es: "Aprobación de prueba sintética {id} en cola. Aprobarla solo produce un error de validación.",
            pt_br: "Aprovação de teste sintética {id} enfileirada. Aprová-la apenas produz um erro de validação.",
            ru: "Синтетическое тестовое подтверждение {id} добавлено в очередь. Его одобрение приведёт лишь к ошибке проверки.",
        id = id,
    )
}

pub fn tr_mcp_synthetic_unavailable() -> &'static str {
    tr_lang!(
        en: "Unable to queue test approval (state lock unavailable).",
        zh_tw: "無法排入測試核准（狀態鎖不可用）。",
        zh_cn: "无法加入测试批准（状态锁不可用）。",
        ja: "テスト承認をキューに追加できません（状態ロックが利用不可）。",
        ko: "테스트 승인을 대기열에 추가할 수 없습니다 (상태 잠금 사용 불가).",
        de: "Testgenehmigung kann nicht eingereiht werden (Status-Sperre nicht verfügbar).",
        fr: "Impossible de mettre l'approbation de test en file (verrou d'état indisponible).",
        es: "No se puede poner en cola la aprobación de prueba (bloqueo de estado no disponible).",
        pt_br: "Não é possível enfileirar a aprovação de teste (bloqueio de estado indisponível).",
        ru: "Не удалось добавить тестовое подтверждение в очередь (блокировка состояния недоступна).",
    )
}

pub fn tr_mcp_audit_cleared() -> &'static str {
    tr_lang!(
        en: "Audit log cleared.",
        zh_tw: "稽核日誌已清除。",
        zh_cn: "审计日志已清除。",
        ja: "監査ログをクリアしました。",
        ko: "감사 로그를 지웠습니다.",
        de: "Prüfprotokoll gelöscht.",
        fr: "Journal d'audit effacé.",
        es: "Registro de auditoría borrado.",
        pt_br: "Log de auditoria limpo.",
        ru: "Журнал аудита очищен.",
    )
}

pub fn tr_mcp_all_tools_enabled() -> &'static str {
    tr_lang!(
        en: "All MCP tools enabled.",
        zh_tw: "所有 MCP 工具已啟用。",
        zh_cn: "所有 MCP 工具已启用。",
        ja: "すべての MCP ツールを有効にしました。",
        ko: "모든 MCP 도구가 활성화되었습니다.",
        de: "Alle MCP-Tools aktiviert.",
        fr: "Tous les outils MCP activés.",
        es: "Todas las herramientas MCP activadas.",
        pt_br: "Todas as ferramentas MCP ativadas.",
        ru: "Все инструменты MCP включены.",
    )
}

pub fn tr_mcp_all_tools_disabled() -> &'static str {
    tr_lang!(
        en: "All MCP tools disabled.",
        zh_tw: "所有 MCP 工具已停用。",
        zh_cn: "所有 MCP 工具已禁用。",
        ja: "すべての MCP ツールを無効にしました。",
        ko: "모든 MCP 도구가 비활성화되었습니다.",
        de: "Alle MCP-Tools deaktiviert.",
        fr: "Tous les outils MCP désactivés.",
        es: "Todas las herramientas MCP desactivadas.",
        pt_br: "Todas as ferramentas MCP desativadas.",
        ru: "Все инструменты MCP отключены.",
    )
}

pub fn tr_mcp_reset_defaults(disabled_count: usize) -> String {
    tr_fmt!(
            en: "Reset to defaults: {disabled_count} sensitive/destructive tools disabled.",
            zh_tw: "已重設為預設值：停用 {disabled_count} 個敏感/破壞性工具。",
            zh_cn: "已重置为默认值：禁用 {disabled_count} 个敏感/破坏性工具。",
            ja: "既定値にリセット：機密/破壊的なツール {disabled_count} 件を無効にしました。",
            ko: "기본값으로 재설정: 민감/파괴적 도구 {disabled_count}개 비활성화됨.",
            de: "Auf Standardwerte zurückgesetzt: {disabled_count} sensible/destruktive Tools deaktiviert.",
            fr: "Réinitialisé par défaut : {disabled_count} outils sensibles/destructifs désactivés.",
            es: "Restablecido a valores predeterminados: {disabled_count} herramientas sensibles/destructivas desactivadas.",
            pt_br: "Redefinido para o padrão: {disabled_count} ferramentas sensíveis/destrutivas desativadas.",
            ru: "Сброшено по умолчанию: отключено {disabled_count} конфиденциальных/разрушительных инструментов.",
        disabled_count = disabled_count,
    )
}

pub fn tr_mcp_ui_tools_toggled(on: bool, count: usize) -> String {
    tr_fmt!(
            en: "UI Interaction tools {state} ({count} tools).",
            zh_tw: "UI Interaction 工具已{state}（{count} 個工具）。",
            zh_cn: "UI Interaction 工具已{state}（{count} 个工具）。",
            ja: "UI Interaction ツールを{state}にしました（{count} ツール）。",
            ko: "UI Interaction 도구가 {state}되었습니다 ({count}개 도구).",
            de: "UI-Interaction-Tools {state} ({count} Tools).",
            fr: "Outils UI Interaction {state} ({count} outils).",
            es: "Herramientas UI Interaction {state} ({count} herramientas).",
            pt_br: "Ferramentas UI Interaction {state} ({count} ferramentas).",
            ru: "Инструменты UI Interaction {state} ({count} шт.).",
        state = if on { tr_state_enabled() } else { tr_state_disabled() },
        count = count,
    )
}

pub fn tr_mcp_api_tools_toggled(on: bool, count: usize) -> String {
    tr_fmt!(
            en: "API Request tools {state} ({count} tools).",
            zh_tw: "API Request 工具已{state}（{count} 個工具）。",
            zh_cn: "API Request 工具已{state}（{count} 个工具）。",
            ja: "API Request ツールを{state}にしました（{count} ツール）。",
            ko: "API Request 도구가 {state}되었습니다 ({count}개 도구).",
            de: "API-Request-Tools {state} ({count} Tools).",
            fr: "Outils API Request {state} ({count} outils).",
            es: "Herramientas API Request {state} ({count} herramientas).",
            pt_br: "Ferramentas API Request {state} ({count} ferramentas).",
            ru: "Инструменты API Request {state} ({count} шт.).",
        state = if on { tr_state_enabled() } else { tr_state_disabled() },
        count = count,
    )
}

pub fn tr_mcp_ui_sub_toggled(sub: &str, on: bool, count: usize) -> String {
    tr_fmt!(
            en: "UI '{sub}' {state} ({count} tools).",
            zh_tw: "UI「{sub}」已{state}（{count} 個工具）。",
            zh_cn: "UI“{sub}”已{state}（{count} 个工具）。",
            ja: "UI「{sub}」を{state}にしました（{count} ツール）。",
            ko: "UI '{sub}'이(가) {state}되었습니다 ({count}개 도구).",
            de: "UI '{sub}' {state} ({count} Tools).",
            fr: "UI « {sub} » {state} ({count} outils).",
            es: "UI «{sub}» {state} ({count} herramientas).",
            pt_br: "UI '{sub}' {state} ({count} ferramentas).",
            ru: "UI «{sub}» {state} ({count} шт.).",
        sub = sub,
        state = if on { tr_state_enabled() } else { tr_state_disabled() },
        count = count,
    )
}

pub fn tr_mcp_tool_toggled(name: &str, on: bool) -> String {
    tr_fmt!(
            en: "Tool '{name}' {state}.",
            zh_tw: "工具「{name}」已{state}。",
            zh_cn: "工具“{name}”已{state}。",
            ja: "ツール「{name}」を{state}にしました。",
            ko: "도구 '{name}'이(가) {state}되었습니다.",
            de: "Tool '{name}' {state}.",
            fr: "Outil « {name} » {state}.",
            es: "Herramienta «{name}» {state}.",
            pt_br: "Ferramenta '{name}' {state}.",
            ru: "Инструмент «{name}» {state}.",
        name = name,
        state = if on { tr_state_enabled() } else { tr_state_disabled() },
    )
}

pub fn tr_mcp_category_toggled(cat: &str, on: bool, count: usize) -> String {
    tr_fmt!(
            en: "Category '{cat}' {state} ({count} tools).",
            zh_tw: "分類「{cat}」已{state}（{count} 個工具）。",
            zh_cn: "分类“{cat}”已{state}（{count} 个工具）。",
            ja: "カテゴリ「{cat}」を{state}にしました（{count} ツール）。",
            ko: "카테고리 '{cat}'이(가) {state}되었습니다 ({count}개 도구).",
            de: "Kategorie '{cat}' {state} ({count} Tools).",
            fr: "Catégorie « {cat} » {state} ({count} outils).",
            es: "Categoría «{cat}» {state} ({count} herramientas).",
            pt_br: "Categoria '{cat}' {state} ({count} ferramentas).",
            ru: "Категория «{cat}» {state} ({count} шт.).",
        cat = cat,
        state = if on { tr_state_enabled() } else { tr_state_disabled() },
        count = count,
    )
}

pub fn tr_mcp_enter_id_first() -> &'static str {
    tr_lang!(
        en: "Enter a numeric Discord ID first.",
        zh_tw: "請先輸入數字 Discord ID。",
        zh_cn: "请先输入数字 Discord ID。",
        ja: "先に数値の Discord ID を入力してください。",
        ko: "먼저 숫자 Discord ID를 입력하세요.",
        de: "Gib zuerst eine numerische Discord-ID ein.",
        fr: "Saisissez d'abord un ID Discord numérique.",
        es: "Introduce primero un ID numérico de Discord.",
        pt_br: "Insira primeiro um ID numérico do Discord.",
        ru: "Сначала введите числовой Discord ID.",
    )
}

pub fn tr_mcp_added_allow_list(id: &str) -> String {
    tr_fmt!(
            en: "Added {id} to allow-list.",
            zh_tw: "已將 {id} 加入允許清單。",
            zh_cn: "已将 {id} 添加到允许列表。",
            ja: "{id} を許可リストに追加しました。",
            ko: "{id}을(를) 허용 목록에 추가했습니다.",
            de: "{id} zur Allowlist hinzugefügt.",
            fr: "{id} ajouté à la liste blanche.",
            es: "{id} añadido a la lista de permitidos.",
            pt_br: "{id} adicionado à lista de permissões.",
            ru: "{id} добавлен в белый список.",
        id = id,
    )
}

pub fn tr_mcp_already_allow_list(id: &str) -> String {
    tr_fmt!(
            en: "{id} is already in allow-list.",
            zh_tw: "{id} 已在允許清單中。",
            zh_cn: "{id} 已在允许列表中。",
            ja: "{id} はすでに許可リストにあります。",
            ko: "{id}은(는) 이미 허용 목록에 있습니다.",
            de: "{id} ist bereits in der Allowlist.",
            fr: "{id} est déjà dans la liste blanche.",
            es: "{id} ya está en la lista de permitidos.",
            pt_br: "{id} já está na lista de permissões.",
            ru: "{id} уже в белом списке.",
        id = id,
    )
}

pub fn tr_mcp_allow_list_cleared(label: &str) -> String {
    tr_fmt!(
            en: "{label} allow-list cleared (unrestricted).",
            zh_tw: "{label} 允許清單已清空（無限制）。",
            zh_cn: "{label} 允许列表已清空（无限制）。",
            ja: "{label} の許可リストをクリアしました（制限なし）。",
            ko: "{label} 허용 목록이 비워졌습니다 (제한 없음).",
            de: "{label}-Allowlist geleert (uneingeschränkt).",
            fr: "Liste blanche {label} effacée (sans restriction).",
            es: "Lista de permitidos de {label} borrada (sin restricciones).",
            pt_br: "Lista de permissões de {label} limpa (sem restrições).",
            ru: "Белый список {label} очищен (без ограничений).",
        label = label,
    )
}

pub fn tr_mcp_approved(id: &str, tool: &str) -> String {
    tr_fmt!(
            en: "Approved {id} ({tool}). Executing in the background; see history below.",
            zh_tw: "已核准 {id}（{tool}）。正在背景執行；請參閱下方歷史紀錄。",
            zh_cn: "已批准 {id}（{tool}）。正在后台执行；请参阅下方历史记录。",
            ja: "{id}（{tool}）を承認しました。バックグラウンドで実行中です。下の履歴を確認してください。",
            ko: "{id}({tool})을(를) 승인했습니다. 백그라운드에서 실행 중입니다. 아래 기록을 확인하세요.",
            de: "{id} ({tool}) genehmigt. Wird im Hintergrund ausgeführt; siehe Verlauf unten.",
            fr: "{id} ({tool}) approuvé. Exécution en arrière-plan ; voir l'historique ci-dessous.",
            es: "{id} ({tool}) aprobado. Ejecutando en segundo plano; consulta el historial abajo.",
            pt_br: "{id} ({tool}) aprovado. Executando em segundo plano; veja o histórico abaixo.",
            ru: "{id} ({tool}) одобрено. Выполняется в фоновом режиме; см. историю ниже.",
        id = id,
        tool = tool,
    )
}

pub fn tr_mcp_cannot_approve(id: &str, msg: &str) -> String {
    tr_fmt!(
            en: "Cannot approve {id}: {msg}",
            zh_tw: "無法核准 {id}：{msg}",
            zh_cn: "无法批准 {id}：{msg}",
            ja: "{id} を承認できません：{msg}",
            ko: "{id}을(를) 승인할 수 없습니다: {msg}",
            de: "{id} kann nicht genehmigt werden: {msg}",
            fr: "Impossible d'approuver {id} : {msg}",
            es: "No se puede aprobar {id}: {msg}",
            pt_br: "Não é possível aprovar {id}: {msg}",
            ru: "Невозможно одобрить {id}: {msg}",
        id = id,
        msg = msg,
    )
}

pub fn tr_mcp_denied(id: &str, tool: &str) -> String {
    tr_fmt!(
            en: "Denied {id} ({tool}).",
            zh_tw: "已拒絕 {id}（{tool}）。",
            zh_cn: "已拒绝 {id}（{tool}）。",
            ja: "{id}（{tool}）を拒否しました。",
            ko: "{id}({tool})을(를) 거부했습니다.",
            de: "{id} ({tool}) abgelehnt.",
            fr: "{id} ({tool}) refusé.",
            es: "{id} ({tool}) denegado.",
            pt_br: "{id} ({tool}) negado.",
            ru: "{id} ({tool}) отклонено.",
        id = id,
        tool = tool,
    )
}

pub fn tr_mcp_cannot_deny(id: &str, msg: &str) -> String {
    tr_fmt!(
            en: "Cannot deny {id}: {msg}",
            zh_tw: "無法拒絕 {id}：{msg}",
            zh_cn: "无法拒绝 {id}：{msg}",
            ja: "{id} を拒否できません：{msg}",
            ko: "{id}을(를) 거부할 수 없습니다: {msg}",
            de: "{id} kann nicht abgelehnt werden: {msg}",
            fr: "Impossible de refuser {id} : {msg}",
            es: "No se puede denegar {id}: {msg}",
            pt_br: "Não é possível negar {id}: {msg}",
            ru: "Невозможно отклонить {id}: {msg}",
        id = id,
        msg = msg,
    )
}

pub fn tr_mcp_scope_users() -> &'static str {
    tr_lang!(
        en: "Users",
        zh_tw: "使用者",
        zh_cn: "用户",
        ja: "ユーザー",
        ko: "사용자",
        de: "Benutzer",
        fr: "Utilisateurs",
        es: "Usuarios",
        pt_br: "Usuários",
        ru: "Пользователи",
    )
}

pub fn tr_mcp_scope_channels() -> &'static str {
    tr_lang!(
        en: "Channels",
        zh_tw: "頻道",
        zh_cn: "频道",
        ja: "チャンネル",
        ko: "채널",
        de: "Kanäle",
        fr: "Canaux",
        es: "Canales",
        pt_br: "Canais",
        ru: "Каналы",
    )
}

pub fn tr_mcp_scope_guilds() -> &'static str {
    tr_lang!(
        en: "Guilds",
        zh_tw: "伺服器",
        zh_cn: "服务器",
        ja: "ギルド",
        ko: "길드",
        de: "Server",
        fr: "Serveurs",
        es: "Servidores",
        pt_br: "Servidores",
        ru: "Серверы",
    )
}

pub fn tr_mcp_mode_ui_label() -> &'static str {
    tr_lang!(
        en: "UI Interaction (Beta)",
        zh_tw: "UI Interaction（Beta）",
        zh_cn: "UI Interaction（Beta）",
        ja: "UI Interaction（ベータ）",
        ko: "UI Interaction (베타)",
        de: "UI Interaction (Beta)",
        fr: "UI Interaction (Bêta)",
        es: "UI Interaction (Beta)",
        pt_br: "UI Interaction (Beta)",
        ru: "UI Interaction (бета)",
    )
}

pub fn tr_mcp_mode_ui_short() -> &'static str {
    tr_lang!(
        en: "UI Interaction",
        zh_tw: "UI 互動",
        zh_cn: "UI 交互",
        ja: "UI 操作",
        ko: "UI 상호작용",
        de: "UI-Interaktion",
        fr: "Interaction UI",
        es: "Interacción UI",
        pt_br: "Interação UI",
        ru: "UI-взаимодействие",
    )
}

pub fn tr_mcp_mode_api_label() -> &'static str {
    tr_lang!(
        en: "API Requests (Default)",
        zh_tw: "API Requests（預設）",
        zh_cn: "API Requests（默认）",
        ja: "API Requests（既定）",
        ko: "API Requests (기본)",
        de: "API Requests (Standard)",
        fr: "API Requests (Par défaut)",
        es: "API Requests (Predeterminado)",
        pt_br: "API Requests (Padrão)",
        ru: "API Requests (по умолчанию)",
    )
}

pub fn tr_mcp_mode_api_short() -> &'static str {
    tr_lang!(
        en: "API Requests",
        zh_tw: "API 請求",
        zh_cn: "API 请求",
        ja: "API リクエスト",
        ko: "API 요청",
        de: "API-Anfragen",
        fr: "Requêtes API",
        es: "Solicitudes API",
        pt_br: "Requisições API",
        ru: "API-запросы",
    )
}

pub fn tr_mcp_mode_api_desc() -> &'static str {
    tr_lang!(
        en: "REST API with approval gate & audit log.",
        zh_tw: "帶有核准閘門與稽核日誌的 REST API。",
        zh_cn: "带审批门控和审计日志的 REST API。",
        ja: "承認ゲートと監査ログ付きの REST API。",
        ko: "승인 게이트 및 감사 로그가 있는 REST API.",
        de: "REST-API mit Genehmigungsschranke & Prüfprotokoll.",
        fr: "API REST avec validation d'approbation et journal d'audit.",
        es: "API REST con puerta de aprobación y registro de auditoría.",
        pt_br: "API REST com portão de aprovação e log de auditoria.",
        ru: "REST API с шлюзом подтверждения и журналом аудита.",
    )
}

pub fn tr_mcp_risk_label(risk: &str) -> &'static str {
    match risk {
        "read" => tr_lang!(
            en: "read-only",
            zh_tw: "唯讀",
            zh_cn: "只读",
            ja: "読み取り専用",
            ko: "읽기 전용",
            de: "schreibgeschützt",
            fr: "lecture seule",
            es: "solo lectura",
            pt_br: "somente leitura",
            ru: "только чтение",
        ),
        "write" => tr_lang!(
            en: "writes to Discord",
            zh_tw: "寫入 Discord",
            zh_cn: "写入 Discord",
            ja: "Discord に書き込み",
            ko: "Discord에 쓰기",
            de: "schreibt in Discord",
            fr: "écrit dans Discord",
            es: "escribe en Discord",
            pt_br: "grava no Discord",
            ru: "записывает в Discord",
        ),
        "admin" => tr_lang!(
            en: "guild administration",
            zh_tw: "伺服器管理",
            zh_cn: "服务器管理",
            ja: "ギルド管理",
            ko: "길드 관리",
            de: "Serververwaltung",
            fr: "administration de serveur",
            es: "administración de servidor",
            pt_br: "administração de servidor",
            ru: "управление сервером",
        ),
        "destructive" => tr_lang!(
            en: "destructive",
            zh_tw: "破壞性",
            zh_cn: "破坏性",
            ja: "破壊的",
            ko: "파괴적",
            de: "destruktiv",
            fr: "destructif",
            es: "destructivo",
            pt_br: "destrutivo",
            ru: "разрушительный",
        ),
        _ => tr_lang!(
            en: "account / relationship change",
            zh_tw: "帳號／關係變更",
            zh_cn: "账号／关系变更",
            ja: "アカウント／関係の変更",
            ko: "계정/관계 변경",
            de: "Konto-/Beziehungsänderung",
            fr: "modification de compte / relation",
            es: "cambio de cuenta / relación",
            pt_br: "alteração de conta / relacionamento",
            ru: "изменение аккаунта / связи",
        ),
    }
}

pub fn tr_mcp_online(endpoint: &str) -> String {
    tr_fmt!(
            en: "● Online · {endpoint}",
            zh_tw: "● 線上 · {endpoint}",
            zh_cn: "● 在线 · {endpoint}",
            ja: "● オンライン · {endpoint}",
            ko: "● 온라인 · {endpoint}",
            de: "● Online · {endpoint}",
            fr: "● En ligne · {endpoint}",
            es: "● En línea · {endpoint}",
            pt_br: "● Online · {endpoint}",
            ru: "● В сети · {endpoint}",
        endpoint = endpoint,
    )
}

pub fn tr_mcp_offline(endpoint: &str) -> String {
    tr_fmt!(
            en: "○ Offline · {endpoint}",
            zh_tw: "○ 離線 · {endpoint}",
            zh_cn: "○ 离线 · {endpoint}",
            ja: "○ オフライン · {endpoint}",
            ko: "○ 오프라인 · {endpoint}",
            de: "○ Offline · {endpoint}",
            fr: "○ Hors ligne · {endpoint}",
            es: "○ Desconectado · {endpoint}",
            pt_br: "○ Offline · {endpoint}",
            ru: "○ Не в сети · {endpoint}",
        endpoint = endpoint,
    )
}

pub fn tr_mcp_pending(count: usize) -> String {
    tr_fmt!(
            en: "{count} pending",
            zh_tw: "{count} 個待處理",
            zh_cn: "{count} 个待处理",
            ja: "{count} 件保留中",
            ko: "{count}개 대기 중",
            de: "{count} ausstehend",
            fr: "{count} en attente",
            es: "{count} pendientes",
            pt_br: "{count} pendentes",
            ru: "{count} в ожидании",
        count = count,
    )
}

pub fn tr_mcp_token(fp: &str) -> String {
    tr_fmt!(
            en: "Token {fp}",
            zh_tw: "權杖 {fp}",
            zh_cn: "令牌 {fp}",
            ja: "トークン {fp}",
            ko: "토큰 {fp}",
            de: "Token {fp}",
            fr: "Jeton {fp}",
            es: "Token {fp}",
            pt_br: "Token {fp}",
            ru: "Токен {fp}",
        fp = fp,
    )
}

pub fn tr_mcp_token_waiting() -> &'static str {
    tr_lang!(
        en: "Token waiting",
        zh_tw: "等待權杖",
        zh_cn: "等待令牌",
        ja: "トークン待機中",
        ko: "토큰 대기 중",
        de: "Token ausstehend",
        fr: "Jeton en attente",
        es: "Token en espera",
        pt_br: "Token aguardando",
        ru: "Ожидание токена",
    )
}

pub fn tr_mcp_badge_online() -> &'static str {
    tr_lang!(
        en: "ONLINE",
        zh_tw: "線上",
        zh_cn: "在线",
        ja: "オンライン",
        ko: "온라인",
        de: "ONLINE",
        fr: "EN LIGNE",
        es: "EN LÍNEA",
        pt_br: "ONLINE",
        ru: "В СЕТИ",
    )
}

pub fn tr_mcp_badge_offline() -> &'static str {
    tr_lang!(
        en: "OFFLINE",
        zh_tw: "離線",
        zh_cn: "离线",
        ja: "オフライン",
        ko: "오프라인",
        de: "OFFLINE",
        fr: "HORS LIGNE",
        es: "DESCONECTADO",
        pt_br: "OFFLINE",
        ru: "НЕ В СЕТИ",
    )
}

pub fn tr_mcp_error(err: &str) -> String {
    tr_fmt!(
            en: "Error: {err}",
            zh_tw: "錯誤：{err}",
            zh_cn: "错误：{err}",
            ja: "エラー：{err}",
            ko: "오류: {err}",
            de: "Fehler: {err}",
            fr: "Erreur : {err}",
            es: "Error: {err}",
            pt_br: "Erro: {err}",
            ru: "Ошибка: {err}",
        err = err,
    )
}

pub fn tr_mcp_select() -> &'static str {
    tr_lang!(
        en: "Select",
        zh_tw: "選擇",
        zh_cn: "选择",
        ja: "選択",
        ko: "선택",
        de: "Auswählen",
        fr: "Sélectionner",
        es: "Seleccionar",
        pt_br: "Selecionar",
        ru: "Выбрать",
    )
}

pub fn tr_mcp_approval_note() -> &'static str {
    tr_lang!(
        en: "No MCP tool can approve its own request. High-risk requests require typing APPROVE.",
        zh_tw: "沒有任何 MCP 工具可以核准自己的請求。高風險請求需要輸入 APPROVE。",
        zh_cn: "没有任何 MCP 工具可以批准自己的请求。高风险请求需要输入 APPROVE。",
        ja: "どの MCP ツールも自身のリクエストを承認できません。高リスクのリクエストには APPROVE の入力が必要です。",
        ko: "어떤 MCP 도구도 자체 요청을 승인할 수 없습니다. 고위험 요청은 APPROVE를 입력해야 합니다.",
        de: "Kein MCP-Tool kann seine eigene Anfrage genehmigen. Bei Hochrisiko-Anfragen muss APPROVE eingegeben werden.",
        fr: "Aucun outil MCP ne peut approuver sa propre demande. Les demandes à haut risque nécessitent de saisir APPROVE.",
        es: "Ninguna herramienta MCP puede aprobar su propia solicitud. Las solicitudes de alto riesgo requieren escribir APPROVE.",
        pt_br: "Nenhuma ferramenta MCP pode aprovar sua própria solicitação. Solicitações de alto risco exigem digitar APPROVE.",
        ru: "Ни один инструмент MCP не может одобрить собственный запрос. Для запросов высокого риска требуется ввести APPROVE.",
    )
}

pub fn tr_mcp_status_text(status: &str) -> &'static str {
    match status {
        "completed" => tr_lang!(
            en: "completed",
            zh_tw: "已完成",
            zh_cn: "已完成",
            ja: "完了",
            ko: "완료됨",
            de: "abgeschlossen",
            fr: "terminé",
            es: "completado",
            pt_br: "concluído",
            ru: "завершено",
        ),
        "failed" => tr_lang!(
            en: "failed",
            zh_tw: "失敗",
            zh_cn: "失败",
            ja: "失敗",
            ko: "실패",
            de: "fehlgeschlagen",
            fr: "échec",
            es: "fallido",
            pt_br: "falhou",
            ru: "ошибка",
        ),
        "denied" => tr_lang!(
            en: "denied",
            zh_tw: "已拒絕",
            zh_cn: "已拒绝",
            ja: "拒否",
            ko: "거부됨",
            de: "abgelehnt",
            fr: "refusé",
            es: "denegado",
            pt_br: "negado",
            ru: "отклонено",
        ),
        "cancelled" => tr_lang!(
            en: "cancelled",
            zh_tw: "已取消",
            zh_cn: "已取消",
            ja: "キャンセル済み",
            ko: "취소됨",
            de: "abgebrochen",
            fr: "annulé",
            es: "cancelado",
            pt_br: "cancelado",
            ru: "отменено",
        ),
        "expired" => tr_lang!(
            en: "expired",
            zh_tw: "已過期",
            zh_cn: "已过期",
            ja: "期限切れ",
            ko: "만료됨",
            de: "abgelaufen",
            fr: "expiré",
            es: "expirado",
            pt_br: "expirado",
            ru: "истекло",
        ),
        "approved" => tr_lang!(
            en: "approved",
            zh_tw: "已核准",
            zh_cn: "已批准",
            ja: "承認済み",
            ko: "승인됨",
            de: "genehmigt",
            fr: "approuvé",
            es: "aprobado",
            pt_br: "aprovado",
            ru: "одобрено",
        ),
        "executing" => tr_lang!(
            en: "executing",
            zh_tw: "執行中",
            zh_cn: "执行中",
            ja: "実行中",
            ko: "실행 중",
            de: "wird ausgeführt",
            fr: "en cours d'exécution",
            es: "ejecutando",
            pt_br: "executando",
            ru: "выполняется",
        ),
        _ => tr_lang!(
            en: "pending",
            zh_tw: "待處理",
            zh_cn: "待处理",
            ja: "保留中",
            ko: "대기 중",
            de: "ausstehend",
            fr: "en attente",
            es: "pendiente",
            pt_br: "pendente",
            ru: "в ожидании",
        ),
    }
}

pub fn tr_mcp_unknown() -> &'static str {
    tr_lang!(
        en: "unknown",
        zh_tw: "未知",
        zh_cn: "未知",
        ja: "不明",
        ko: "알 수 없음",
        de: "unbekannt",
        fr: "inconnu",
        es: "desconocido",
        pt_br: "desconhecido",
        ru: "неизвестно",
    )
}

pub fn tr_mcp_none() -> &'static str {
    tr_lang!(
        en: "none",
        zh_tw: "無",
        zh_cn: "无",
        ja: "なし",
        ko: "없음",
        de: "keine",
        fr: "aucun",
        es: "ninguno",
        pt_br: "nenhum",
        ru: "нет",
    )
}

// ---------------------------------------------------------------------------
// Notifications & MessageLogger
// ---------------------------------------------------------------------------

pub fn tr_notif_style_status(val: &str) -> String {
    tr_fmt!(
            en: "Notification style: {val}",
            zh_tw: "通知樣式：{val}",
            zh_cn: "通知样式：{val}",
            ja: "通知スタイル：{val}",
            ko: "알림 스타일: {val}",
            de: "Benachrichtigungsstil: {val}",
            fr: "Style de notification : {val}",
            es: "Estilo de notificación: {val}",
            pt_br: "Estilo de notificação: {val}",
            ru: "Стиль уведомлений: {val}",
        val = val,
    )
}

pub fn tr_notif_position_status(val: &str) -> String {
    tr_fmt!(
            en: "Notification position: {val}",
            zh_tw: "通知位置：{val}",
            zh_cn: "通知位置：{val}",
            ja: "通知の位置：{val}",
            ko: "알림 위치: {val}",
            de: "Benachrichtigungsposition: {val}",
            fr: "Position des notifications : {val}",
            es: "Posición de notificación: {val}",
            pt_br: "Posição da notificação: {val}",
            ru: "Позиция уведомлений: {val}",
        val = val,
    )
}

pub fn tr_notif_test_delivered(plugins: usize, style: &str, pos: &str) -> String {
    tr_fmt!(
            en: "Test notification delivered ({plugins} plugins active, style={style}, pos={pos}).",
            zh_tw: "已送出測試通知（{plugins} 個外掛啟用中，樣式={style}，位置={pos}）。",
            zh_cn: "已发送测试通知（{plugins} 个插件启用中，样式={style}，位置={pos}）。",
            ja: "テスト通知を送信しました（{plugins} プラグイン有効、スタイル={style}、位置={pos}）。",
            ko: "테스트 알림이 전달되었습니다 ({plugins}개 플러그인 활성, 스타일={style}, 위치={pos}).",
            de: "Testbenachrichtigung zugestellt ({plugins} Plugins aktiv, Stil={style}, Pos={pos}).",
            fr: "Notification de test envoyée ({plugins} extensions actives, style={style}, pos={pos}).",
            es: "Notificación de prueba enviada ({plugins} complementos activos, estilo={style}, pos={pos}).",
            pt_br: "Notificação de teste entregue ({plugins} plugins ativos, estilo={style}, pos={pos}).",
            ru: "Тестовое уведомление доставлено (активных плагинов: {plugins}, стиль={style}, позиция={pos}).",
        plugins = plugins,
        style = style,
        pos = pos,
    )
}

pub fn tr_notif_title() -> &'static str {
    tr_lang!(
        en: "PhoenixVencord Notification",
        zh_tw: "PhoenixVencord 通知",
        zh_cn: "PhoenixVencord 通知",
        ja: "PhoenixVencord 通知",
        ko: "PhoenixVencord 알림",
        de: "PhoenixVencord-Benachrichtigung",
        fr: "Notification PhoenixVencord",
        es: "Notificación de PhoenixVencord",
        pt_br: "Notificação do PhoenixVencord",
        ru: "Уведомление PhoenixVencord",
    )
}

pub fn tr_notif_sent_to_log() -> &'static str {
    tr_lang!(
        en: "Sent test notification to Notification Log.",
        zh_tw: "已將測試通知送至通知日誌。",
        zh_cn: "已将测试通知发送至通知日志。",
        ja: "テスト通知を通知ログに送信しました。",
        ko: "테스트 알림을 알림 로그에 보냈습니다.",
        de: "Testbenachrichtigung an das Benachrichtigungsprotokoll gesendet.",
        fr: "Notification de test envoyée au journal des notifications.",
        es: "Notificación de prueba enviada al registro de notificaciones.",
        pt_br: "Notificação de teste enviada ao log de notificações.",
        ru: "Тестовое уведомление отправлено в журнал уведомлений.",
    )
}

pub fn tr_notif_log_cleared() -> &'static str {
    tr_lang!(
        en: "Cleared Notification Log.",
        zh_tw: "已清除通知日誌。",
        zh_cn: "已清除通知日志。",
        ja: "通知ログをクリアしました。",
        ko: "알림 로그를 지웠습니다.",
        de: "Benachrichtigungsprotokoll gelöscht.",
        fr: "Journal des notifications effacé.",
        es: "Registro de notificaciones borrado.",
        pt_br: "Log de notificações limpo.",
        ru: "Журнал уведомлений очищен.",
    )
}

pub fn tr_notif_entries(count: usize) -> String {
    tr_fmt!(
            en: "{count} entries",
            zh_tw: "{count} 筆項目",
            zh_cn: "{count} 条记录",
            ja: "{count} 件",
            ko: "{count}개 항목",
            de: "{count} Einträge",
            fr: "{count} entrées",
            es: "{count} entradas",
            pt_br: "{count} entradas",
            ru: "{count} записей",
        count = count,
    )
}

pub fn tr_ml_unknown_time() -> &'static str {
    tr_lang!(
        en: "unknown time",
        zh_tw: "未知時間",
        zh_cn: "未知时间",
        ja: "時刻不明",
        ko: "알 수 없는 시간",
        de: "unbekannte Zeit",
        fr: "heure inconnue",
        es: "hora desconocida",
        pt_br: "hora desconhecida",
        ru: "неизвестное время",
    )
}

pub fn tr_ml_attachment_only() -> &'static str {
    tr_lang!(
        en: "(no text content / attachment only)",
        zh_tw: "（無文字內容／僅附件）",
        zh_cn: "（无文本内容／仅附件）",
        ja: "（テキストなし／添付のみ）",
        ko: "(텍스트 없음 / 첨부만 있음)",
        de: "(kein Textinhalt / nur Anhang)",
        fr: "(aucun texte / pièce jointe uniquement)",
        es: "(sin contenido de texto / solo adjunto)",
        pt_br: "(sem texto / apenas anexo)",
        ru: "(нет текста / только вложение)",
    )
}

pub fn tr_ml_prev_edits(count: usize, id: &str) -> String {
    tr_fmt!(
            en: "{count} previous edit(s) recorded  ·  ID {id}",
            zh_tw: "已記錄 {count} 次先前的編輯  ·  ID {id}",
            zh_cn: "已记录 {count} 次之前的编辑  ·  ID {id}",
            ja: "以前の編集 {count} 件を記録  ·  ID {id}",
            ko: "이전 편집 {count}건 기록됨  ·  ID {id}",
            de: "{count} vorherige Bearbeitung(en) aufgezeichnet  ·  ID {id}",
            fr: "{count} modification(s) précédente(s) enregistrée(s)  ·  ID {id}",
            es: "{count} edición(es) anterior(es) registrada(s)  ·  ID {id}",
            pt_br: "{count} edição(ões) anterior(es) registrada(s)  ·  ID {id}",
            ru: "Записано предыдущих правок: {count}  ·  ID {id}",
        count = count,
        id = id,
    )
}

pub fn tr_ml_author_edits(author: &str, count: usize) -> String {
    tr_fmt!(
            en: "@{author} ({count} edits)",
            zh_tw: "@{author}（{count} 次編輯）",
            zh_cn: "@{author}（{count} 次编辑）",
            ja: "@{author}（{count} 回編集）",
            ko: "@{author} ({count}회 편집)",
            de: "@{author} ({count} Bearbeitungen)",
            fr: "@{author} ({count} modifications)",
            es: "@{author} ({count} ediciones)",
            pt_br: "@{author} ({count} edições)",
            ru: "@{author} ({count} правок)",
        author = author,
        count = count,
    )
}

pub fn tr_ml_msg_location(author: &str, channel: &str, id: &str) -> String {
    tr_fmt!(
            en: "@{author} in #{channel}  ·  Message ID {id}",
            zh_tw: "@{author} 於 #{channel}  ·  訊息 ID {id}",
            zh_cn: "@{author} 在 #{channel}  ·  消息 ID {id}",
            ja: "@{author} の #{channel}  ·  メッセージ ID {id}",
            ko: "@{author} / #{channel}  ·  메시지 ID {id}",
            de: "@{author} in #{channel}  ·  Nachrichten-ID {id}",
            fr: "@{author} dans #{channel}  ·  ID du message {id}",
            es: "@{author} en #{channel}  ·  ID del mensaje {id}",
            pt_br: "@{author} em #{channel}  ·  ID da mensagem {id}",
            ru: "@{author} в #{channel}  ·  ID сообщения {id}",
        author = author,
        channel = channel,
        id = id,
    )
}

pub fn tr_ml_empty() -> &'static str {
    tr_lang!(
        en: "(empty)",
        zh_tw: "（空白）",
        zh_cn: "（空）",
        ja: "（空）",
        ko: "(비어 있음)",
        de: "(leer)",
        fr: "(vide)",
        es: "(vacío)",
        pt_br: "(vazio)",
        ru: "(пусто)",
    )
}

pub fn tr_ml_clear_history() -> &'static str {
    tr_lang!(
        en: "Clear history",
        zh_tw: "清除歷史紀錄",
        zh_cn: "清除历史记录",
        ja: "履歴をクリア",
        ko: "기록 지우기",
        de: "Verlauf löschen",
        fr: "Effacer l'historique",
        es: "Borrar historial",
        pt_br: "Limpar histórico",
        ru: "Очистить историю",
    )
}

pub fn tr_ml_edit_history_title() -> &'static str {
    tr_lang!(
        en: "Message Edit History",
        zh_tw: "訊息編輯歷史",
        zh_cn: "消息编辑历史",
        ja: "メッセージ編集履歴",
        ko: "메시지 편집 기록",
        de: "Nachrichten-Bearbeitungsverlauf",
        fr: "Historique des modifications du message",
        es: "Historial de ediciones del mensaje",
        pt_br: "Histórico de edições da mensagem",
        ru: "История редактирования сообщения",
    )
}

pub fn tr_none() -> &'static str {
    tr_lang!(
        en: "none",
        zh_tw: "無",
        zh_cn: "无",
        ja: "なし",
        ko: "없음",
        de: "keine",
        fr: "aucun",
        es: "ninguno",
        pt_br: "nenhum",
        ru: "нет",
    )
}

pub fn tr_mcp_loopback_port() -> &'static str {
    tr_lang!(
        en: "Loopback Port:",
        zh_tw: "本機迴路連接埠：",
        zh_cn: "本机回环端口：",
        ja: "ループバックポート:",
        ko: "루프백 포트:",
        de: "Loopback-Port:",
        fr: "Port loopback :",
        es: "Puerto loopback:",
        pt_br: "Porta loopback:",
        ru: "Порт обратной петли:",
    )
}

pub fn tr_mcp_listening(port: u16) -> String {
    tr_fmt!(
        en: "MCP server listening on 127.0.0.1:{port}/mcp.",
        zh_tw: "MCP 伺服器正在監聽 127.0.0.1:{port}/mcp。",
        zh_cn: "MCP 服务器正在监听 127.0.0.1:{port}/mcp。",
        ja: "MCP サーバーは 127.0.0.1:{port}/mcp で待機中です。",
        ko: "MCP 서버가 127.0.0.1:{port}/mcp 에서 수신 대기 중입니다.",
        de: "MCP-Server lauscht auf 127.0.0.1:{port}/mcp.",
        fr: "Serveur MCP à l'écoute sur 127.0.0.1:{port}/mcp.",
        es: "Servidor MCP escuchando en 127.0.0.1:{port}/mcp.",
        pt_br: "Servidor MCP escutando em 127.0.0.1:{port}/mcp.",
        ru: "MCP-сервер прослушивает 127.0.0.1:{port}/mcp.",
        port = port,
    )
}

pub fn tr_mcp_listening_http(port: u16) -> String {
    tr_fmt!(
        en: "MCP server listening on http://127.0.0.1:{port}/mcp.",
        zh_tw: "MCP 伺服器正在監聽 http://127.0.0.1:{port}/mcp。",
        zh_cn: "MCP 服务器正在监听 http://127.0.0.1:{port}/mcp。",
        ja: "MCP サーバーは http://127.0.0.1:{port}/mcp で待機中です。",
        ko: "MCP 서버가 http://127.0.0.1:{port}/mcp 에서 수신 대기 중입니다.",
        de: "MCP-Server lauscht auf http://127.0.0.1:{port}/mcp.",
        fr: "Serveur MCP à l'écoute sur http://127.0.0.1:{port}/mcp.",
        es: "Servidor MCP escuchando en http://127.0.0.1:{port}/mcp.",
        pt_br: "Servidor MCP escutando em http://127.0.0.1:{port}/mcp.",
        ru: "MCP-сервер прослушивает http://127.0.0.1:{port}/mcp.",
        port = port,
    )
}

pub fn tr_ml_previous_edits(count: usize, id: &str) -> String {
    tr_fmt!(
        en: "{count} previous edit(s) recorded  ·  ID {id}",
        zh_tw: "已記錄 {count} 次先前編輯  ·  ID {id}",
        zh_cn: "已记录 {count} 次先前编辑  ·  ID {id}",
        ja: "過去の編集 {count} 件を記録  ·  ID {id}",
        ko: "이전 편집 {count}건 기록됨  ·  ID {id}",
        de: "{count} frühere Bearbeitung(en) aufgezeichnet  ·  ID {id}",
        fr: "{count} modification(s) précédente(s) enregistrée(s)  ·  ID {id}",
        es: "{count} edición(es) anterior(es) registrada(s)  ·  ID {id}",
        pt_br: "{count} edição(ões) anterior(es) registrada(s)  ·  ID {id}",
        ru: "Записано предыдущих правок: {count}  ·  ID {id}",
        count = count,
        id = id,
    )
}

pub fn tr_vencord_team() -> &'static str {
    tr_lang!(
        en: "Vencord Team",
        zh_tw: "Vencord 團隊",
        zh_cn: "Vencord 团队",
        ja: "Vencord チーム",
        ko: "Vencord 팀",
        de: "Vencord-Team",
        fr: "Équipe Vencord",
        es: "Equipo de Vencord",
        pt_br: "Equipe Vencord",
        ru: "Команда Vencord",
    )
}

pub fn tr_mcp_ui_group_header(arrow: &str) -> String {
    format!("{arrow} {}", tr_mcp_mode_ui_label())
}

pub fn tr_mcp_api_group_header(arrow: &str) -> String {
    format!("{arrow} {}", tr_mcp_mode_api_label())
}

pub fn tr_ml_edited_tag() -> &'static str {
    tr_lang!(
        en: "(edited)",
        zh_tw: "（已編輯）",
        zh_cn: "（已编辑）",
        ja: "（編集済み）",
        ko: "(수정됨)",
        de: "(bearbeitet)",
        fr: "(modifié)",
        es: "(editado)",
        pt_br: "(editado)",
        ru: "(изменено)",
    )
}

pub fn tr_ml_one_deleted_message() -> &'static str {
    tr_lang!(
        en: "1 deleted message",
        zh_tw: "1 則已刪除的訊息",
        zh_cn: "1 条已删除的消息",
        ja: "削除されたメッセージ 1 件",
        ko: "삭제된 메시지 1개",
        de: "1 gelöschte Nachricht",
        fr: "1 message supprimé",
        es: "1 mensaje eliminado",
        pt_br: "1 mensagem excluída",
        ru: "1 удалённое сообщение",
    )
}

