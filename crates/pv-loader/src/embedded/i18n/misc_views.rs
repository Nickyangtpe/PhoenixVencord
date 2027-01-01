//! Localized strings for Updater, Cloud, Patch Helper, Backup, Notifications, MessageLogger, and Logging.

use super::*;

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

pub fn tr_clear_unused_cache() -> &'static str {
    tr_lang!(
        en: "Clear Unused Cache",
        zh_tw: "清除閒置快取",
        zh_cn: "清除闲置缓存",
        ja: "未使用キャッシュを削除",
        ko: "미사용 캐시 정리",
        de: "Ungenutzten Cache leeren",
        fr: "Vider le cache inutilisé",
        es: "Limpiar caché sin uso",
        pt_br: "Limpar cache não utilizado",
        ru: "Очистить неиспользуемый кэш",
    )
}

pub fn tr_cleared_unused_cache(files: usize, mb: &str) -> String {
    tr_fmt!(
        en: "Cleared {files} unused cache files ({mb} MB freed).",
        zh_tw: "已清除 {files} 個閒置快取檔案（釋放 {mb} MB）。",
        zh_cn: "已清除 {files} 个闲置缓存文件（释放 {mb} MB）。",
        ja: "未使用のキャッシュ {files} 件を削除しました（{mb} MB 解放）。",
        ko: "미사용 캐시 파일 {files}개를 정리했습니다({mb} MB 확보).",
        de: "{files} ungenutzte Cache-Dateien gelöscht ({mb} MB freigegeben).",
        fr: "{files} fichiers de cache inutilisés supprimés ({mb} Mo libérés).",
        es: "Se eliminaron {files} archivos de caché sin uso ({mb} MB liberados).",
        pt_br: "{files} arquivos de cache não utilizados removidos ({mb} MB liberados).",
        ru: "Удалено неиспользуемых файлов кэша: {files} (освобождено {mb} МБ).",
        files = files,
        mb = mb,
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

pub fn tr_ml_open_channel() -> &'static str {
    tr_lang!(
        en: "Open Channel",
        zh_tw: "開啟頻道",
        zh_cn: "打开频道",
        ja: "チャンネルを開く",
        ko: "채널 열기",
        de: "Kanal öffnen",
        fr: "Ouvrir le salon",
        es: "Abrir canal",
        pt_br: "Abrir canal",
        ru: "Открыть канал",
    )
}

pub fn tr_notif_types() -> &'static str {
    tr_lang!(
        en: "Notification Types",
        zh_tw: "通知類型",
        zh_cn: "通知类型",
        ja: "通知の種類",
        ko: "알림 유형",
        de: "Benachrichtigungstypen",
        fr: "Types de notifications",
        es: "Tipos de notificación",
        pt_br: "Tipos de notificação",
        ru: "Типы уведомлений",
    )
}

pub fn tr_notif_types_desc() -> &'static str {
    tr_lang!(
        en: "Choose which notification severity levels are shown as popups.",
        zh_tw: "選擇哪些類型的通知要顯示彈出提醒。",
        zh_cn: "选择哪些类型的通知显示弹出提醒。",
        ja: "ポップアップ表示する通知の種類を選択します。",
        ko: "팝업으로 표시할 알림 유형을 선택합니다.",
        de: "Wähle aus, welche Benachrichtigungsstufen als Popup angezeigt werden.",
        fr: "Choisissez les niveaux de notification affichés en popup.",
        es: "Elige qué tipos de notificación se muestran como ventana emergente.",
        pt_br: "Escolha quais tipos de notificação aparecem como popup.",
        ru: "Выберите типы уведомлений для показа во всплывающих окнах.",
    )
}

pub fn tr_notif_kind_info() -> &'static str {
    tr_lang!(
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
    )
}

pub fn tr_notif_kind_success() -> &'static str {
    tr_lang!(
        en: "Success",
        zh_tw: "成功",
        zh_cn: "成功",
        ja: "成功",
        ko: "성공",
        de: "Erfolg",
        fr: "Succès",
        es: "Éxito",
        pt_br: "Sucesso",
        ru: "Успех",
    )
}

pub fn tr_notif_kind_warning() -> &'static str {
    tr_lang!(
        en: "Warning",
        zh_tw: "警告",
        zh_cn: "警告",
        ja: "警告",
        ko: "경고",
        de: "Warnung",
        fr: "Avertissement",
        es: "Advertencia",
        pt_br: "Aviso",
        ru: "Предупреждение",
    )
}

pub fn tr_notif_kind_error() -> &'static str {
    tr_lang!(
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
    )
}

