//! Localized strings for MCP tabs, settings page, and risk warning modal.

use super::*;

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

