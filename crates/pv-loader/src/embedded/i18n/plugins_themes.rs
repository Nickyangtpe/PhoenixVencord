//! Localized strings for Plugins tab, Themes tab, plugin tags, and theme presets.

use super::*;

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

// --- Theme appearance / accent / QuickCSS / online guidance ---

pub fn tr_accent_preset(idx: usize) -> &'static str {
    match idx {
        0 => tr_lang!(
            en: "Blurple",
            zh_tw: "藍紫色",
            zh_cn: "蓝紫色",
            ja: "ブルーパープル",
            ko: "블러플",
            de: "Blurple",
            fr: "Blurple",
            es: "Blurple",
            pt_br: "Blurple",
            ru: "Blurple",
        ),
        1 => tr_lang!(
            en: "Green",
            zh_tw: "綠色",
            zh_cn: "绿色",
            ja: "グリーン",
            ko: "그린",
            de: "Grün",
            fr: "Vert",
            es: "Verde",
            pt_br: "Verde",
            ru: "Зелёный",
        ),
        2 => tr_lang!(
            en: "Yellow",
            zh_tw: "黃色",
            zh_cn: "黄色",
            ja: "イエロー",
            ko: "옐로",
            de: "Gelb",
            fr: "Jaune",
            es: "Amarillo",
            pt_br: "Amarelo",
            ru: "Жёлтый",
        ),
        3 => tr_lang!(
            en: "Red",
            zh_tw: "紅色",
            zh_cn: "红色",
            ja: "レッド",
            ko: "레드",
            de: "Rot",
            fr: "Rouge",
            es: "Rojo",
            pt_br: "Vermelho",
            ru: "Красный",
        ),
        4 => tr_lang!(
            en: "Fuchsia",
            zh_tw: "洋紅",
            zh_cn: "洋红",
            ja: "フクシア",
            ko: "푸시아",
            de: "Fuchsia",
            fr: "Fuchsia",
            es: "Fucsia",
            pt_br: "Fúcsia",
            ru: "Фуксия",
        ),
        _ => tr_lang!(
            en: "Cyan",
            zh_tw: "青色",
            zh_cn: "青色",
            ja: "シアン",
            ko: "시안",
            de: "Cyan",
            fr: "Cyan",
            es: "Cian",
            pt_br: "Ciano",
            ru: "Голубой",
        ),
    }
}

pub fn tr_clear_accent() -> &'static str {
    tr_lang!(
        en: "Clear Accent",
        zh_tw: "清除強調色",
        zh_cn: "清除强调色",
        ja: "アクセントをクリア",
        ko: "강조색 지우기",
        de: "Akzent löschen",
        fr: "Effacer l'accent",
        es: "Borrar acento",
        pt_br: "Limpar destaque",
        ru: "Сбросить акцент",
    )
}

pub fn tr_themes_title() -> &'static str {
    tr_lang!(
        en: "Themes",
        zh_tw: "外觀主題",
        zh_cn: "外观主题",
        ja: "テーマ",
        ko: "테마",
        de: "Themes",
        fr: "Thèmes",
        es: "Temas",
        pt_br: "Temas",
        ru: "Темы",
    )
}

pub fn tr_themes_status_title() -> &'static str {
    tr_lang!(
        en: "Theme Status",
        zh_tw: "主題狀態",
        zh_cn: "主题状态",
        ja: "テーマの状態",
        ko: "테마 상태",
        de: "Theme-Status",
        fr: "État du thème",
        es: "Estado del tema",
        pt_br: "Status do tema",
        ru: "Состояние темы",
    )
}

pub fn tr_themes_status_base_theme() -> &'static str {
    tr_lang!(
        en: "Base theme",
        zh_tw: "基礎主題",
        zh_cn: "基础主题",
        ja: "ベーステーマ",
        ko: "기본 테마",
        de: "Basis-Design",
        fr: "Thème de base",
        es: "Tema base",
        pt_br: "Tema base",
        ru: "Базовая тема",
    )
}

pub fn tr_themes_status_local_theme() -> &'static str {
    tr_lang!(
        en: "Local theme",
        zh_tw: "本機主題",
        zh_cn: "本地主题",
        ja: "ローカルテーマ",
        ko: "로컬 테마",
        de: "Lokales Theme",
        fr: "Thème local",
        es: "Tema local",
        pt_br: "Tema local",
        ru: "Локальная тема",
    )
}

pub fn tr_themes_status_accent() -> &'static str {
    tr_lang!(
        en: "Accent color",
        zh_tw: "強調色",
        zh_cn: "强调色",
        ja: "アクセントカラー",
        ko: "강조색",
        de: "Akzentfarbe",
        fr: "Couleur d'accent",
        es: "Color de acento",
        pt_br: "Cor de destaque",
        ru: "Акцентный цвет",
    )
}

pub fn tr_themes_status_quickcss() -> &'static str {
    tr_lang!(
        en: "QuickCSS",
        zh_tw: "QuickCSS",
        zh_cn: "QuickCSS",
        ja: "QuickCSS",
        ko: "QuickCSS",
        de: "QuickCSS",
        fr: "QuickCSS",
        es: "QuickCSS",
        pt_br: "QuickCSS",
        ru: "QuickCSS",
    )
}

pub fn tr_themes_status_colors() -> &'static str {
    tr_lang!(
        en: "Token color overrides",
        zh_tw: "權杖顏色覆寫",
        zh_cn: "令牌颜色覆盖",
        ja: "トークン色の上書き",
        ko: "토큰 색상 재정의",
        de: "Token-Farbüberschreibungen",
        fr: "Surcharges de couleurs",
        es: "Anulaciones de color",
        pt_br: "Substituições de cor",
        ru: "Переопределения цветов",
    )
}

pub fn tr_themes_base_title() -> &'static str {
    tr_lang!(
        en: "Base Theme",
        zh_tw: "基礎主題",
        zh_cn: "基础主题",
        ja: "ベーステーマ",
        ko: "기본 테마",
        de: "Basis-Design",
        fr: "Thème de base",
        es: "Tema base",
        pt_br: "Tema base",
        ru: "Базовая тема",
    )
}

pub fn tr_themes_base_desc() -> &'static str {
    tr_lang!(
        en: "Overrides Discord's base palette. Select Default (None) to restore the native theme.",
        zh_tw: "覆寫 Discord 的基礎調色盤。選擇「預設（無）」可還原原生主題。",
        zh_cn: "覆盖 Discord 的基础调色板。选择“默认（无）”可还原原生主题。",
        ja: "Discord のベースパレットを上書きします。「デフォルト（なし）」で元のテーマに戻します。",
        ko: "Discord의 기본 팔레트를 재정의합니다. '기본 (없음)'을 선택하면 원래 테마로 돌아갑니다.",
        de: "Überschreibt Discords Basispalette. Wähle „Standard (Keine)“, um das native Theme wiederherzustellen.",
        fr: "Remplace la palette de base de Discord. Choisissez « Par défaut (Aucun) » pour restaurer le thème natif.",
        es: "Reemplaza la paleta base de Discord. Elige «Predeterminado (Ninguno)» para restaurar el tema nativo.",
        pt_br: "Substitui a paleta base do Discord. Selecione “Padrão (Nenhum)” para restaurar o tema nativo.",
        ru: "Переопределяет базовую палитру Discord. Выберите «По умолчанию (нет)», чтобы вернуть исходную тему.",
    )
}

pub fn tr_themes_accent_title() -> &'static str {
    tr_lang!(
        en: "Accent Color",
        zh_tw: "強調色",
        zh_cn: "强调色",
        ja: "アクセントカラー",
        ko: "강조색",
        de: "Akzentfarbe",
        fr: "Couleur d'accent",
        es: "Color de acento",
        pt_br: "Cor de destaque",
        ru: "Акцентный цвет",
    )
}

pub fn tr_themes_accent_desc() -> &'static str {
    tr_lang!(
        en: "Overrides the brand accent tokens. Pick a swatch to apply it or clear it to restore the default.",
        zh_tw: "覆寫品牌強調色權杖。點選色票即可套用，或清除以還原預設值。",
        zh_cn: "覆盖品牌强调色令牌。点选色块即可应用，或清除以恢复默认值。",
        ja: "ブランドのアクセントトークンを上書きします。スウォッチを選んで適用するか、クリアして既定値に戻します。",
        ko: "브랜드 강조색 토큰을 재정의합니다. 색상을 선택해 적용하거나 지워서 기본값으로 되돌리세요.",
        de: "Überschreibt die Marken-Akzent-Tokens. Wähle ein Feld zum Anwenden oder lösche es, um den Standard wiederherzustellen.",
        fr: "Remplace les jetons d'accent de la marque. Choisissez une pastille pour l'appliquer ou effacez-la pour revenir au défaut.",
        es: "Reemplaza los tokens de acento de la marca. Elige una muestra para aplicarla o bórrala para restaurar el valor predeterminado.",
        pt_br: "Substitui os tokens de destaque da marca. Escolha uma amostra para aplicar ou limpe para restaurar o padrão.",
        ru: "Переопределяет акцентные токены бренда. Выберите образец для применения или сбросьте его до значения по умолчанию.",
    )
}

pub fn tr_themes_quickcss_title() -> &'static str {
    tr_lang!(
        en: "QuickCSS",
        zh_tw: "QuickCSS",
        zh_cn: "QuickCSS",
        ja: "QuickCSS",
        ko: "QuickCSS",
        de: "QuickCSS",
        fr: "QuickCSS",
        es: "QuickCSS",
        pt_br: "QuickCSS",
        ru: "QuickCSS",
    )
}

pub fn tr_themes_quickcss_desc() -> &'static str {
    tr_lang!(
        en: "Loads CSS variables from quickCss.css. Independent from local .theme.css files.",
        zh_tw: "從 quickCss.css 載入 CSS 變數，與本機 .theme.css 檔案互相獨立。",
        zh_cn: "从 quickCss.css 加载 CSS 变量，与本地 .theme.css 文件相互独立。",
        ja: "quickCss.css から CSS 変数を読み込みます。ローカルの .theme.css とは独立しています。",
        ko: "quickCss.css에서 CSS 변수를 불러옵니다. 로컬 .theme.css 파일과 독립적입니다.",
        de: "Lädt CSS-Variablen aus quickCss.css. Unabhängig von lokalen .theme.css-Dateien.",
        fr: "Charge les variables CSS depuis quickCss.css, indépendamment des fichiers .theme.css locaux.",
        es: "Carga variables CSS desde quickCss.css, de forma independiente a los archivos .theme.css locales.",
        pt_br: "Carrega variáveis CSS de quickCss.css, de forma independente dos arquivos .theme.css locais.",
        ru: "Загружает CSS-переменные из quickCss.css независимо от локальных файлов .theme.css.",
    )
}

pub fn tr_themes_reset_title() -> &'static str {
    tr_lang!(
        en: "Reset Theme Overrides",
        zh_tw: "重設主題覆寫",
        zh_cn: "重置主题覆盖",
        ja: "テーマの上書きをリセット",
        ko: "테마 재정의 초기화",
        de: "Theme-Überschreibungen zurücksetzen",
        fr: "Réinitialiser les surcharges",
        es: "Restablecer anulaciones de tema",
        pt_br: "Redefinir substituições de tema",
        ru: "Сбросить переопределения темы",
    )
}

pub fn tr_themes_reset_desc() -> &'static str {
    tr_lang!(
        en: "Clears the base theme, accent color, token color overrides, active .theme.css/.pvtheme, and QuickCSS to restore Discord's default look.",
        zh_tw: "清除基礎主題、強調色、權杖顏色覆寫、目前套用的 .theme.css／.pvtheme 與 QuickCSS，還原 Discord 預設外觀。",
        zh_cn: "清除基础主题、强调色、令牌颜色覆盖、当前应用的 .theme.css/.pvtheme 与 QuickCSS，还原 Discord 默认外观。",
        ja: "ベーステーマ、アクセントカラー、トークン色の上書き、適用中の .theme.css/.pvtheme と QuickCSS をクリアし、Discord のデフォルト外観に戻します。",
        ko: "기본 테마, 강조색, 토큰 색상 재정의, 적용 중인 .theme.css/.pvtheme 및 QuickCSS를 지워 Discord 기본 모양으로 되돌립니다.",
        de: "Löscht Basis-Design, Akzentfarbe, Token-Farbüberschreibungen, aktive .theme.css/.pvtheme-Datei und QuickCSS, um das Standardaussehen von Discord wiederherzustellen.",
        fr: "Efface le thème de base, la couleur d'accent, les surcharges de couleurs, le .theme.css/.pvtheme actif et QuickCSS pour restaurer l'apparence par défaut de Discord.",
        es: "Borra el tema base, el color de acento, las anulaciones de color, el .theme.css/.pvtheme activo y QuickCSS para restaurar la apariencia predeterminada de Discord.",
        pt_br: "Limpa o tema base, a cor de destaque, as substituições de cor, o .theme.css/.pvtheme ativo e o QuickCSS para restaurar a aparência padrão do Discord.",
        ru: "Сбрасывает базовую тему, акцентный цвет, переопределения цветов, активный .theme.css/.pvtheme и QuickCSS, возвращая стандартный вид Discord.",
    )
}

pub fn tr_themes_online_steps(folder: &str) -> String {
    tr_fmt!(
        en: "1. Download a .theme.css file from a trusted source.\n2. Place it in: {folder}\n3. Open Local Themes, click Reload Themes, then select the file.",
        zh_tw: "1. 從可信來源下載 .theme.css 檔案。\n2. 將檔案放入：{folder}\n3. 前往「本機主題」，點擊「重新載入主題」，再選擇該檔案。",
        zh_cn: "1. 从可信来源下载 .theme.css 文件。\n2. 将文件放入：{folder}\n3. 前往“本地主题”，点击“重新加载主题”，再选择该文件。",
        ja: "1. 信頼できる配布元から .theme.css ファイルをダウンロードします。\n2. 次のフォルダーに配置します：{folder}\n3. 「ローカルテーマ」を開き、「テーマを再読み込み」を押してからファイルを選択します。",
        ko: "1. 신뢰할 수 있는 곳에서 .theme.css 파일을 다운로드합니다.\n2. 다음 폴더에 넣습니다: {folder}\n3. '로컬 테마'로 이동해 '테마 다시 불러오기'를 누른 뒤 파일을 선택합니다.",
        de: "1. Lade eine .theme.css-Datei aus einer vertrauenswürdigen Quelle herunter.\n2. Lege sie hier ab: {folder}\n3. Öffne „Lokale Themes“, klicke auf „Themen neu laden“ und wähle die Datei aus.",
        fr: "1. Téléchargez un fichier .theme.css depuis une source fiable.\n2. Placez-le dans : {folder}\n3. Ouvrez « Thèmes locaux », cliquez sur « Recharger » puis sélectionnez le fichier.",
        es: "1. Descarga un archivo .theme.css de una fuente confiable.\n2. Colócalo en: {folder}\n3. Abre «Temas locales», haz clic en «Recargar temas» y selecciona el archivo.",
        pt_br: "1. Baixe um arquivo .theme.css de uma fonte confiável.\n2. Coloque-o em: {folder}\n3. Abra “Temas locais”, clique em “Recarregar temas” e selecione o arquivo.",
        ru: "1. Скачайте файл .theme.css из надёжного источника.\n2. Поместите его в папку: {folder}\n3. Откройте «Локальные темы», нажмите «Перезагрузить темы» и выберите файл.",
        folder = folder,
    )
}

pub fn tr_themes_open_local_tab() -> &'static str {
    tr_lang!(
        en: "Go to Local Themes",
        zh_tw: "前往本機主題",
        zh_cn: "前往本地主题",
        ja: "ローカルテーマへ移動",
        ko: "로컬 테마로 이동",
        de: "Zu lokalen Themes",
        fr: "Aller aux thèmes locaux",
        es: "Ir a temas locales",
        pt_br: "Ir para temas locais",
        ru: "К локальным темам",
    )
}

pub fn tr_accent_preset_status(name: &str) -> String {
    tr_fmt!(
        en: "Accent color set to {name}",
        zh_tw: "強調色已設為 {name}",
        zh_cn: "强调色已设为 {name}",
        ja: "アクセントカラーを {name} に設定しました",
        ko: "강조색이 {name}(으)로 설정되었습니다",
        de: "Akzentfarbe auf {name} gesetzt",
        fr: "Couleur d'accent définie sur {name}",
        es: "Color de acento establecido en {name}",
        pt_br: "Cor de destaque definida como {name}",
        ru: "Акцентный цвет установлен: {name}",
        name = name,
    )
}

pub fn tr_accent_cleared() -> &'static str {
    tr_lang!(
        en: "Cleared accent color override.",
        zh_tw: "已清除強調色覆寫。",
        zh_cn: "已清除强调色覆盖。",
        ja: "アクセントカラーの上書きをクリアしました。",
        ko: "강조색 재정의를 지웠습니다.",
        de: "Akzentfarben-Überschreibung gelöscht.",
        fr: "Surcharge de couleur d'accent effacée.",
        es: "Anulación de color de acento borrada.",
        pt_br: "Substituição de cor de destaque limpa.",
        ru: "Переопределение акцентного цвета сброшено.",
    )
}

pub fn tr_quickcss_toggled_status(on: bool) -> &'static str {
    if on {
        tr_lang!(
            en: "QuickCSS enabled.",
            zh_tw: "已啟用 QuickCSS。",
            zh_cn: "已启用 QuickCSS。",
            ja: "QuickCSS を有効にしました。",
            ko: "QuickCSS를 활성화했습니다.",
            de: "QuickCSS aktiviert.",
            fr: "QuickCSS activé.",
            es: "QuickCSS activado.",
            pt_br: "QuickCSS ativado.",
            ru: "QuickCSS включён.",
        )
    } else {
        tr_lang!(
            en: "QuickCSS disabled.",
            zh_tw: "已停用 QuickCSS。",
            zh_cn: "已禁用 QuickCSS。",
            ja: "QuickCSS を無効にしました。",
            ko: "QuickCSS를 비활성화했습니다.",
            de: "QuickCSS deaktiviert.",
            fr: "QuickCSS désactivé.",
            es: "QuickCSS desactivado.",
            pt_br: "QuickCSS desativado.",
            ru: "QuickCSS отключён.",
        )
    }
}

pub fn tr_quickcss_value(enabled: bool, bytes: usize) -> String {
    if enabled {
        tr_fmt!(
            en: "Enabled ({bytes} bytes)",
            zh_tw: "已啟用（{bytes} 位元組）",
            zh_cn: "已启用（{bytes} 字节）",
            ja: "有効（{bytes} バイト）",
            ko: "활성화됨 ({bytes}바이트)",
            de: "Aktiviert ({bytes} Bytes)",
            fr: "Activé ({bytes} octets)",
            es: "Activado ({bytes} bytes)",
            pt_br: "Ativado ({bytes} bytes)",
            ru: "Включён ({bytes} байт)",
            bytes = bytes,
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
            ru: "Отключён",
        )
        .to_string()
    }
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

pub fn tr_show_plugin_tags() -> &'static str {
    tr_lang!(
        en: "Show Plugin Tags",
        zh_tw: "顯示插件標籤",
        zh_cn: "显示插件标签",
        ja: "プラグインタグを表示",
        ko: "플러그인 태그 표시",
        de: "Plugin-Tags anzeigen",
        fr: "Afficher les tags des plugins",
        es: "Mostrar etiquetas de plugins",
        pt_br: "Mostrar tags de plugins",
        ru: "Показывать теги плагинов",
    )
}

pub fn tr_show_plugin_tags_desc() -> &'static str {
    tr_lang!(
        en: "Display category tags next to each plugin's settings button (off by default)",
        zh_tw: "在插件設定按鈕左側顯示分類標籤（預設關閉）",
        zh_cn: "在插件设置按钮左侧显示分类标签（默认关闭）",
        ja: "プラグイン設定ボタンの左側にカテゴリタグを表示します（既定でオフ）",
        ko: "플러그인 설정 버튼 왼쪽에 카테고리 태그를 표시합니다 (기본값 꺼짐)",
        de: "Zeigt Kategorie-Tags links neben den Plugin-Einstellungen an (standardmäßig aus)",
        fr: "Afficher les tags de catégorie à gauche du bouton des paramètres (désactivé par défaut)",
        es: "Mostrar etiquetas de categoría junto al botón de ajustes (desactivado por defecto)",
        pt_br: "Exibir tags de categoria ao lado do botão de configurações (desativado por padrão)",
        ru: "Показывать теги категорий слева от кнопки настроек плагина (выключено по умолчанию)",
    )
}

pub fn tr_show_verified_badges() -> &'static str {
    tr_lang!(
        en: "Show Verified Badges",
        zh_tw: "顯示已驗證標籤",
        zh_cn: "显示已验证标签",
        ja: "認証済みバッジを表示",
        ko: "인증됨 배지 표시",
        de: "Verifiziert-Abzeichen anzeigen",
        fr: "Afficher les badges vérifiés",
        es: "Mostrar etiquetas verificadas",
        pt_br: "Mostrar selos verificados",
        ru: "Показывать значки проверки",
    )
}

pub fn tr_show_verified_badges_desc() -> &'static str {
    tr_lang!(
        en: "Display the Verified badge next to each plugin's settings button",
        zh_tw: "在插件設定按鈕左側顯示已驗證標記（預設關閉）",
        zh_cn: "在插件设置按钮左侧显示已验证标记（默认关闭）",
        ja: "プラグイン設定ボタンの左側に認証済みバッジを表示します",
        ko: "플러그인 설정 버튼 왼쪽에 인증됨 배지를 표시합니다",
        de: "Zeigt das Verifiziert-Abzeichen links neben den Plugin-Einstellungen an",
        fr: "Afficher le badge vérifié à gauche du bouton des paramètres",
        es: "Mostrar la insignia verificada junto al botón de ajustes",
        pt_br: "Exibir o selo verificado ao lado do botão de configurações",
        ru: "Показывать значок проверки слева от кнопки настроек плагина",
    )
}

pub fn tr_expand_plugins(count: usize) -> String {
    let tpl = tr_lang!(
        en: "Show all {n} plugins",
        zh_tw: "展開全部 {n} 個插件",
        zh_cn: "展开全部 {n} 个插件",
        ja: "すべての {n} 個のプラグインを表示",
        ko: "전체 {n}개 플러그인 펼치기",
        de: "Alle {n} Plugins anzeigen",
        fr: "Afficher les {n} extensions",
        es: "Mostrar los {n} complementos",
        pt_br: "Mostrar todos os {n} plugins",
        ru: "Показать все {n} плагинов",
    );
    tpl.replace("{n}", &count.to_string())
}

pub fn tr_collapse_plugins() -> &'static str {
    tr_lang!(
        en: "Collapse plugin list",
        zh_tw: "收合插件列表",
        zh_cn: "收起插件列表",
        ja: "プラグイン一覧を折りたたむ",
        ko: "플러그인 목록 접기",
        de: "Plugin-Liste einklappen",
        fr: "Réduire la liste des extensions",
        es: "Contraer lista de complementos",
        pt_br: "Recolher lista de plugins",
        ru: "Свернуть список плагинов",
    )
}

pub fn tr_scroll_to_top() -> &'static str {
    tr_lang!(
        en: "Back to Top",
        zh_tw: "回到最上面",
        zh_cn: "回到顶部",
        ja: "一番上に戻る",
        ko: "맨 위로",
        de: "Nach oben",
        fr: "Haut de page",
        es: "Volver arriba",
        pt_br: "Voltar ao topo",
        ru: "Наверх",
    )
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
        4 => tr_lang!(
            en: "Darker",
            zh_tw: "更深色",
            zh_cn: "更深色",
            ja: "ダーカー",
            ko: "더 어둡게",
            de: "Dunkler",
            fr: "Plus sombre",
            es: "Más oscuro",
            pt_br: "Mais escuro",
            ru: "Темнее",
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

pub fn tr_verified_badge() -> &'static str {
    tr_lang!(
        en: "Verified",
        zh_tw: "已驗證",
        zh_cn: "已验证",
        ja: "検証済み",
        ko: "검증됨",
        de: "Verifiziert",
        fr: "Vérifié",
        es: "Verificado",
        pt_br: "Verificado",
        ru: "Проверено",
    )
}

pub fn tr_view_raw_sort_keys() -> &'static str {
    tr_lang!(
        en: "Sort Keys",
        zh_tw: "排序鍵名",
        zh_cn: "排序键名",
        ja: "キーを並べ替え",
        ko: "키 정렬",
        de: "Schlüssel sortieren",
        fr: "Trier les clés",
        es: "Ordenar claves",
        pt_br: "Ordenar chaves",
        ru: "Сортировать ключи",
    )
}

pub fn tr_view_raw_strip_sensitive() -> &'static str {
    tr_lang!(
        en: "Hide Sensitive",
        zh_tw: "隱藏敏感欄位",
        zh_cn: "隐藏敏感字段",
        ja: "機密を非表示",
        ko: "민감 정보 숨기기",
        de: "Sensible ausblenden",
        fr: "Masquer sensibles",
        es: "Ocultar sensibles",
        pt_br: "Ocultar sensíveis",
        ru: "Скрыть личное",
    )
}

pub fn tr_view_raw_compact() -> &'static str {
    tr_lang!(
        en: "Compact",
        zh_tw: "精簡模式",
        zh_cn: "紧凑模式",
        ja: "コンパクト",
        ko: "간략히",
        de: "Kompakt",
        fr: "Compact",
        es: "Compacto",
        pt_br: "Compacto",
        ru: "Компактно",
    )
}

pub fn tr_view_raw_copy_id() -> &'static str {
    tr_lang!(
        en: "Copy ID",
        zh_tw: "複製 ID",
        zh_cn: "复制 ID",
        ja: "ID をコピー",
        ko: "ID 복사",
        de: "ID kopieren",
        fr: "Copier l'ID",
        es: "Copiar ID",
        pt_br: "Copiar ID",
        ru: "Копировать ID",
    )
}

pub fn tr_view_raw_copy_json() -> &'static str {
    tr_lang!(
        en: "Copy JSON",
        zh_tw: "複製 JSON",
        zh_cn: "复制 JSON",
        ja: "JSON をコピー",
        ko: "JSON 복사",
        de: "JSON kopieren",
        fr: "Copier JSON",
        es: "Copiar JSON",
        pt_br: "Copiar JSON",
        ru: "Копировать JSON",
    )
}

pub fn tr_view_raw_copied() -> &'static str {
    tr_lang!(
        en: "Copied!",
        zh_tw: "已複製！",
        zh_cn: "已复制！",
        ja: "コピー完了",
        ko: "복사됨!",
        de: "Kopiert!",
        fr: "Copié !",
        es: "¡Copiado!",
        pt_br: "Copiado!",
        ru: "Скопировано!",
    )
}

pub fn tr_view_raw_truncated() -> &'static str {
    tr_lang!(
        en: "... Output truncated in preview. Click 'Copy JSON' for full data.",
        zh_tw: "... 預覽已截斷，請點擊「複製 JSON」取得完整資料。",
        zh_cn: "... 预览已截断，请点击“复制 JSON”获取完整数据。",
        ja: "... プレビューは省略されました。「JSON をコピー」で全文を取得できます。",
        ko: "... 미리보기가 잘렸습니다. 전체 내용은 'JSON 복사'를 누르세요.",
        de: "... Vorschau gekürzt. Für vollständige Daten 'JSON kopieren' klicken.",
        fr: "... Aperçu tronqué. Cliquez sur « Copier JSON » pour tout obtenir.",
        es: "... Vista previa truncada. Pulsa «Copiar JSON» para ver todo.",
        pt_br: "... Prévia truncada. Clique em 'Copiar JSON' para ver tudo.",
        ru: "... Предпросмотр сокращён. Нажмите «Копировать JSON» для полных данных.",
    )
}

// ---------------------------------------------------------------------------
// Custom color picker & Nitro client theme status
// ---------------------------------------------------------------------------

pub fn tr_theme_nitro_active() -> &'static str {
    tr_lang!(
        en: "Nitro Gradient",
        zh_tw: "Nitro 漸層主題",
        zh_cn: "Nitro 渐变主题",
        ja: "Nitro グラデーション",
        ko: "Nitro 그라데이션",
        de: "Nitro-Verlauf",
        fr: "Dégradé Nitro",
        es: "Degradado Nitro",
        pt_br: "Gradiente Nitro",
        ru: "Градиент Nitro",
    )
}

pub fn tr_theme_picker_title() -> &'static str {
    tr_lang!(
        en: "Color Customizer",
        zh_tw: "自訂色彩",
        zh_cn: "自定义色彩",
        ja: "カラーカスタマイズ",
        ko: "색상 사용자 지정",
        de: "Farbanpassung",
        fr: "Personnalisation des couleurs",
        es: "Personalización de color",
        pt_br: "Personalização de cores",
        ru: "Настройка цветов",
    )
}

pub fn tr_theme_picker_desc() -> &'static str {
    tr_lang!(
        en: "Pick a target, choose a swatch, fine-tune RGB, or enter a hex color. Syncs live across Discord.",
        zh_tw: "選擇目標元素，透過色票、RGB 滑桿或 Hex 色碼即時調整並與 Discord 同步。",
        zh_cn: "选择目标元素，通过色板、RGB 滑块或 Hex 色值实时调整并与 Discord 同步。",
        ja: "対象を選び、スウォッチ・RGB スライダー・Hex コードでリアルタイム調整します。",
        ko: "대상을 선택하고 색상표, RGB 슬라이더 또는 Hex 코드로 실시간 조정합니다.",
        de: "Ziel wählen, Farbton anklicken, RGB feinjustieren oder Hex eingeben. Synchronisiert live.",
        fr: "Choisissez une cible, une nuance, ajustez RVB ou saisissez un code Hex en direct.",
        es: "Elige un objetivo, un tono, ajusta RGB o introduce un código Hex en tiempo real.",
        pt_br: "Escolha um alvo, uma cor, ajuste RGB ou insira um código Hex ao vivo.",
        ru: "Выберите элемент, оттенок, настройте RGB или введите Hex-код в реальном времени.",
    )
}

pub fn tr_theme_target(idx: usize) -> &'static str {
    match idx {
        1 => tr_lang!(
            en: "Surface",
            zh_tw: "背景表面",
            zh_cn: "背景表面",
            ja: "サーフェス",
            ko: "배경 표면",
            de: "Oberfläche",
            fr: "Surface",
            es: "Superficie",
            pt_br: "Superfície",
            ru: "Фон",
        ),
        2 => tr_lang!(
            en: "Card",
            zh_tw: "卡片背景",
            zh_cn: "卡片背景",
            ja: "カード",
            ko: "카드",
            de: "Karte",
            fr: "Carte",
            es: "Tarjeta",
            pt_br: "Cartão",
            ru: "Карточка",
        ),
        3 => tr_lang!(
            en: "Input",
            zh_tw: "輸入框",
            zh_cn: "输入框",
            ja: "入力欄",
            ko: "입력창",
            de: "Eingabe",
            fr: "Champ",
            es: "Entrada",
            pt_br: "Entrada",
            ru: "Поле",
        ),
        4 => tr_lang!(
            en: "Text",
            zh_tw: "主要文字",
            zh_cn: "主要文字",
            ja: "本文テキスト",
            ko: "기본 텍스트",
            de: "Text",
            fr: "Texte",
            es: "Texto",
            pt_br: "Texto",
            ru: "Текст",
        ),
        5 => tr_lang!(
            en: "Muted",
            zh_tw: "次要文字",
            zh_cn: "次要文字",
            ja: "補助テキスト",
            ko: "보조 텍스트",
            de: "Gedämpft",
            fr: "Estompé",
            es: "Atenuado",
            pt_br: "Suave",
            ru: "Приглушённый",
        ),
        6 => tr_lang!(
            en: "Link",
            zh_tw: "連結文字",
            zh_cn: "链接文字",
            ja: "リンク",
            ko: "링크",
            de: "Link",
            fr: "Lien",
            es: "Enlace",
            pt_br: "Link",
            ru: "Ссылка",
        ),
        7 => tr_lang!(
            en: "Border",
            zh_tw: "邊框",
            zh_cn: "边框",
            ja: "枠線",
            ko: "테두리",
            de: "Rahmen",
            fr: "Bordure",
            es: "Borde",
            pt_br: "Borda",
            ru: "Рамка",
        ),
        _ => tr_lang!(
            en: "Accent",
            zh_tw: "強調色",
            zh_cn: "强调色",
            ja: "アクセント",
            ko: "강조색",
            de: "Akzent",
            fr: "Accent",
            es: "Acento",
            pt_br: "Destaque",
            ru: "Акцент",
        ),
    }
}

pub fn tr_theme_hex_placeholder() -> &'static str {
    tr_lang!(
        en: "#RRGGBB",
        zh_tw: "#RRGGBB",
        zh_cn: "#RRGGBB",
        ja: "#RRGGBB",
        ko: "#RRGGBB",
        de: "#RRGGBB",
        fr: "#RRGGBB",
        es: "#RRGGBB",
        pt_br: "#RRGGBB",
        ru: "#RRGGBB",
    )
}

pub fn tr_theme_apply_hex() -> &'static str {
    tr_lang!(
        en: "Apply",
        zh_tw: "套用",
        zh_cn: "应用",
        ja: "適用",
        ko: "적용",
        de: "Übernehmen",
        fr: "Appliquer",
        es: "Aplicar",
        pt_br: "Aplicar",
        ru: "Применить",
    )
}

pub fn tr_theme_clear_target() -> &'static str {
    tr_lang!(
        en: "Reset Color",
        zh_tw: "重設此色",
        zh_cn: "重置此色",
        ja: "リセット",
        ko: "색상 초기화",
        de: "Zurücksetzen",
        fr: "Réinitialiser",
        es: "Restablecer",
        pt_br: "Redefinir",
        ru: "Сбросить",
    )
}

pub fn tr_theme_invalid_hex() -> &'static str {
    tr_lang!(
        en: "Invalid hex color (use #RRGGBB).",
        zh_tw: "無效的 Hex 色碼（請使用 #RRGGBB）。",
        zh_cn: "无效的 Hex 色值（请使用 #RRGGBB）。",
        ja: "無効な Hex カラーです（#RRGGBB 形式）。",
        ko: "잘못된 Hex 색상입니다 (#RRGGBB 형식).",
        de: "Ungültige Hex-Farbe (#RRGGBB verwenden).",
        fr: "Code Hex invalide (utilisez #RRGGBB).",
        es: "Color Hex no válido (usa #RRGGBB).",
        pt_br: "Cor Hex inválida (use #RRGGBB).",
        ru: "Неверный Hex-код (используйте #RRGGBB).",
    )
}

pub fn tr_theme_color_updated(target: &str, hex: &str) -> String {
    tr_fmt!(
        en: "{target} color set to {hex}",
        zh_tw: "已將「{target}」設為 {hex}",
        zh_cn: "已将“{target}”设为 {hex}",
        ja: "「{target}」を {hex} に設定しました",
        ko: "{target} 색상을 {hex}(으)로 설정했습니다",
        de: "{target}-Farbe auf {hex} gesetzt",
        fr: "Couleur de {target} définie sur {hex}",
        es: "Color de {target} establecido en {hex}",
        pt_br: "Cor de {target} definida como {hex}",
        ru: "Цвет «{target}» установлен: {hex}",
        target = target,
        hex = hex,
    )
}

pub fn tr_theme_color_cleared(target: &str) -> String {
    tr_fmt!(
        en: "Reset {target} color override",
        zh_tw: "已重設「{target}」的色彩覆寫",
        zh_cn: "已重置“{target}”的颜色覆盖",
        ja: "「{target}」の色上書きをリセットしました",
        ko: "{target} 색상 재정의를 초기화했습니다",
        de: "Farbüberschreibung für {target} zurückgesetzt",
        fr: "Couleur de {target} réinitialisée",
        es: "Color de {target} restablecido",
        pt_br: "Cor de {target} redefinida",
        ru: "Переопределение цвета «{target}» сброшено",
        target = target,
    )
}

pub fn tr_theme_pack_title() -> &'static str {
    tr_lang!(
        en: "Custom Theme Pack (.pvtheme / .zip)",
        zh_tw: "自訂主題打包模式（.pvtheme / .zip）",
        zh_cn: "自定义主题打包模式（.pvtheme / .zip）",
        ja: "カスタムテーマパック（.pvtheme / .zip）",
        ko: "사용자 정의 테마 팩 (.pvtheme / .zip)",
        de: "Benutzerdefiniertes Theme-Paket (.pvtheme / .zip)",
        fr: "Pack de thème personnalisé (.pvtheme / .zip)",
        es: "Paquete de tema personalizado (.pvtheme / .zip)",
        pt_br: "Pacote de tema personalizado (.pvtheme / .zip)",
        ru: "Пакет темы (.pvtheme / .zip)",
    )
}

pub fn tr_theme_pack_desc() -> &'static str {
    tr_lang!(
        en: "Bundle custom CSS variables, colors, and a local background image into a single portable .pvtheme archive.",
        zh_tw: "將自訂 CSS、色彩設定與本地背景圖片打包為單一可攜的 .pvtheme（ZIP）檔案，匯入即自動套用。",
        zh_cn: "将自定义 CSS、颜色设置与本地背景图片打包为单个可携的 .pvtheme（ZIP）文件，导入即自动应用。",
        ja: "カスタム CSS・色設定・ローカル背景画像を 1 つの .pvtheme（ZIP）にまとめて書き出し／読み込みできます。",
        ko: "사용자 CSS, 색상 설정, 로컬 배경 이미지를 하나의 .pvtheme (ZIP) 파일로 묶어 내보내거나 가져옵니다.",
        de: "Eigene CSS-Regeln, Farben und ein lokales Hintergrundbild in eine portable .pvtheme-Datei (ZIP) packen.",
        fr: "Regroupez CSS personnalisé, couleurs et image de fond locale dans une archive portable .pvtheme (ZIP).",
        es: "Empaqueta CSS personalizado, colores e imagen local en un archivo portable .pvtheme (ZIP).",
        pt_br: "Empacote CSS personalizado, cores e imagem de fundo local em um arquivo .pvtheme (ZIP).",
        ru: "Упакуйте CSS, цвета и локальное фоновое изображение в один переносимый архив .pvtheme (ZIP).",
    )
}

pub fn tr_theme_pack_export() -> &'static str {
    tr_lang!(
        en: "Export .pvtheme",
        zh_tw: "匯出 .pvtheme",
        zh_cn: "导出 .pvtheme",
        ja: ".pvtheme を書き出し",
        ko: ".pvtheme 내보내기",
        de: ".pvtheme exportieren",
        fr: "Exporter .pvtheme",
        es: "Exportar .pvtheme",
        pt_br: "Exportar .pvtheme",
        ru: "Экспорт .pvtheme",
    )
}

pub fn tr_theme_pack_import() -> &'static str {
    tr_lang!(
        en: "Import .pvtheme",
        zh_tw: "匯入 .pvtheme",
        zh_cn: "导入 .pvtheme",
        ja: ".pvtheme を読み込み",
        ko: ".pvtheme 가져오기",
        de: ".pvtheme importieren",
        fr: "Importer .pvtheme",
        es: "Importar .pvtheme",
        pt_br: "Importar .pvtheme",
        ru: "Импорт .pvtheme",
    )
}

pub fn tr_theme_pack_exported(name: &str) -> String {
    tr_fmt!(
        en: "Exported theme pack: {name}",
        zh_tw: "已匯出主題包：{name}",
        zh_cn: "已导出主题包：{name}",
        ja: "テーマパックを書き出しました: {name}",
        ko: "테마 팩 내보냄: {name}",
        de: "Theme-Paket exportiert: {name}",
        fr: "Pack exporté : {name}",
        es: "Paquete exportado: {name}",
        pt_br: "Pacote exportado: {name}",
        ru: "Пакет экспортирован: {name}",
        name = name,
    )
}

pub fn tr_theme_pack_imported(name: &str) -> String {
    tr_fmt!(
        en: "Imported & applied theme pack: {name}",
        zh_tw: "已匯入並套用主題包：{name}",
        zh_cn: "已导入并应用主题包：{name}",
        ja: "テーマパックを読み込んで適用しました: {name}",
        ko: "테마 팩을 가져와 적용함: {name}",
        de: "Theme-Paket importiert & angewendet: {name}",
        fr: "Pack importé et appliqué : {name}",
        es: "Paquete importado y aplicado: {name}",
        pt_br: "Pacote importado e aplicado: {name}",
        ru: "Пакет импортирован и применён: {name}",
        name = name,
    )
}

pub fn tr_theme_pack_none_found() -> &'static str {
    tr_lang!(
        en: "No .pvtheme or .pvtheme.zip found in themes folder.",
        zh_tw: "主題資料夾內找不到 .pvtheme 或 .pvtheme.zip 檔案。",
        zh_cn: "主题文件夹内找不到 .pvtheme 或 .pvtheme.zip 文件。",
        ja: "テーマフォルダ内に .pvtheme / .pvtheme.zip が見つかりません。",
        ko: "테마 폴더에 .pvtheme 또는 .pvtheme.zip 파일이 없습니다.",
        de: "Keine .pvtheme- oder .pvtheme.zip-Datei im Themen-Ordner gefunden.",
        fr: "Aucun fichier .pvtheme ou .pvtheme.zip trouvé dans le dossier des thèmes.",
        es: "No se encontró ningún archivo .pvtheme o .pvtheme.zip en la carpeta de temas.",
        pt_br: "Nenhum arquivo .pvtheme ou .pvtheme.zip encontrado na pasta de temas.",
        ru: "В папке тем не найдено файлов .pvtheme или .pvtheme.zip.",
    )
}

pub fn tr_theme_pack_new() -> &'static str {
    tr_lang!(
        en: "New / Open Custom Folder",
        zh_tw: "建立 / 開啟自訂資料夾",
        zh_cn: "新建 / 打开自定义文件夹",
        ja: "カスタムフォルダを作成／開く",
        ko: "사용자 폴더 만들기 / 열기",
        de: "Ordner erstellen / öffnen",
        fr: "Créer / ouvrir le dossier",
        es: "Crear / abrir carpeta",
        pt_br: "Criar / abrir pasta",
        ru: "Создать / открыть папку",
    )
}

pub fn tr_theme_pack_edit_css() -> &'static str {
    tr_lang!(
        en: "Edit theme.css",
        zh_tw: "編輯 theme.css",
        zh_cn: "编辑 theme.css",
        ja: "theme.css を編集",
        ko: "theme.css 편집",
        de: "theme.css bearbeiten",
        fr: "Modifier theme.css",
        es: "Editar theme.css",
        pt_br: "Editar theme.css",
        ru: "Изменить theme.css",
    )
}

pub fn tr_theme_pack_build() -> &'static str {
    tr_lang!(
        en: "Pack & Apply .pvtheme",
        zh_tw: "打包並套用 .pvtheme",
        zh_cn: "打包并应用 .pvtheme",
        ja: ".pvtheme にパックして適用",
        ko: ".pvtheme 패키징 및 적용",
        de: ".pvtheme packen & anwenden",
        fr: "Empaqueter et appliquer .pvtheme",
        es: "Empaquetar y aplicar .pvtheme",
        pt_br: "Empacotar e aplicar .pvtheme",
        ru: "Упаковать и применить .pvtheme",
    )
}

pub fn tr_theme_pack_workspace_ready(path: &str) -> String {
    tr_fmt!(
        en: "Custom theme workspace ready: {path}",
        zh_tw: "自訂主題工作區已就緒：{path}",
        zh_cn: "自定义主题工作区已就绪：{path}",
        ja: "カスタムテーマ作業フォルダの準備ができました: {path}",
        ko: "사용자 테마 작업 폴더 준비 완료: {path}",
        de: "Theme-Arbeitsordner bereit: {path}",
        fr: "Dossier de thème prêt : {path}",
        es: "Espacio de trabajo listo: {path}",
        pt_br: "Pasta de tema pronta: {path}",
        ru: "Рабочая папка темы готова: {path}",
        path = path,
    )
}

pub fn tr_theme_pack_built(name: &str, count: usize) -> String {
    tr_fmt!(
        en: "Packed & applied {name} ({count} assets)",
        zh_tw: "已打包並套用 {name}（含 {count} 個圖片資源）",
        zh_cn: "已打包并应用 {name}（含 {count} 个图片资源）",
        ja: "{name} をパックして適用しました（画像 {count} 件）",
        ko: "{name} 패키징 및 적용 완료 (리소스 {count}개)",
        de: "{name} gepackt & angewendet ({count} Assets)",
        fr: "{name} empaqueté et appliqué ({count} ressources)",
        es: "{name} empaquetado y aplicado ({count} recursos)",
        pt_br: "{name} empacotado e aplicado ({count} arquivos)",
        ru: "{name} упакован и применён (файлов: {count})",
        name = name,
        count = count,
    )
}

pub fn tr_theme_subtab_base() -> &'static str {
    tr_lang!(
        en: "Themes",
        zh_tw: "主題",
        zh_cn: "主题",
        ja: "テーマ",
        ko: "테마",
        de: "Themen",
        fr: "Thèmes",
        es: "Temas",
        pt_br: "Temas",
        ru: "Темы",
    )
}

pub fn tr_theme_subtab_colors() -> &'static str {
    tr_lang!(
        en: "Colors",
        zh_tw: "自訂色彩",
        zh_cn: "自定义颜色",
        ja: "カラー",
        ko: "색상",
        de: "Farben",
        fr: "Couleurs",
        es: "Colores",
        pt_br: "Cores",
        ru: "Цвета",
    )
}

pub fn tr_theme_subtab_studio() -> &'static str {
    tr_lang!(
        en: "Custom Theme",
        zh_tw: "自訂主題",
        zh_cn: "自定义主题",
        ja: "カスタムテーマ",
        ko: "사용자 지정 테마",
        de: "Eigenes Theme",
        fr: "Thème personnalisé",
        es: "Tema personalizado",
        pt_br: "Tema personalizado",
        ru: "Своя тема",
    )
}

pub fn tr_theme_subtab_quickcss() -> &'static str {
    tr_lang!(
        en: "QuickCSS (Beta)",
        zh_tw: "QuickCSS (Beta)",
        zh_cn: "QuickCSS (Beta)",
        ja: "QuickCSS (Beta)",
        ko: "QuickCSS (Beta)",
        de: "QuickCSS (Beta)",
        fr: "QuickCSS (Beta)",
        es: "QuickCSS (Beta)",
        pt_br: "QuickCSS (Beta)",
        ru: "QuickCSS (Beta)",
    )
}

pub fn tr_studio_preview_title() -> &'static str {
    tr_lang!(
        en: "Live Mini Preview",
        zh_tw: "即時縮圖預覽",
        zh_cn: "实时缩略图预览",
        ja: "ライブミニプレビュー",
        ko: "실시간 미니 미리보기",
        de: "Live-Mini-Vorschau",
        fr: "Aperçu en direct",
        es: "Vista previa en vivo",
        pt_br: "Prévia ao vivo",
        ru: "Предпросмотр",
    )
}

pub fn tr_studio_controls_title() -> &'static str {
    tr_lang!(
        en: "Visual Layout & Surface Editor",
        zh_tw: "視覺化版面與外觀編輯",
        zh_cn: "可视化布局与外观编辑",
        ja: "ビジュアルレイアウト・外観編集",
        ko: "시각적 레이아웃 및 외관 편집",
        de: "Visueller Layout- & Oberflächen-Editor",
        fr: "Éditeur visuel de mise en page",
        es: "Editor visual de diseño y superficie",
        pt_br: "Editor visual de layout e superfície",
        ru: "Визуальный редактор макета",
    )
}

pub fn tr_studio_controls_desc() -> &'static str {
    tr_lang!(
        en: "Adjust backdrop blur, window framing, and layer opacity directly without writing CSS.",
        zh_tw: "直接調整背景模糊、視窗邊距圓角與各層透明度，不需手動編寫 CSS 即可預覽與打包。",
        zh_cn: "直接调整背景模糊、窗口边距圆角与各层透明度，无需手动编写 CSS 即可预览与打包。",
        ja: "CSS を手書きせずに、ぼかし・余白・角丸・各レイヤーの透明度を直接調整できます。",
        ko: "CSS를 직접 작성하지 않고 블러, 여백, 모서리, 레이어 투명도를 바로 조정합니다.",
        de: "Hintergrundunschärfe, Rahmenabstand und Ebenen-Deckkraft direkt ohne CSS anpassen.",
        fr: "Ajustez le flou, les marges, les arrondis et l'opacité des couches sans écrire de CSS.",
        es: "Ajusta el desenfoque, margen, redondeo y opacidad de cada capa sin escribir CSS.",
        pt_br: "Ajuste desfoque, margem, cantos e opacidade de cada camada sem escrever CSS.",
        ru: "Настраивайте размытие, отступы, скругления и прозрачность слоёв без написания CSS.",
    )
}

pub fn tr_studio_param(idx: usize) -> &'static str {
    match idx {
        0 => tr_lang!(
            en: "Wallpaper Blur (px)",
            zh_tw: "背景模糊強度 (px)",
            zh_cn: "背景模糊强度 (px)",
            ja: "背景ぼかし強度 (px)",
            ko: "배경 블러 강도 (px)",
            de: "Hintergrund-Unschärfe (px)",
            fr: "Flou de l'image (px)",
            es: "Desenfoque fondo (px)",
            pt_br: "Desfoque do fundo (px)",
            ru: "Размытие фона (px)",
        ),
        1 => tr_lang!(
            en: "Window Inner Margin (px)",
            zh_tw: "視窗內縮邊距 (px)",
            zh_cn: "窗口内缩边距 (px)",
            ja: "内側余白 (px)",
            ko: "창 안쪽 여백 (px)",
            de: "Innenabstand (px)",
            fr: "Marge intérieure (px)",
            es: "Margen interior (px)",
            pt_br: "Margem interna (px)",
            ru: "Внутренний отступ (px)",
        ),
        2 => tr_lang!(
            en: "Window Corner Radius (px)",
            zh_tw: "視窗內容圓角 (px)",
            zh_cn: "窗口内容圆角 (px)",
            ja: "コンテンツ角丸 (px)",
            ko: "창 모서리 둥글기 (px)",
            de: "Eckenradius (px)",
            fr: "Rayon des coins (px)",
            es: "Radio de esquinas (px)",
            pt_br: "Raio dos cantos (px)",
            ru: "Скругление углов (px)",
        ),
        3 => tr_lang!(
            en: "Server Rail Opacity (%)",
            zh_tw: "伺服器欄不透明度 (%)",
            zh_cn: "服务器栏不透明度 (%)",
            ja: "サーバー欄の不透明度 (%)",
            ko: "서버 목록 불투명도 (%)",
            de: "Serverleiste Deckkraft (%)",
            fr: "Opacité barre serveurs (%)",
            es: "Opacidad servidores (%)",
            pt_br: "Opacidade servidores (%)",
            ru: "Непрозрачность серверов (%)",
        ),
        4 => tr_lang!(
            en: "Channel List Opacity (%)",
            zh_tw: "頻道／私訊欄不透明度 (%)",
            zh_cn: "频道／私信栏不透明度 (%)",
            ja: "チャンネル欄不透明度 (%)",
            ko: "채널 목록 불투명도 (%)",
            de: "Kanalleiste Deckkraft (%)",
            fr: "Opacité canaux (%)",
            es: "Opacidad canales (%)",
            pt_br: "Opacidade canais (%)",
            ru: "Непрозрачность каналов (%)",
        ),
        5 => tr_lang!(
            en: "Main Chat Opacity (%)",
            zh_tw: "主聊天區不透明度 (%)",
            zh_cn: "主聊天区不透明度 (%)",
            ja: "チャット欄不透明度 (%)",
            ko: "채팅 영역 불투명도 (%)",
            de: "Chatbereich Deckkraft (%)",
            fr: "Opacité zone chat (%)",
            es: "Opacidad del chat (%)",
            pt_br: "Opacidade do chat (%)",
            ru: "Непрозрачность чата (%)",
        ),
        6 => tr_lang!(
            en: "Home Activity Opacity (%)",
            zh_tw: "右側動態牆不透明度 (%)",
            zh_cn: "右侧动态墙不透明度 (%)",
            ja: "右アクティビティ不透明度 (%)",
            ko: "오른쪽 활동 불투명도 (%)",
            de: "Rechte Leiste Deckkraft (%)",
            fr: "Opacité panneau droit (%)",
            es: "Opacidad panel derecho (%)",
            pt_br: "Opacidade painel direito (%)",
            ru: "Непрозрачность правой панели (%)",
        ),
        7 => tr_lang!(
            en: "Modal & Menu Opacity (%)",
            zh_tw: "彈窗與選單不透明度 (%)",
            zh_cn: "弹窗与菜单不透明度 (%)",
            ja: "モーダル不透明度 (%)",
            ko: "팝업/메뉴 불투명도 (%)",
            de: "Modal-Deckkraft (%)",
            fr: "Opacité modales/menus (%)",
            es: "Opacidad modales/menús (%)",
            pt_br: "Opacidade modais/menus (%)",
            ru: "Непрозрачность окон и меню (%)",
        ),
        8 => tr_lang!(
            en: "Background Brightness (%)",
            zh_tw: "背景亮度 (%)",
            zh_cn: "背景亮度 (%)",
            ja: "背景の明るさ (%)",
            ko: "배경 밝기 (%)",
            de: "Hintergrundhelligkeit (%)",
            fr: "Luminosité du fond (%)",
            es: "Brillo del fondo (%)",
            pt_br: "Brilho do fundo (%)",
            ru: "Яркость фона (%)",
        ),
        9 => tr_lang!(
            en: "Tint Mix Strength (%)",
            zh_tw: "染色混合強度 (%)",
            zh_cn: "染色混合强度 (%)",
            ja: "色合い混合 (%)",
            ko: "색상 틴트 혼합 (%)",
            de: "Farbtönung (%)",
            fr: "Intensité de teinte (%)",
            es: "Intensidad de tinte (%)",
            pt_br: "Intensidade da cor (%)",
            ru: "Сила оттенка (%)",
        ),
        10 => tr_lang!(
            en: "Message Hover Opacity (%)",
            zh_tw: "訊息懸停底色不透明度 (%)",
            zh_cn: "消息悬停底色不透明度 (%)",
            ja: "メッセージホバー (%)",
            ko: "메시지 호버 불투명도 (%)",
            de: "Nachricht-Hover (%)",
            fr: "Opacité survol message (%)",
            es: "Opacidad hover mensaje (%)",
            pt_br: "Opacidade hover mensagem (%)",
            ru: "Фон при наведении (%)",
        ),
        11 => tr_lang!(
            en: "Input Box Opacity (%)",
            zh_tw: "輸入框不透明度 (%)",
            zh_cn: "输入框不透明度 (%)",
            ja: "入力欄の不透明度 (%)",
            ko: "입력창 불투명도 (%)",
            de: "Eingabefeld-Deckkraft (%)",
            fr: "Opacité saisie (%)",
            es: "Opacidad entrada (%)",
            pt_br: "Opacidade campo texto (%)",
            ru: "Непрозрачность ввода (%)",
        ),
        12 => tr_lang!(
            en: "User Bar Opacity (%)",
            zh_tw: "左下帳號列不透明度 (%)",
            zh_cn: "左下账号栏不透明度 (%)",
            ja: "左下ユーザー欄不透明度 (%)",
            ko: "좌하단 계정 바 불투명도 (%)",
            de: "Benutzerleiste Deckkraft (%)",
            fr: "Opacité barre utilisateur (%)",
            es: "Opacidad barra usuario (%)",
            pt_br: "Opacidade barra usuário (%)",
            ru: "Непрозрачность профиля (%)",
        ),
        13 => tr_lang!(
            en: "Border Line Opacity (%)",
            zh_tw: "外框線不透明度 (%)",
            zh_cn: "外框线不透明度 (%)",
            ja: "枠線の不透明度 (%)",
            ko: "테두리 선 불투명도 (%)",
            de: "Rahmen-Deckkraft (%)",
            fr: "Opacité bordures (%)",
            es: "Opacidad bordes (%)",
            pt_br: "Opacidade das bordas (%)",
            ru: "Непрозрачность границ (%)",
        ),
        14 => tr_lang!(
            en: "Message Spacing (px)",
            zh_tw: "訊息間距 (px)",
            zh_cn: "消息间距 (px)",
            ja: "メッセージ間隔 (px)",
            ko: "메시지 간격 (px)",
            de: "Nachrichtenabstand (px)",
            fr: "Espacement messages (px)",
            es: "Espaciado mensajes (px)",
            pt_br: "Espaçamento mensagens (px)",
            ru: "Интервал сообщений (px)",
        ),
        15 => tr_lang!(
            en: "Avatar Roundness (%)",
            zh_tw: "頭像圓角比例 (%)",
            zh_cn: "头像圆角比例 (%)",
            ja: "アバター角丸 (%)",
            ko: "아바타 둥글기 (%)",
            de: "Avatar-Rundung (%)",
            fr: "Arrondi avatar (%)",
            es: "Redondeo avatar (%)",
            pt_br: "Arredondamento avatar (%)",
            ru: "Скругление аватара (%)",
        ),
        16 => tr_lang!(
            en: "Card & Embed Opacity (%)",
            zh_tw: "卡片與嵌入不透明度 (%)",
            zh_cn: "卡片与嵌入不透明度 (%)",
            ja: "カード不透明度 (%)",
            ko: "카드/임베드 불투명도 (%)",
            de: "Karten-Deckkraft (%)",
            fr: "Opacité des cartes (%)",
            es: "Opacidad de tarjetas (%)",
            pt_br: "Opacidade dos cartões (%)",
            ru: "Непрозрачность карточек (%)",
        ),
        17 => tr_lang!(
            en: "Top Header Opacity (%)",
            zh_tw: "頂部標題列不透明度 (%)",
            zh_cn: "顶部标题栏不透明度 (%)",
            ja: "ヘッダー不透明度 (%)",
            ko: "상단 헤더 불투명도 (%)",
            de: "Kopfzeilen-Deckkraft (%)",
            fr: "Opacité en-tête (%)",
            es: "Opacidad encabezado (%)",
            pt_br: "Opacidade cabeçalho (%)",
            ru: "Непрозрачность шапки (%)",
        ),
        18 => tr_lang!(
            en: "Hover Highlight Opacity (%)",
            zh_tw: "項目懸停反白不透明度 (%)",
            zh_cn: "项目悬停反白不透明度 (%)",
            ja: "ホバー反白不透明度 (%)",
            ko: "호버 강조 불투명도 (%)",
            de: "Hover-Deckkraft (%)",
            fr: "Opacité survol (%)",
            es: "Opacidad resaltado (%)",
            pt_br: "Opacidade realce (%)",
            ru: "Подсветка наведения (%)",
        ),
        19 => tr_lang!(
            en: "Background Contrast (%)",
            zh_tw: "背景對比度 (%)",
            zh_cn: "背景对比度 (%)",
            ja: "背景コントラスト (%)",
            ko: "배경 대비 (%)",
            de: "Hintergrundkontrast (%)",
            fr: "Contraste du fond (%)",
            es: "Contraste del fondo (%)",
            pt_br: "Contraste do fundo (%)",
            ru: "Контраст фона (%)",
        ),
        20 => tr_lang!(
            en: "Background Saturation (%)",
            zh_tw: "背景飽和度 (%)",
            zh_cn: "背景饱和度 (%)",
            ja: "背景の彩度 (%)",
            ko: "배경 채도 (%)",
            de: "Hintergrundsättigung (%)",
            fr: "Saturation du fond (%)",
            es: "Saturación del fondo (%)",
            pt_br: "Saturação do fundo (%)",
            ru: "Насыщенность фона (%)",
        ),
        _ => tr_lang!(
            en: "Divider Line Opacity (%)",
            zh_tw: "分隔線不透明度 (%)",
            zh_cn: "分隔线不透明度 (%)",
            ja: "区切り線不透明度 (%)",
            ko: "구분선 불투명도 (%)",
            de: "Trennlinien-Deckkraft (%)",
            fr: "Opacité séparateurs (%)",
            es: "Opacidad separadores (%)",
            pt_br: "Opacidade divisores (%)",
            ru: "Непрозрачность разделителей (%)",
        ),
    }
}

pub fn tr_studio_blur_mode_label() -> &'static str {
    tr_lang!(
        en: "Blur Effect Style",
        zh_tw: "模糊效果樣式",
        zh_cn: "模糊效果样式",
        ja: "ぼかしエフェクト",
        ko: "블러 효과 스타일",
        de: "Weichzeichner-Stil",
        fr: "Style de flou",
        es: "Estilo de desenfoque",
        pt_br: "Estilo de desfoque",
        ru: "Стиль размытия",
    )
}

pub fn tr_studio_blur_mode_opt(mode: u8) -> &'static str {
    match mode {
        1 => tr_lang!(
            en: "Frosted Acrylic",
            zh_tw: "壓克力霧面",
            zh_cn: "亚克力雾面",
            ja: "アクリル",
            ko: "아크릴 블러",
            de: "Acryl",
            fr: "Acrylique",
            es: "Acrílico",
            pt_br: "Acrílico",
            ru: "Акрил",
        ),
        2 => tr_lang!(
            en: "Soft Bloom",
            zh_tw: "柔光暈染",
            zh_cn: "柔光晕染",
            ja: "ソフトブルーム",
            ko: "소프트 블룸",
            de: "Weicher Schein",
            fr: "Éclat doux",
            es: "Resplandor suave",
            pt_br: "Brilho suave",
            ru: "Мягкое свечение",
        ),
        3 => tr_lang!(
            en: "Off (Crisp)",
            zh_tw: "關閉 (原畫質)",
            zh_cn: "关闭 (原画质)",
            ja: "オフ (鮮明)",
            ko: "끄기 (선명)",
            de: "Aus (Scharf)",
            fr: "Désactivé",
            es: "Desactivado",
            pt_br: "Desligado",
            ru: "Выкл (Четко)",
        ),
        _ => tr_lang!(
            en: "Gaussian",
            zh_tw: "高斯模糊",
            zh_cn: "高斯模糊",
            ja: "ガウスぼかし",
            ko: "가우시안",
            de: "Gaußsch",
            fr: "Gaussien",
            es: "Gaussiano",
            pt_br: "Gaussiano",
            ru: "Гаусс",
        ),
    }
}

pub fn tr_studio_presets_label() -> &'static str {
    tr_lang!(
        en: "Quick Style Presets",
        zh_tw: "快速風格範本",
        zh_cn: "快速风格模板",
        ja: "クイックプリセット",
        ko: "빠른 스타일 프리셋",
        de: "Schnellvorlagen",
        fr: "Préréglages rapides",
        es: "Ajustes preestablecidos",
        pt_br: "Predefinições rápidas",
        ru: "Быстрые шаблоны",
    )
}

pub fn tr_studio_preset_name(idx: usize) -> &'static str {
    match idx {
        0 => "FrostedGlass",
        1 => "ClearVision",
        2 => "Midnight Glass",
        3 => "Soft Minimal",
        4 => "Cyber Neon",
        5 => "Sakura Mist",
        6 => "Oceanic Deep",
        _ => "Amber Dusk",
    }
}

pub fn tr_studio_media_title() -> &'static str {
    tr_lang!(
        en: "Backdrop Media (Image / Video)",
        zh_tw: "背景媒體（圖片 / 影片）",
        zh_cn: "背景媒体（图片 / 视频）",
        ja: "背景メディア（画像 / 動画）",
        ko: "배경 미디어 (이미지 / 동영상)",
        de: "Hintergrundmedien (Bild / Video)",
        fr: "Média d'arrière-plan (Image / Vidéo)",
        es: "Multimedia de fondo (Imagen / Video)",
        pt_br: "Mídia de fundo (Imagem / Vídeo)",
        ru: "Фоновое медиа (Фото / Видео)",
    )
}

pub fn tr_studio_media_desc() -> &'static str {
    tr_lang!(
        en: "Upload a background image or video directly in the UI, or configure loop and visual effects.",
        zh_tw: "直接於介面內上傳背景圖片或影片，並調整重複回放、速度與特效。",
        zh_cn: "直接在界面内上传背景图片或视频，并调整循环回放、速度与特效。",
        ja: "UI内から直接背景画像・動画をアップロードし、ループやエフェクトを設定できます。",
        ko: "UI에서 직접 배경 이미지나 동영상을 업로드하고 반복 재생 및 효과를 설정합니다.",
        de: "Bild oder Video direkt in der UI hochladen und Schleife/Effekte steuern.",
        fr: "Importez une image ou vidéo directement ici et réglez boucle et effets.",
        es: "Sube una imagen o video aquí y configura bucle y efectos.",
        pt_br: "Envie imagem ou vídeo direto na UI e ajuste repetição e efeitos.",
        ru: "Загрузите фото или видео прямо в интерфейсе и настройте повтор и эффекты.",
    )
}

pub fn tr_studio_upload_media() -> &'static str {
    tr_lang!(
        en: "Upload Image / Video",
        zh_tw: "直接上傳圖片 / 影片",
        zh_cn: "直接上传图片 / 视频",
        ja: "画像 / 動画をアップロード",
        ko: "이미지 / 동영상 업로드",
        de: "Bild / Video hochladen",
        fr: "Importer image / vidéo",
        es: "Subir imagen / video",
        pt_br: "Enviar imagem / vídeo",
        ru: "Загрузить фото / видео",
    )
}

pub fn tr_studio_clear_media() -> &'static str {
    tr_lang!(
        en: "Remove Media",
        zh_tw: "移除背景媒體",
        zh_cn: "移除背景媒体",
        ja: "メディアを削除",
        ko: "미디어 제거",
        de: "Medien entfernen",
        fr: "Supprimer le média",
        es: "Quitar multimedia",
        pt_br: "Remover mídia",
        ru: "Удалить медиа",
    )
}

pub fn tr_studio_media_none() -> &'static str {
    tr_lang!(
        en: "No background image or video selected yet.",
        zh_tw: "尚未選擇背景圖片或影片。",
        zh_cn: "尚未选择背景图片或视频。",
        ja: "背景画像・動画はまだ選択されていません。",
        ko: "배경 이미지나 동영상이 선택되지 않았습니다.",
        de: "Noch kein Hintergrundbild oder Video ausgewählt.",
        fr: "Aucune image ou vidéo sélectionnée.",
        es: "Aún no se seleccionó imagen ni video.",
        pt_br: "Nenhuma imagem ou vídeo selecionado.",
        ru: "Фоновое изображение или видео не выбрано.",
    )
}

pub fn tr_studio_media_uploaded(name: &str) -> String {
    tr_lang!(
        en: format!("Uploaded background media: {name}"),
        zh_tw: format!("已上傳背景媒體：{name}"),
        zh_cn: format!("已上传背景媒体：{name}"),
        ja: format!("背景メディアをアップロードしました: {name}"),
        ko: format!("배경 미디어 업로드됨: {name}"),
        de: format!("Hintergrundmedium hochgeladen: {name}"),
        fr: format!("Média importé : {name}"),
        es: format!("Multimedia subido: {name}"),
        pt_br: format!("Mídia enviada: {name}"),
        ru: format!("Медиа загружено: {name}"),
    )
}

pub fn tr_studio_video_effects_label() -> &'static str {
    tr_lang!(
        en: "Video Playback & Effects",
        zh_tw: "影片播放與特效",
        zh_cn: "视频播放与特效",
        ja: "動画再生・エフェクト",
        ko: "동영상 재생 및 효과",
        de: "Videowiedergabe & Effekte",
        fr: "Lecture vidéo et effets",
        es: "Reproducción y efectos de video",
        pt_br: "Reprodução e efeitos de vídeo",
        ru: "Воспроизведение и эффекты видео",
    )
}

pub fn tr_studio_video_pause() -> &'static str {
    tr_lang!(
        en: "Pause",
        zh_tw: "暫停",
        zh_cn: "暂停",
        ja: "一時停止",
        ko: "일시정지",
        de: "Pause",
        fr: "Pause",
        es: "Pausar",
        pt_br: "Pausar",
        ru: "Пауза",
    )
}

pub fn tr_studio_video_play() -> &'static str {
    tr_lang!(
        en: "Play",
        zh_tw: "播放",
        zh_cn: "播放",
        ja: "再生",
        ko: "재생",
        de: "Abspielen",
        fr: "Lire",
        es: "Reproducir",
        pt_br: "Reproduzir",
        ru: "Играть",
    )
}

pub fn tr_studio_video_loop(mode: u8) -> &'static str {
    match mode {
        1 => tr_lang!(
            en: "Bounce",
            zh_tw: "往返循環",
            zh_cn: "往返循环",
            ja: "往復ループ",
            ko: "왕복 반복",
            de: "Ping-Pong",
            fr: "Aller-retour",
            es: "Rebote",
            pt_br: "Vai e volta",
            ru: "Маятник",
        ),
        2 => tr_lang!(
            en: "Play Once",
            zh_tw: "單次播放",
            zh_cn: "单次播放",
            ja: "1回再生",
            ko: "1회 재생",
            de: "Einmalig",
            fr: "Une fois",
            es: "Una vez",
            pt_br: "Uma vez",
            ru: "Один раз",
        ),
        _ => tr_lang!(
            en: "Repeat Loop",
            zh_tw: "重複循環",
            zh_cn: "重复循环",
            ja: "リピート",
            ko: "반복 재생",
            de: "Wiederholen",
            fr: "Boucle",
            es: "Repetir",
            pt_br: "Repetir",
            ru: "Повтор",
        ),
    }
}

pub fn tr_studio_video_seek_back_10s() -> &'static str {
    tr_lang!(
        en: "-10s",
        zh_tw: "-10秒",
        zh_cn: "-10秒",
        ja: "-10秒",
        ko: "-10초",
        de: "-10s",
        fr: "-10s",
        es: "-10s",
        pt_br: "-10s",
        ru: "-10с",
    )
}

pub fn tr_studio_video_seek_fwd_10s() -> &'static str {
    tr_lang!(
        en: "+10s",
        zh_tw: "+10秒",
        zh_cn: "+10秒",
        ja: "+10秒",
        ko: "+10초",
        de: "+10s",
        fr: "+10s",
        es: "+10s",
        pt_br: "+10s",
        ru: "+10с",
    )
}

pub fn tr_studio_video_timeline() -> &'static str {
    tr_lang!(
        en: "Timeline",
        zh_tw: "時間軸",
        zh_cn: "时间轴",
        ja: "タイムライン",
        ko: "타임라인",
        de: "Zeitleiste",
        fr: "Chronologie",
        es: "Línea de tiempo",
        pt_br: "Linha do tempo",
        ru: "Шкала времени",
    )
}

pub fn tr_studio_video_speed() -> &'static str {
    tr_lang!(
        en: "Speed",
        zh_tw: "播放速度",
        zh_cn: "播放速度",
        ja: "速度",
        ko: "속도",
        de: "Tempo",
        fr: "Vitesse",
        es: "Velocidad",
        pt_br: "Velocidade",
        ru: "Скорость",
    )
}

pub fn tr_studio_video_mirror() -> &'static str {
    tr_lang!(
        en: "Mirror",
        zh_tw: "水平鏡像",
        zh_cn: "水平镜像",
        ja: "左右反転",
        ko: "좌우 반전",
        de: "Spiegeln",
        fr: "Miroir",
        es: "Espejo",
        pt_br: "Espelhar",
        ru: "Зеркало",
    )
}

pub fn tr_studio_video_grayscale() -> &'static str {
    tr_lang!(
        en: "B&W Filter",
        zh_tw: "黑白濾鏡",
        zh_cn: "黑白滤镜",
        ja: "モノクロ",
        ko: "흑백 필터",
        de: "Schwarzweiß",
        fr: "Noir & Blanc",
        es: "Blanco y negro",
        pt_br: "Preto e branco",
        ru: "Ч/Б фильтр",
    )
}

pub fn tr_studio_video_vignette() -> &'static str {
    tr_lang!(
        en: "Vignette",
        zh_tw: "暗角暈影",
        zh_cn: "暗角晕影",
        ja: "ビネット",
        ko: "비네트",
        de: "Vignette",
        fr: "Vignette",
        es: "Viñeta",
        pt_br: "Vinheta",
        ru: "Виньетка",
    )
}

pub fn tr_studio_video_fps_label() -> &'static str {
    tr_lang!(
        en: "FPS Limit",
        zh_tw: "幀率上限",
        zh_cn: "帧率上限",
        ja: "FPS 上限",
        ko: "FPS 제한",
        de: "FPS-Limit",
        fr: "Limite FPS",
        es: "Límite FPS",
        pt_br: "Limite FPS",
        ru: "Лимит FPS",
    )
}

pub fn tr_studio_video_fps_auto() -> &'static str {
    tr_lang!(
        en: "Follow Video",
        zh_tw: "跟隨影片",
        zh_cn: "跟随视频",
        ja: "動画に追従",
        ko: "영상 따라감",
        de: "Original",
        fr: "Source",
        es: "Original",
        pt_br: "Original",
        ru: "Как в видео",
    )
}

pub fn tr_studio_video_quality_label() -> &'static str {
    tr_lang!(
        en: "Decode Quality",
        zh_tw: "解碼畫質",
        zh_cn: "解码画质",
        ja: "デコード画質",
        ko: "디코딩 화질",
        de: "Qualität",
        fr: "Qualité",
        es: "Calidad",
        pt_br: "Qualidade",
        ru: "Качество",
    )
}

pub fn tr_studio_video_quality(q: u8) -> &'static str {
    match q {
        0 => tr_lang!(
            en: "Low (270p)",
            zh_tw: "低 (270p)",
            zh_cn: "低 (270p)",
            ja: "低 (270p)",
            ko: "낮음 (270p)",
            de: "Niedrig (270p)",
            fr: "Basse (270p)",
            es: "Baja (270p)",
            pt_br: "Baixa (270p)",
            ru: "Низк. (270p)",
        ),
        2 => tr_lang!(
            en: "High (540p)",
            zh_tw: "高 (540p)",
            zh_cn: "高 (540p)",
            ja: "高 (540p)",
            ko: "높음 (540p)",
            de: "Hoch (540p)",
            fr: "Haute (540p)",
            es: "Alta (540p)",
            pt_br: "Alta (540p)",
            ru: "Выс. (540p)",
        ),
        3 => tr_lang!(
            en: "HD (720p)",
            zh_tw: "HD (720p)",
            zh_cn: "HD (720p)",
            ja: "HD (720p)",
            ko: "HD (720p)",
            de: "HD (720p)",
            fr: "HD (720p)",
            es: "HD (720p)",
            pt_br: "HD (720p)",
            ru: "HD (720p)",
        ),
        4 => tr_lang!(
            en: "FHD (1080p)",
            zh_tw: "FHD (1080p)",
            zh_cn: "FHD (1080p)",
            ja: "FHD (1080p)",
            ko: "FHD (1080p)",
            de: "FHD (1080p)",
            fr: "FHD (1080p)",
            es: "FHD (1080p)",
            pt_br: "FHD (1080p)",
            ru: "FHD (1080p)",
        ),
        5 => tr_lang!(
            en: "2K (1440p)",
            zh_tw: "2K (1440p)",
            zh_cn: "2K (1440p)",
            ja: "2K (1440p)",
            ko: "2K (1440p)",
            de: "2K (1440p)",
            fr: "2K (1440p)",
            es: "2K (1440p)",
            pt_br: "2K (1440p)",
            ru: "2K (1440p)",
        ),
        6 => tr_lang!(
            en: "4K (2160p)",
            zh_tw: "4K (2160p)",
            zh_cn: "4K (2160p)",
            ja: "4K (2160p)",
            ko: "4K (2160p)",
            de: "4K (2160p)",
            fr: "4K (2160p)",
            es: "4K (2160p)",
            pt_br: "4K (2160p)",
            ru: "4K (2160p)",
        ),
        _ => tr_lang!(
            en: "Medium (360p)",
            zh_tw: "中 (360p)",
            zh_cn: "中 (360p)",
            ja: "中 (360p)",
            ko: "보통 (360p)",
            de: "Mittel (360p)",
            fr: "Moyenne (360p)",
            es: "Media (360p)",
            pt_br: "Média (360p)",
            ru: "Средн. (360p)",
        ),
    }
}

pub fn tr_studio_video_high_perf_title() -> &'static str {
    tr_lang!(
        en: "High Performance Mode Warning",
        zh_tw: "高負載影片設定警告",
        zh_cn: "高负载视频设置警告",
        ja: "高負荷動画設定の警告",
        ko: "고부하 영상 설정 경고",
        de: "Warnung: Hohe Leistung",
        fr: "Avertissement performance",
        es: "Advertencia de rendimiento",
        pt_br: "Aviso de desempenho",
        ru: "Предупреждение о нагрузке",
    )
}

pub fn tr_studio_video_high_perf_body(is_fps: bool, label: &str) -> String {
    if is_fps {
        tr_lang!(
            en: "Setting FPS above 60 ({label} FPS) may significantly increase CPU, GPU, and power usage, and cause Discord UI stutter or high VRAM usage.\n\nDo you want to apply {label} FPS?",
            zh_tw: "將幀率設為高於 60（{label} FPS）可能會大幅增加 CPU、GPU 與耗電量，並可能造成 Discord 介面卡頓或高顯示記憶體佔用。\n\n確定要套用 {label} FPS 嗎？",
            zh_cn: "将帧率设为高于 60（{label} FPS）可能会大幅增加 CPU、GPU 和耗电量，并可能导致 Discord 界面卡顿或高显存占用。\n\n确定要应用 {label} FPS 吗？",
            ja: "FPS を 60 以上（{label} FPS）に設定すると、CPU・GPU・消費電力が大幅に増加し、UI のカクつきや VRAM 使用量増加を招く可能性があります。\n\n{label} FPS を適用しますか？",
            ko: "FPS를 60 초과({label} FPS)로 설정하면 CPU, GPU 및 전력 사용량이 크게 증가하고 UI 끊김이나 VRAM 사용량이 높아질 수 있습니다.\n\n{label} FPS를 적용하시겠습니까?",
            de: "Über 60 FPS ({label} FPS) kann CPU-, GPU- und Stromverbrauch stark erhöhen und Ruckler verursachen.\n\n{label} FPS anwenden?",
            fr: "Dépasser 60 FPS ({label} FPS) peut augmenter fortement l'utilisation CPU/GPU et provoquer des ralentissements.\n\nAppliquer {label} FPS ?",
            es: "Superar 60 FPS ({label} FPS) puede aumentar mucho el uso de CPU/GPU y provocar tirones.\n\n¿Aplicar {label} FPS?",
            pt_br: "Acima de 60 FPS ({label} FPS) pode aumentar bastante o uso de CPU/GPU e causar travamentos.\n\nAplicar {label} FPS?",
            ru: "Значение выше 60 FPS ({label} FPS) может сильно повысить нагрузку на CPU/GPU и вызвать подтормаживания.\n\nПрименить {label} FPS?",
        )
        .replace("{label}", label)
    } else {
        tr_lang!(
            en: "Setting decode quality above 1080p ({label}) may allocate large GPU/RAM buffers and significantly increase CPU/GPU usage.\n\nDo you want to apply {label}?",
            zh_tw: "將解碼畫質設為高於 1080p（{label}）可能會佔用大量 GPU 貼圖與記憶體，並大幅增加 CPU／GPU 負載。\n\n確定要套用 {label} 嗎？",
            zh_cn: "将解码画质设为高于 1080p（{label}）可能会占用大量 GPU 纹理和内存，并大幅增加 CPU/GPU 负载。\n\n确定要应用 {label} 吗？",
            ja: "デコード画質を 1080p 以上（{label}）に設定すると、大量の GPU テクスチャとメモリを消費し、負荷が大幅に増加する可能性があります。\n\n{label} を適用しますか？",
            ko: "디코딩 화질을 1080p 초과({label})로 설정하면 대량의 GPU 텍스처와 메모리를 사용하여 부하가 크게 증가할 수 있습니다.\n\n{label}을(를) 적용하시겠습니까?",
            de: "Eine Auflösung über 1080p ({label}) benötigt viel GPU-/RAM-Speicher und erhöht die Last stark.\n\n{label} anwenden?",
            fr: "Une résolution supérieure à 1080p ({label}) consomme beaucoup de mémoire GPU/RAM et augmente la charge.\n\nAppliquer {label} ?",
            es: "Una calidad superior a 1080p ({label}) consume mucha memoria GPU/RAM y aumenta la carga.\n\n¿Aplicar {label}?",
            pt_br: "Uma qualidade acima de 1080p ({label}) consome bastante memória GPU/RAM e aumenta a carga.\n\nAplicar {label}?",
            ru: "Качество выше 1080p ({label}) требует много GPU/RAM памяти и сильно повышает нагрузку.\n\nПрименить {label}?",
        )
        .replace("{label}", label)
    }
}

pub fn tr_studio_video_high_perf_confirm() -> &'static str {
    tr_lang!(
        en: "Apply Anyway",
        zh_tw: "仍要套用",
        zh_cn: "仍要应用",
        ja: "適用する",
        ko: "그래도 적용",
        de: "Trotzdem anwenden",
        fr: "Appliquer",
        es: "Aplicar igual",
        pt_br: "Aplicar assim mesmo",
        ru: "Всё равно применить",
    )
}

pub fn tr_studio_video_high_perf_cancel() -> &'static str {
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

pub fn tr_theme_card_active_badge() -> &'static str {
    tr_lang!(
        en: "Active",
        zh_tw: "使用中",
        zh_cn: "使用中",
        ja: "適用中",
        ko: "적용됨",
        de: "Aktiv",
        fr: "Actif",
        es: "Activo",
        pt_br: "Ativo",
        ru: "Активна",
    )
}

pub fn tr_theme_card_click_apply() -> &'static str {
    tr_lang!(
        en: "Click to apply",
        zh_tw: "點擊套用",
        zh_cn: "点击应用",
        ja: "クリックで適用",
        ko: "클릭하여 적용",
        de: "Zum Anwenden klicken",
        fr: "Cliquer pour appliquer",
        es: "Clic para aplicar",
        pt_br: "Clique para aplicar",
        ru: "Нажмите для применения",
    )
}

pub fn tr_studio_accent_label() -> &'static str {
    tr_lang!(
        en: "Accent Color (--accent-color)",
        zh_tw: "強調色 (--accent-color)",
        zh_cn: "强调色 (--accent-color)",
        ja: "アクセント色 (--accent-color)",
        ko: "강조 색상 (--accent-color)",
        de: "Akzentfarbe (--accent-color)",
        fr: "Couleur d'accent (--accent-color)",
        es: "Color de acento (--accent-color)",
        pt_br: "Cor de destaque (--accent-color)",
        ru: "Акцент (--accent-color)",
    )
}

pub fn tr_studio_tint_label() -> &'static str {
    tr_lang!(
        en: "Backdrop Tint (--tint-colour)",
        zh_tw: "背景染色 (--tint-colour)",
        zh_cn: "背景染色 (--tint-colour)",
        ja: "背景ティント (--tint-colour)",
        ko: "배경 틴트 (--tint-colour)",
        de: "Hintergrundtönung (--tint-colour)",
        fr: "Teinte de fond (--tint-colour)",
        es: "Tinte de fondo (--tint-colour)",
        pt_br: "Tonalidade (--tint-colour)",
        ru: "Тонировка (--tint-colour)",
    )
}

pub fn tr_studio_panel_color_label() -> &'static str {
    tr_lang!(
        en: "User Panel Base (--pv-user-panel-bg)",
        zh_tw: "使用者面板底色 (--pv-user-panel-bg)",
        zh_cn: "用户面板底色 (--pv-user-panel-bg)",
        ja: "ユーザーパネル色 (--pv-user-panel-bg)",
        ko: "사용자 패널 배경색 (--pv-user-panel-bg)",
        de: "Benutzerpanel-Farbe (--pv-user-panel-bg)",
        fr: "Couleur panneau (--pv-user-panel-bg)",
        es: "Color panel usuario (--pv-user-panel-bg)",
        pt_br: "Cor do painel (--pv-user-panel-bg)",
        ru: "Цвет панели (--pv-user-panel-bg)",
    )
}

pub fn tr_studio_open_assets() -> &'static str {
    tr_lang!(
        en: "Open assets/ Folder",
        zh_tw: "開啟 assets/ 圖片資料夾",
        zh_cn: "打开 assets/ 图片文件夹",
        ja: "assets/ フォルダを開く",
        ko: "assets/ 폴더 열기",
        de: "assets/-Ordner öffnen",
        fr: "Ouvrir assets/",
        es: "Abrir carpeta assets/",
        pt_br: "Abrir pasta assets/",
        ru: "Открыть папку assets/",
    )
}

pub fn tr_studio_apply_preview() -> &'static str {
    tr_lang!(
        en: "Apply Preview Live",
        zh_tw: "即時套用預覽",
        zh_cn: "实时应用预览",
        ja: "プレビューを即時適用",
        ko: "미리보기 즉시 적용",
        de: "Vorschau anwenden",
        fr: "Appliquer l'aperçu",
        es: "Aplicar vista previa",
        pt_br: "Aplicar prévia",
        ru: "Применить предпросмотр",
    )
}

pub fn tr_studio_reset() -> &'static str {
    tr_lang!(
        en: "Reset Defaults",
        zh_tw: "重設預設值",
        zh_cn: "重置默认值",
        ja: "初期値に戻す",
        ko: "기본값 복원",
        de: "Zurücksetzen",
        fr: "Réinitialiser",
        es: "Restablecer",
        pt_br: "Redefinir",
        ru: "Сбросить",
    )
}

pub fn tr_studio_applied() -> &'static str {
    tr_lang!(
        en: "Studio preview saved to theme.css and applied live.",
        zh_tw: "已將視覺化設定寫入 theme.css 並即時套用預覽。",
        zh_cn: "已将可视化设置写入 theme.css 并实时应用预览。",
        ja: "設定を theme.css に保存し、プレビューを即時適用しました。",
        ko: "설정을 theme.css에 저장하고 실시간 적용했습니다.",
        de: "Studio-Vorschau in theme.css gespeichert und angewendet.",
        fr: "Aperçu enregistré dans theme.css et appliqué.",
        es: "Vista previa guardada en theme.css y aplicada.",
        pt_br: "Prévia salva em theme.css e aplicada.",
        ru: "Предпросмотр сохранён в theme.css и применён.",
    )
}

pub fn tr_nitro_force_title() -> &'static str {
    tr_lang!(
        en: "Forced Nitro Base Themes",
        zh_tw: "強制套用 Nitro 基礎主題",
        zh_cn: "强制应用 Nitro 基础主题",
        ja: "Nitro ベーステーマ強制適用",
        ko: "Nitro 기본 테마 강제 적용",
        de: "Erzwungene Nitro-Basisthemes",
        fr: "Thèmes Nitro forcés",
        es: "Temas Nitro forzados",
        pt_br: "Temas Nitro forçados",
        ru: "Принудительные темы Nitro",
    )
}

pub fn tr_nitro_force_desc() -> &'static str {
    tr_lang!(
        en: "Force any of Discord's 24 official Nitro gradient presets or build a custom dual-color gradient directly through native ManaTheme.",
        zh_tw: "直接透過原生 ManaTheme 強制套用 Discord 官方 24 款 Nitro 漸層主題，或自訂雙色漸層角度與濃度。",
        zh_cn: "直接通过原生 ManaTheme 强制应用 Discord 官方 24 款 Nitro 渐变主题，或自定义双色渐变角度与浓度。",
        ja: "Discord 公式 24 種の Nitro グラデーション、またはカスタム 2 色グラデーションをネイティブ ManaTheme に強制適用します。",
        ko: "Discord 공식 24종 Nitro 그라데이션 테마 또는 사용자 지정 2색 그라데이션을 네이티브 ManaTheme에 강제 적용합니다.",
        de: "Erzwinge eines der 24 offiziellen Nitro-Farbverlaufsthemes oder erstelle einen eigenen Verlauf.",
        fr: "Forcez l'un des 24 thèmes dégradés Nitro officiels ou créez votre propre dégradé.",
        es: "Fuerza cualquiera de los 24 temas degradados Nitro oficiales o crea uno personalizado.",
        pt_br: "Force qualquer um dos 24 temas gradientes Nitro oficiais ou crie um personalizado.",
        ru: "Принудительно примените любую из 24 тем Nitro или создайте свой градиент.",
    )
}

pub fn tr_nitro_presets_label() -> &'static str {
    tr_lang!(
        en: "24 Nitro Presets",
        zh_tw: "24 款 Nitro 官方預設",
        zh_cn: "24 款 Nitro 官方预设",
        ja: "24 種の Nitro プリセット",
        ko: "24종 Nitro 프리셋",
        de: "24 Nitro-Vorlagen",
        fr: "24 préréglages Nitro",
        es: "24 preajustes Nitro",
        pt_br: "24 predefinições Nitro",
        ru: "24 пресета Nitro",
    )
}

pub fn tr_nitro_custom_label() -> &'static str {
    tr_lang!(
        en: "Custom Nitro Gradient",
        zh_tw: "自訂 Nitro 漸層主題",
        zh_cn: "自定义 Nitro 渐变主题",
        ja: "カスタム Nitro グラデーション",
        ko: "사용자 지정 Nitro 그라데이션",
        de: "Eigener Nitro-Verlauf",
        fr: "Dégradé Nitro personnalisé",
        es: "Degradado Nitro personalizado",
        pt_br: "Gradiente Nitro personalizado",
        ru: "Свой градиент Nitro",
    )
}

pub fn tr_nitro_color1() -> &'static str {
    tr_lang!(
        en: "Color 1",
        zh_tw: "主色 1",
        zh_cn: "主色 1",
        ja: "カラー 1",
        ko: "색상 1",
        de: "Farbe 1",
        fr: "Couleur 1",
        es: "Color 1",
        pt_br: "Cor 1",
        ru: "Цвет 1",
    )
}

pub fn tr_nitro_color2() -> &'static str {
    tr_lang!(
        en: "Color 2",
        zh_tw: "副色 2",
        zh_cn: "副色 2",
        ja: "カラー 2",
        ko: "색상 2",
        de: "Farbe 2",
        fr: "Couleur 2",
        es: "Color 2",
        pt_br: "Cor 2",
        ru: "Цвет 2",
    )
}

pub fn tr_nitro_angle() -> &'static str {
    tr_lang!(
        en: "Gradient Angle",
        zh_tw: "漸層角度",
        zh_cn: "渐变角度",
        ja: "グラデーション角度",
        ko: "그라데이션 각도",
        de: "Verlaufswinkel",
        fr: "Angle du dégradé",
        es: "Ángulo del degradado",
        pt_br: "Ângulo do gradiente",
        ru: "Угол градиента",
    )
}

pub fn tr_nitro_intensity() -> &'static str {
    tr_lang!(
        en: "Color Intensity",
        zh_tw: "色彩濃度",
        zh_cn: "色彩浓度",
        ja: "色の強さ",
        ko: "색상 강도",
        de: "Farbintensität",
        fr: "Intensité",
        es: "Intensidad",
        pt_br: "Intensidade",
        ru: "Насыщенность",
    )
}

pub fn tr_nitro_dark_mode() -> &'static str {
    tr_lang!(
        en: "Dark Base",
        zh_tw: "深色基底",
        zh_cn: "深色基底",
        ja: "ダークベース",
        ko: "다크 베이스",
        de: "Dunkle Basis",
        fr: "Base sombre",
        es: "Base oscura",
        pt_br: "Base escura",
        ru: "Тёмная основа",
    )
}

pub fn tr_nitro_light_mode() -> &'static str {
    tr_lang!(
        en: "Light Base",
        zh_tw: "淺色基底",
        zh_cn: "浅色基底",
        ja: "ライトベース",
        ko: "라이트 베이스",
        de: "Helle Basis",
        fr: "Base claire",
        es: "Base clara",
        pt_br: "Base clara",
        ru: "Светлая основа",
    )
}

pub fn tr_nitro_apply_custom() -> &'static str {
    tr_lang!(
        en: "Apply Custom Nitro",
        zh_tw: "套用自訂 Nitro",
        zh_cn: "应用自定义 Nitro",
        ja: "カスタム Nitro を適用",
        ko: "사용자 지정 Nitro 적용",
        de: "Eigenes Nitro anwenden",
        fr: "Appliquer Nitro perso",
        es: "Aplicar Nitro personalizado",
        pt_br: "Aplicar Nitro personalizado",
        ru: "Применить свой Nitro",
    )
}

pub fn tr_nitro_preset_applied(name: &str) -> String {
    tr_lang!(
        en: format!("Forced Nitro theme: {name}"),
        zh_tw: format!("已強制套用 Nitro 主題：{name}"),
        zh_cn: format!("已强制应用 Nitro 主题：{name}"),
        ja: format!("Nitro テーマを強制適用: {name}"),
        ko: format!("Nitro 테마 강제 적용됨: {name}"),
        de: format!("Nitro-Theme erzwungen: {name}"),
        fr: format!("Thème Nitro forcé : {name}"),
        es: format!("Tema Nitro forzado: {name}"),
        pt_br: format!("Tema Nitro forçado: {name}"),
        ru: format!("Применена тема Nitro: {name}"),
    )
}

pub fn tr_nitro_custom_applied() -> &'static str {
    tr_lang!(
        en: "Applied custom Nitro gradient theme.",
        zh_tw: "已強制套用自訂 Nitro 漸層主題。",
        zh_cn: "已强制应用自定义 Nitro 渐变主题。",
        ja: "カスタム Nitro グラデーションを適用しました。",
        ko: "사용자 지정 Nitro 그라데이션 테마를 적용했습니다.",
        de: "Eigenes Nitro-Verlaufstheme angewendet.",
        fr: "Dégradé Nitro personnalisé appliqué.",
        es: "Tema Nitro personalizado aplicado.",
        pt_br: "Tema gradiente Nitro personalizado aplicado.",
        ru: "Свой градиент Nitro применён.",
    )
}

pub fn tr_nitro_clear() -> &'static str {
    tr_lang!(
        en: "Clear Nitro Theme",
        zh_tw: "清除 Nitro 主題",
        zh_cn: "清除 Nitro 主题",
        ja: "Nitro テーマを解除",
        ko: "Nitro 테마 해제",
        de: "Nitro-Theme entfernen",
        fr: "Effacer le thème Nitro",
        es: "Quitar tema Nitro",
        pt_br: "Limpar tema Nitro",
        ru: "Сбросить тему Nitro",
    )
}

pub fn tr_nitro_custom_locked_hint() -> &'static str {
    tr_lang!(
        en: "A Nitro preset is active. Clear it first to customize the gradient.",
        zh_tw: "目前正在使用 Nitro 預設主題，請先清除後再自訂漸層。",
        zh_cn: "当前正在使用 Nitro 预设主题，请先清除后再自定义渐变。",
        ja: "Nitro プリセットが適用中です。カスタムするには先に解除してください。",
        ko: "Nitro 프리셋이 적용 중입니다. 사용자 지정하려면 먼저 해제하세요.",
        de: "Ein Nitro-Preset ist aktiv. Entferne es zuerst zum Anpassen.",
        fr: "Un préréglage Nitro est actif. Effacez-le pour personnaliser.",
        es: "Hay un tema Nitro activo. Límpialo primero para personalizar.",
        pt_br: "Um tema Nitro está ativo. Limpe-o primeiro para personalizar.",
        ru: "Активен пресет Nitro. Сначала сбросьте его для настройки.",
    )
}

pub fn tr_studio_media_image_hint() -> &'static str {
    tr_lang!(
        en: "Static image detected — FPS controls are disabled.",
        zh_tw: "已偵測為靜態圖片 — FPS 設定已停用。",
        zh_cn: "已检测为静态图片 — FPS 设置已停用。",
        ja: "静止画を検出 — FPS 設定は無効です。",
        ko: "정적 이미지 감지됨 — FPS 설정이 비활성화되었습니다.",
        de: "Statisches Bild erkannt — FPS-Steuerung deaktiviert.",
        fr: "Image statique détectée — FPS désactivé.",
        es: "Imagen estática detectada — FPS desactivado.",
        pt_br: "Imagem estática detectada — FPS desativado.",
        ru: "Обнаружено изображение — настройки FPS отключены.",
    )
}

pub fn tr_palette_title() -> &'static str {
    tr_lang!(
        en: "Color Palette",
        zh_tw: "調色盤自訂色彩",
        zh_cn: "调色盘自定义色彩",
        ja: "カラーパレット",
        ko: "컬러 팔레트",
        de: "Farbpalette",
        fr: "Palette de couleurs",
        es: "Paleta de colores",
        pt_br: "Paleta de cores",
        ru: "Палитра цветов",
    )
}

pub fn tr_palette_auto_follow() -> &'static str {
    tr_lang!(
        en: "Auto (Follow Theme)",
        zh_tw: "自動跟隨主題",
        zh_cn: "自动跟随主题",
        ja: "自動（テーマ追従）",
        ko: "자동 (테마 따름)",
        de: "Auto (Theme folgen)",
        fr: "Auto (Suivre thème)",
        es: "Auto (Seguir tema)",
        pt_br: "Auto (Seguir tema)",
        ru: "Авто (как тема)",
    )
}

pub fn tr_theme_switch_toast_title() -> &'static str {
    tr_lang!(
        en: "Theme switched",
        zh_tw: "已切換主題",
        zh_cn: "已切换主题",
        ja: "テーマを切り替えました",
        ko: "테마가 전환되었습니다",
        de: "Theme gewechselt",
        fr: "Thème modifié",
        es: "Tema cambiado",
        pt_br: "Tema alterado",
        ru: "Тема переключена",
    )
}

pub fn tr_theme_disabled_conflict(disabled: &str, enabled: &str) -> String {
    let tpl = tr_lang!(
        en: "Disabled {old} to apply {new}.",
        zh_tw: "已自動關閉「{old}」以避免覆蓋，並套用「{new}」。",
        zh_cn: "已自动关闭「{old}」以避免覆盖，并应用「{new}」。",
        ja: "競合を避けるため「{old}」を無効化し、「{new}」を適用しました。",
        ko: "충돌을 방지하기 위해 {old}을(를) 끄고 {new}을(를) 적용했습니다.",
        de: "{old} wurde deaktiviert, um {new} anzuwenden.",
        fr: "{old} a été désactivé pour appliquer {new}.",
        es: "Se desactivó {old} para aplicar {new}.",
        pt_br: "{old} foi desativado para aplicar {new}.",
        ru: "{old} отключена для применения {new}.",
    );
    tpl.replace("{old}", disabled).replace("{new}", enabled)
}

pub fn tr_theme_kind_base() -> &'static str {
    tr_lang!(
        en: "Base Theme",
        zh_tw: "基礎主題",
        zh_cn: "基础主题",
        ja: "ベーステーマ",
        ko: "기본 테마",
        de: "Basisthema",
        fr: "Thème de base",
        es: "Tema base",
        pt_br: "Tema base",
        ru: "Базовая тема",
    )
}

pub fn tr_theme_kind_nitro() -> &'static str {
    tr_lang!(
        en: "Nitro Theme",
        zh_tw: "Nitro 主題",
        zh_cn: "Nitro 主题",
        ja: "Nitro テーマ",
        ko: "Nitro 테마",
        de: "Nitro-Theme",
        fr: "Thème Nitro",
        es: "Tema Nitro",
        pt_br: "Tema Nitro",
        ru: "Тема Nitro",
    )
}

pub fn tr_theme_kind_custom_nitro() -> &'static str {
    tr_lang!(
        en: "Custom Nitro Gradient",
        zh_tw: "自訂 Nitro 漸層",
        zh_cn: "自定义 Nitro 渐变",
        ja: "カスタム Nitro グラデーション",
        ko: "커스텀 Nitro 그라데이션",
        de: "Eigener Nitro-Verlauf",
        fr: "Dégradé Nitro personnalisé",
        es: "Degradado Nitro personalizado",
        pt_br: "Gradiente Nitro personalizado",
        ru: "Свой градиент Nitro",
    )
}

pub fn tr_theme_kind_local() -> &'static str {
    tr_lang!(
        en: "Local Theme",
        zh_tw: "本地主題檔",
        zh_cn: "本地主题文件",
        ja: "ローカルテーマ",
        ko: "로컬 테마",
        de: "Lokales Theme",
        fr: "Thème local",
        es: "Tema local",
        pt_br: "Tema local",
        ru: "Локальная тема",
    )
}

pub fn tr_theme_kind_studio() -> &'static str {
    tr_lang!(
        en: "Theme Studio",
        zh_tw: "自訂主題預覽",
        zh_cn: "自定义主题预览",
        ja: "テーマスタジオ",
        ko: "테마 스튜디오",
        de: "Theme-Studio",
        fr: "Studio de thème",
        es: "Estudio de temas",
        pt_br: "Estúdio de temas",
        ru: "Студия тем",
    )
}

pub fn tr_video_audio_enable() -> &'static str {
    tr_lang!(
        en: "Play Video Audio",
        zh_tw: "開啟影片聲音",
        zh_cn: "开启视频声音",
        ja: "動画音声を再生",
        ko: "동영상 오디오 재생",
        de: "Video-Audio abspielen",
        fr: "Lire l'audio vidéo",
        es: "Reproducir audio de video",
        pt_br: "Reproduzir áudio do vídeo",
        ru: "Воспроизводить звук видео",
    )
}

pub fn tr_video_audio_volume() -> &'static str {
    tr_lang!(
        en: "Audio Volume",
        zh_tw: "影片音量",
        zh_cn: "视频音量",
        ja: "音量",
        ko: "오디오 볼륨",
        de: "Lautstärke",
        fr: "Volume audio",
        es: "Volumen",
        pt_br: "Volume",
        ru: "Громкость",
    )
}

pub fn tr_video_vc_rule() -> &'static str {
    tr_lang!(
        en: "When in Voice Channel",
        zh_tw: "進入語音頻道 (VC) 時",
        zh_cn: "进入语音频道 (VC) 时",
        ja: "通話 (VC) 参加時",
        ko: "음성 채널(VC) 참가 시",
        de: "Im Sprachkanal (VC)",
        fr: "En salon vocal (VC)",
        es: "En canal de voz (VC)",
        pt_br: "Em canal de voz (VC)",
        ru: "В голосовом канале",
    )
}

pub fn tr_video_other_app_rule() -> &'static str {
    tr_lang!(
        en: "When Other Apps Play Sound",
        zh_tw: "其他應用發出聲音時",
        zh_cn: "其他应用发出声音时",
        ja: "他アプリ再生時",
        ko: "다른 앱 소리 재생 시",
        de: "Wenn andere Apps Ton spielen",
        fr: "Si une autre app joue du son",
        es: "Si otra app reproduce audio",
        pt_br: "Quando outro app tocar som",
        ru: "Когда другие приложения звучат",
    )
}

pub fn tr_video_rule_mode(idx: u8) -> &'static str {
    match idx {
        0 => tr_lang!(
            en: "Play & Audio",
            zh_tw: "繼續播放與出聲",
            zh_cn: "继续播放与出声",
            ja: "再生＆音声あり",
            ko: "재생 및 소리 유지",
            de: "Weiter mit Ton",
            fr: "Lire avec son",
            es: "Reproducir y audio",
            pt_br: "Reproduzir e som",
            ru: "Играть со звуком",
        ),
        1 => tr_lang!(
            en: "Mute Audio",
            zh_tw: "僅靜音（繼續播放）",
            zh_cn: "仅静音（继续播放）",
            ja: "消音（再生継続）",
            ko: "음소거 (재생 유지)",
            de: "Nur stumm",
            fr: "Couper le son",
            es: "Solo silenciar",
            pt_br: "Apenas silenciar",
            ru: "Без звука",
        ),
        _ => tr_lang!(
            en: "Pause Video & Audio",
            zh_tw: "暫停播放與靜音",
            zh_cn: "暂停播放与静音",
            ja: "一時停止＆消音",
            ko: "일시정지 및 음소거",
            de: "Pausieren & Stumm",
            fr: "Pause et muet",
            es: "Pausar y silenciar",
            pt_br: "Pausar e silenciar",
            ru: "Пауза и без звука",
        ),
    }
}

pub fn tr_video_autopause_label() -> &'static str {
    tr_lang!(
        en: "Auto-Pause (Resource Optimization)",
        zh_tw: "自動暫停（資源最佳化）",
        zh_cn: "自动暂停（资源优化）",
        ja: "自動一時停止（省リソース）",
        ko: "자동 일시정지 (리소스 최적화)",
        de: "Auto-Pause (Ressourcen sparen)",
        fr: "Pause auto (économie)",
        es: "Pausa auto (ahorro)",
        pt_br: "Pausa automática",
        ru: "Автопауза (экономия)",
    )
}

pub fn tr_video_autopause_mode(idx: u8) -> &'static str {
    match idx {
        0 => tr_lang!(
            en: "Never",
            zh_tw: "永不暫停",
            zh_cn: "永不暂停",
            ja: "しない",
            ko: "안 함",
            de: "Nie",
            fr: "Jamais",
            es: "Nunca",
            pt_br: "Nunca",
            ru: "Никогда",
        ),
        1 => tr_lang!(
            en: "When Minimized",
            zh_tw: "最小化時暫停",
            zh_cn: "最小化时暂停",
            ja: "最小化時",
            ko: "최소화 시",
            de: "Minimiert",
            fr: "Réduit",
            es: "Minimizado",
            pt_br: "Minimizado",
            ru: "Свёрнуто",
        ),
        _ => tr_lang!(
            en: "When Unfocused",
            zh_tw: "不在焦點時暫停",
            zh_cn: "失去焦点时暂停",
            ja: "非フォーカス時",
            ko: "포커스 잃을 시",
            de: "Ohne Fokus",
            fr: "Sans focus",
            es: "Sin foco",
            pt_br: "Sem foco",
            ru: "Без фокуса",
        ),
    }
}

pub fn tr_video_unfocused_low_fps() -> &'static str {
    tr_lang!(
        en: "15 FPS When Unfocused",
        zh_tw: "不在焦點時降至 15 FPS",
        zh_cn: "失去焦点时降至 15 FPS",
        ja: "非フォーカス時 15 FPS",
        ko: "비활성 시 15 FPS 제한",
        de: "15 FPS ohne Fokus",
        fr: "15 FPS sans focus",
        es: "15 FPS sin foco",
        pt_br: "15 FPS sem foco",
        ru: "15 FPS без фокуса",
    )
}

pub fn tr_video_vc_stream_pause() -> &'static str {
    tr_lang!(
        en: "Pause When Watching Stream",
        zh_tw: "觀看 VC 直播時暫停",
        zh_cn: "观看 VC 直播时暂停",
        ja: "VC 配信視聴時は一時停止",
        ko: "VC 방송 시청 시 일시정지",
        de: "Bei VC-Stream pausieren",
        fr: "Pause en regardant un stream VC",
        es: "Pausar al ver stream VC",
        pt_br: "Pausar ao ver live VC",
        ru: "Пауза при просмотре стрима",
    )
}

pub fn tr_video_bg_fit_label() -> &'static str {
    tr_lang!(
        en: "Scaling & Aspect",
        zh_tw: "背景縮放比例",
        zh_cn: "背景缩放比例",
        ja: "背景のアスペクト比",
        ko: "배경 비율 맞춤",
        de: "Hintergrund-Skalierung",
        fr: "Mise à l'échelle",
        es: "Escala y proporción",
        pt_br: "Escala e proporção",
        ru: "Масштаб фона",
    )
}

pub fn tr_video_bg_fit_mode(idx: u8) -> &'static str {
    match idx {
        0 => tr_lang!(
            en: "Fill (Stretch)",
            zh_tw: "拉伸填滿",
            zh_cn: "拉伸填满",
            ja: "引き伸ばし",
            ko: "늘려서 채우기",
            de: "Strecken",
            fr: "Étirer",
            es: "Estirar",
            pt_br: "Esticar",
            ru: "Растянуть",
        ),
        1 => tr_lang!(
            en: "Contain (Full)",
            zh_tw: "完整顯示（不裁切）",
            zh_cn: "完整显示（不裁切）",
            ja: "全体表示",
            ko: "전체 표시",
            de: "Einpassen",
            fr: "Contenir",
            es: "Contener",
            pt_br: "Conter",
            ru: "Вместить",
        ),
        3 => tr_lang!(
            en: "Scale Down",
            zh_tw: "僅縮小適應",
            zh_cn: "仅缩小适应",
            ja: "縮小のみ",
            ko: "축소 맞춤",
            de: "Verkleinern",
            fr: "Réduire",
            es: "Reducir",
            pt_br: "Reduzir",
            ru: "Уменьшить",
        ),
        _ => tr_lang!(
            en: "Cover (Crop Fill)",
            zh_tw: "等比填滿（裁切）",
            zh_cn: "等比填满（裁切）",
            ja: "カバー（切り抜き）",
            ko: "채우기(자르기)",
            de: "Abdecken",
            fr: "Couvrir",
            es: "Cubrir",
            pt_br: "Cobrir",
            ru: "Заполнить",
        ),
    }
}

pub fn tr_media_lib_title() -> &'static str {
    tr_lang!(
        en: "Media Library",
        zh_tw: "背景素材庫",
        zh_cn: "背景素材库",
        ja: "メディアライブラリ",
        ko: "미디어 라이브러리",
        de: "Medienbibliothek",
        fr: "Médiathèque",
        es: "Biblioteca multimedia",
        pt_br: "Biblioteca de mídia",
        ru: "Медиатека",
    )
}

pub fn tr_media_lib_desc() -> &'static str {
    tr_lang!(
        en: "Pick a preset or import images/videos for your background.",
        zh_tw: "選擇預設素材或匯入圖片／影片作為背景。",
        zh_cn: "选择预设素材或导入图片/视频作为背景。",
        ja: "プリセット選択または背景用の画像・動画をインポートします。",
        ko: "배경으로 사용할 프리셋을 선택하거나 이미지/동영상을 가져옵니다.",
        de: "Vorlage wählen oder Bilder/Videos als Hintergrund importieren.",
        fr: "Choisissez un préréglage ou importez des images/vidéos d'arrière-plan.",
        es: "Elige un preajuste o importa imágenes/videos de fondo.",
        pt_br: "Escolha um preset ou importe imagens/vídeos de fundo.",
        ru: "Выберите пресет или импортируйте изображения/видео для фона.",
    )
}

pub fn tr_media_lib_import() -> &'static str {
    tr_lang!(
        en: "Import New Media...",
        zh_tw: "新增素材...",
        zh_cn: "新增素材...",
        ja: "新規メディア追加...",
        ko: "새 미디어 추가...",
        de: "Medien importieren...",
        fr: "Importer un média...",
        es: "Importar medio...",
        pt_br: "Importar mídia...",
        ru: "Добавить медиа...",
    )
}

pub fn tr_media_lib_open_presets() -> &'static str {
    tr_lang!(
        en: "Open Presets Folder",
        zh_tw: "開啟預設素材資料夾",
        zh_cn: "打开预设素材文件夹",
        ja: "プリセットフォルダ",
        ko: "프리셋 폴더 열기",
        de: "Vorlagen-Ordner",
        fr: "Dossier préréglages",
        es: "Carpeta preajustes",
        pt_br: "Pasta de presets",
        ru: "Папка пресетов",
    )
}

pub fn tr_media_lib_open_btn() -> &'static str {
    tr_lang!(
        en: "Open Media Library",
        zh_tw: "開啟素材庫",
        zh_cn: "打开素材库",
        ja: "ライブラリを開く",
        ko: "라이브러리 열기",
        de: "Mediathek öffnen",
        fr: "Ouvrir médiathèque",
        es: "Abrir biblioteca",
        pt_br: "Abrir biblioteca",
        ru: "Открыть медиатеку",
    )
}

pub fn tr_media_lib_preset_badge() -> &'static str {
    tr_lang!(
        en: "Preset",
        zh_tw: "預設",
        zh_cn: "预设",
        ja: "プリセット",
        ko: "프리셋",
        de: "Vorlage",
        fr: "Préréglage",
        es: "Preajuste",
        pt_br: "Preset",
        ru: "Пресет",
    )
}

pub fn tr_media_lib_empty() -> &'static str {
    tr_lang!(
        en: "No media items yet. Click 'Import New Media...' or drop files into presets/.",
        zh_tw: "目前尚無素材。請點擊「新增素材...」匯入圖片／影片，或將檔案放入 presets/ 資料夾。",
        zh_cn: "目前尚无素材。请点击「新增素材...」导入图片/视频，或将文件放入 presets/ 文件夹。",
        ja: "メディアがありません。「新規メディア追加...」または presets/ に追加してください。",
        ko: "미디어가 없습니다. '새 미디어 추가...'를 누르거나 presets/ 폴더에 넣으세요.",
        de: "Keine Medien. Klicken Sie auf 'Medien importieren...' oder legen Sie Dateien in presets/ ab.",
        fr: "Aucun média. Cliquez sur 'Importer' ou déposez des fichiers dans presets/.",
        es: "Sin medios. Haz clic en 'Importar' o coloca archivos en presets/.",
        pt_br: "Nenhuma mídia. Clique em 'Importar' ou coloque arquivos em presets/.",
        ru: "Нет медиа. Нажмите «Добавить медиа...» или поместите файлы в presets/.",
    )
}

pub fn tr_media_lib_importing(name: &str, pct: u8) -> String {
    let tpl = tr_lang!(
        en: "Importing media: {name} ({pct}%)",
        zh_tw: "正在匯入素材：{name}（{pct}%）",
        zh_cn: "正在导入素材：{name}（{pct}%）",
        ja: "メディアをインポート中: {name} ({pct}%)",
        ko: "미디어 가져오는 중: {name} ({pct}%)",
        de: "Medien werden importiert: {name} ({pct}%)",
        fr: "Importation du média : {name} ({pct}%)",
        es: "Importando medio: {name} ({pct}%)",
        pt_br: "Importando mídia: {name} ({pct}%)",
        ru: "Импорт медиа: {name} ({pct}%)",
    );
    tpl.replace("{name}", name).replace("{pct}", &pct.to_string())
}

pub fn tr_media_lib_applying(name: &str, pct: u8) -> String {
    let tpl = tr_lang!(
        en: "Applying media to theme: {name} ({pct}%)",
        zh_tw: "正在套用背景素材：{name}（{pct}%）",
        zh_cn: "正在应用背景素材：{name}（{pct}%）",
        ja: "背景メディアを適用中: {name} ({pct}%)",
        ko: "배경 미디어 적용 중: {name} ({pct}%)",
        de: "Hintergrund wird angewendet: {name} ({pct}%)",
        fr: "Application du média : {name} ({pct}%)",
        es: "Aplicando medio: {name} ({pct}%)",
        pt_br: "Aplicando mídia: {name} ({pct}%)",
        ru: "Применение медиа: {name} ({pct}%)",
    );
    tpl.replace("{name}", name).replace("{pct}", &pct.to_string())
}

pub fn tr_pack_export_btn() -> &'static str {
    tr_lang!(
        en: "Export .pvtheme",
        zh_tw: "匯出成 .pvtheme 檔案",
        zh_cn: "导出为 .pvtheme 文件",
        ja: ".pvtheme に書き出し",
        ko: ".pvtheme 내보내기",
        de: ".pvtheme exportieren",
        fr: "Exporter .pvtheme",
        es: "Exportar .pvtheme",
        pt_br: "Exportar .pvtheme",
        ru: "Экспорт .pvtheme",
    )
}

pub fn tr_pack_unpack_btn() -> &'static str {
    tr_lang!(
        en: "Unpack .pvtheme to Edit",
        zh_tw: "解包 .pvtheme 至工作區編輯",
        zh_cn: "解包 .pvtheme 到工作区编辑",
        ja: ".pvtheme を展開して編集",
        ko: ".pvtheme 압축 해제 편집",
        de: ".pvtheme entpacken",
        fr: "Décompresser .pvtheme",
        es: "Desempaquetar .pvtheme",
        pt_br: "Extrair .pvtheme",
        ru: "Распаковать .pvtheme",
    )
}

pub fn tr_pack_workspace_note() -> &'static str {
    tr_lang!(
        en: "Edits apply directly to the workspace folder; export creates a .pvtheme archive.",
        zh_tw: "預設直接套用資料夾工作區（不打包），僅於點擊「匯出」時才會生成 .pvtheme 壓縮檔。",
        zh_cn: "默认直接应用文件夹工作区（不打包），仅在点击「导出」时生成 .pvtheme 压缩包。",
        ja: "ワークスペースフォルダを直接適用します（書き出し時のみ .pvtheme 化）。",
        ko: "작업 폴더에 직접 적용되며 내보내기 시에만 .pvtheme 파일로 묶입니다.",
        de: "Änderungen gelten direkt im Arbeitsordner; Export erstellt .pvtheme.",
        fr: "Édition directe du dossier; l'exportation crée l'archive .pvtheme.",
        es: "Edición directa de carpeta; exportar crea el archivo .pvtheme.",
        pt_br: "Edição direta na pasta; exportar cria o arquivo .pvtheme.",
        ru: "Изменения в папке применяются напрямую; экспорт создаёт .pvtheme.",
    )
}

pub fn tr_quickcss_readonly_note() -> &'static str {
    tr_lang!(
        en: "Beta — External .pvtheme / .theme.css packages are read-only here. Unpack a .pvtheme first to edit your own workspace.",
        zh_tw: "Beta 功能 — 外部 .pvtheme / .theme.css 僅供套用不可直接編輯；若要修改 .pvtheme 請先解包至自訂工作區。",
        zh_cn: "Beta 功能 — 外部 .pvtheme / .theme.css 仅供应用不可直接编辑；如需修改请先解包至自定义工作区。",
        ja: "Beta — 外部 .pvtheme / .theme.css は閲覧専用です。編集するには展開してください。",
        ko: "Beta — 외부 .pvtheme / .theme.css는 읽기 전용입니다. 편집하려면 먼저 압축을 해제하세요.",
        de: "Beta — Externe .pvtheme / .theme.css sind schreibgeschützt. Zum Bearbeiten entpacken.",
        fr: "Beta — Les .pvtheme / .theme.css externes sont en lecture seule. Décompressez pour éditer.",
        es: "Beta — Los .pvtheme / .theme.css externos son de solo lectura. Desempaqueta para editar.",
        pt_br: "Beta — .pvtheme / .theme.css externos são somente leitura. Extraia para editar.",
        ru: "Beta — Внешние .pvtheme / .theme.css только для чтения. Распакуйте для правки.",
    )
}

pub fn tr_perf_warn_title() -> &'static str {
    tr_lang!(
        en: "Performance & Beta Notice",
        zh_tw: "效能與 Beta 功能提醒",
        zh_cn: "性能与 Beta 功能提醒",
        ja: "パフォーマンス・Beta 注意事項",
        ko: "성능 및 Beta 안내",
        de: "Leistungs- & Beta-Hinweis",
        fr: "Avis de performance / Beta",
        es: "Aviso de rendimiento / Beta",
        pt_br: "Aviso de desempenho / Beta",
        ru: "Предупреждение (Beta)",
    )
}

pub fn tr_perf_warn_video_body() -> &'static str {
    tr_lang!(
        en: "Video backdrop playback uses additional GPU/CPU resources and may impact Discord performance on some devices. Continue?",
        zh_tw: "影片背景功能會消耗額外的 GPU／CPU 資源，在部分裝置上可能會影響操作流暢度。是否確定繼續？",
        zh_cn: "视频背景功能会消耗额外的 GPU/CPU 资源，在部分设备上可能影响流畅度。是否继续？",
        ja: "動画背景は追加の GPU/CPU リソースを使用し、動作に影響する場合があります。続行しますか？",
        ko: "동영상 배경은 추가 GPU/CPU 리소스를 사용하며 성능에 영향을 줄 수 있습니다. 계속할까요?",
        de: "Video-Hintergründe nutzen mehr GPU/CPU und können die Leistung beeinflussen. Fortfahren?",
        fr: "L'arrière-plan vidéo utilise plus de GPU/CPU et peut affecter les performances. Continuer ?",
        es: "El fondo de video usa más GPU/CPU y puede afectar el rendimiento. ¿Continuar?",
        pt_br: "O fundo de vídeo usa mais GPU/CPU e pode afetar o desempenho. Continuar?",
        ru: "Видеофон нагружает GPU/CPU и может снизить производительность. Продолжить?",
    )
}

pub fn tr_perf_warn_quickcss_body() -> &'static str {
    tr_lang!(
        en: "QuickCSS is a Beta feature. Custom CSS may affect UI layout or rendering performance. Continue?",
        zh_tw: "QuickCSS 目前為 Beta 功能，自訂樣式可能會影響介面排版或效能。是否確定繼續？",
        zh_cn: "QuickCSS 目前为 Beta 功能，自定义样式可能影响界面排版或性能。是否继续？",
        ja: "QuickCSS は Beta 機能です。カスタム CSS は表示や性能に影響する場合があります。続行しますか？",
        ko: "QuickCSS는 Beta 기능입니다. 사용자 지정 CSS가 레이아웃이나 성능에 영향을 줄 수 있습니다. 계속할까요?",
        de: "QuickCSS ist eine Beta-Funktion. Eigenes CSS kann Layout oder Leistung beeinflussen. Fortfahren?",
        fr: "QuickCSS est une fonctionnalité Beta. Le CSS personnalisé peut affecter les performances. Continuer ?",
        es: "QuickCSS es una función Beta. El CSS personalizado puede afectar el rendimiento. ¿Continuar?",
        pt_br: "QuickCSS é um recurso Beta. CSS personalizado pode afetar o desempenho. Continuar?",
        ru: "QuickCSS — функция Beta. Пользовательский CSS может повлиять на производительность. Продолжить?",
    )
}

pub fn tr_perf_warn_dont_show() -> &'static str {
    tr_lang!(
        en: "Don't show this again",
        zh_tw: "不再顯示此提醒",
        zh_cn: "不再显示此提醒",
        ja: "今後表示しない",
        ko: "다시 표시하지 않음",
        de: "Nicht mehr anzeigen",
        fr: "Ne plus afficher",
        es: "No volver a mostrar",
        pt_br: "Não mostrar novamente",
        ru: "Больше не показывать",
    )
}

pub fn tr_perf_warn_continue() -> &'static str {
    tr_lang!(
        en: "Continue",
        zh_tw: "繼續",
        zh_cn: "继续",
        ja: "続行",
        ko: "계속",
        de: "Fortfahren",
        fr: "Continuer",
        es: "Continuar",
        pt_br: "Continuar",
        ru: "Продолжить",
    )
}

pub fn tr_perf_warn_cancel() -> &'static str {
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


// --- Studio Project Flow ---

pub fn tr_studio_source_original() -> &'static str {
    tr_lang!(
        en: "Original Discord",
        zh_tw: "Discord 原始介面",
        zh_cn: "Discord 原始界面",
        ja: "Discord 標準",
        ko: "Discord 기본",
        de: "Original-Discord",
        fr: "Discord d'origine",
        es: "Discord original",
        pt_br: "Discord original",
        ru: "Стандартный Discord",
    )
}

pub fn tr_studio_source_css() -> &'static str {
    tr_lang!(
        en: "Custom CSS",
        zh_tw: "自訂 CSS",
        zh_cn: "自定义 CSS",
        ja: "カスタム CSS",
        ko: "사용자 지정 CSS",
        de: "Eigenes CSS",
        fr: "CSS personnalisé",
        es: "CSS personalizado",
        pt_br: "CSS personalizado",
        ru: "Свой CSS",
    )
}

pub fn tr_studio_source_installed() -> &'static str {
    tr_lang!(
        en: "Installed Theme",
        zh_tw: "已安裝主題",
        zh_cn: "已安装主题",
        ja: "インストール済みテーマ",
        ko: "설치된 테마",
        de: "Installiertes Theme",
        fr: "Thème installé",
        es: "Tema instalado",
        pt_br: "Tema instalado",
        ru: "Установленная тема",
    )
}

pub fn tr_studio_project_title() -> &'static str {
    tr_lang!(
        en: "Create Theme Project",
        zh_tw: "建立自訂主題專案",
        zh_cn: "创建自定义主题项目",
        ja: "テーマプロジェクトを作成",
        ko: "테마 프로젝트 만들기",
        de: "Theme-Projekt erstellen",
        fr: "Créer un projet de thème",
        es: "Crear proyecto de tema",
        pt_br: "Criar projeto de tema",
        ru: "Создать проект темы",
    )
}

pub fn tr_studio_project_desc() -> &'static str {
    tr_lang!(
        en: "Start from scratch with Original Discord, write raw CSS, or copy an installed theme to edit safely.",
        zh_tw: "先建立專案後才能編輯或上傳背景。你可以從 Discord 原始介面開始、直接編輯 CSS，或複製已安裝的主題來修改。",
        zh_cn: "先创建项目后才能编辑或上传背景。你可以从 Discord 原始界面开始、直接编辑 CSS，或复制已安装的主题进行修改。",
        ja: "編集や背景アップロードの前にプロジェクトを作成してください。Discord 標準・CSS 編集・既存テーマのコピーから始められます。",
        ko: "편집이나 배경 업로드 전에 프로젝트를 만드세요. Discord 기본, CSS 직접 편집 또는 설치된 테마 복사로 시작할 수 있습니다.",
        de: "Erstelle zuerst ein Projekt, bevor du bearbeitest oder Medien hochlädst. Starte mit Original-Discord, eigenem CSS oder einem installierten Theme.",
        fr: "Créez d'abord un projet avant de modifier ou d'importer un arrière-plan. Partez de Discord d'origine, d'un CSS vierge ou d'un thème installé.",
        es: "Crea un proyecto antes de editar o subir fondos. Empieza desde Discord original, edita CSS o copia un tema instalado.",
        pt_br: "Crie um projeto antes de editar ou enviar fundos. Comece do Discord original, edite CSS ou copie um tema instalado.",
        ru: "Сначала создайте проект перед редактированием или загрузкой фона. Начните со стандартного Discord, CSS или установленной темы.",
    )
}

pub fn tr_studio_project_btn_original() -> &'static str {
    tr_lang!(
        en: "Start from Original Discord",
        zh_tw: "從 Discord 原始介面開始",
        zh_cn: "从 Discord 原始界面开始",
        ja: "Discord 標準から開始",
        ko: "Discord 기본에서 시작",
        de: "Mit Original-Discord starten",
        fr: "Partir de Discord d'origine",
        es: "Empezar desde Discord original",
        pt_br: "Começar do Discord original",
        ru: "Начать со стандартного Discord",
    )
}

pub fn tr_studio_project_btn_css() -> &'static str {
    tr_lang!(
        en: "Start with Blank CSS",
        zh_tw: "從空白 CSS 編輯開始",
        zh_cn: "从空白 CSS 编辑开始",
        ja: "空の CSS から編集",
        ko: "빈 CSS 편집으로 시작",
        de: "Mit leerem CSS starten",
        fr: "Partir d'un CSS vierge",
        es: "Empezar con CSS en blanco",
        pt_br: "Começar com CSS em branco",
        ru: "Начать с пустого CSS",
    )
}

pub fn tr_studio_project_installed_label() -> &'static str {
    tr_lang!(
        en: "Or start from an installed theme",
        zh_tw: "或使用已安裝的主題建立專案",
        zh_cn: "或使用已安装的主题创建项目",
        ja: "またはインストール済みテーマから作成",
        ko: "또는 설치된 테마로 프로젝트 생성",
        de: "Oder aus installiertem Theme starten",
        fr: "Ou partir d'un thème installé",
        es: "O empezar desde un tema instalado",
        pt_br: "Ou começar de um tema instalado",
        ru: "Или начать с установленной темы",
    )
}

pub fn tr_studio_project_installed_none() -> &'static str {
    tr_lang!(
        en: "No installed .theme.css or .pvtheme files found.",
        zh_tw: "目前沒有已安裝的 .theme.css 或 .pvtheme 檔案。",
        zh_cn: "当前没有已安装的 .theme.css 或 .pvtheme 文件。",
        ja: "インストール済みの .theme.css または .pvtheme が見つかりません。",
        ko: "설치된 .theme.css 또는 .pvtheme 파일이 없습니다.",
        de: "Keine installierten .theme.css- oder .pvtheme-Dateien gefunden.",
        fr: "Aucun fichier .theme.css ou .pvtheme installé trouvé.",
        es: "No se encontraron archivos .theme.css o .pvtheme instalados.",
        pt_br: "Nenhum arquivo .theme.css ou .pvtheme instalado encontrado.",
        ru: "Установленные файлы .theme.css или .pvtheme не найдены.",
    )
}

pub fn tr_studio_project_active(source: &str) -> String {
    tr_fmt!(
        en: "Active project: {source}",
        zh_tw: "目前專案來源：{source}",
        zh_cn: "当前项目来源：{source}",
        ja: "現在のプロジェクト：{source}",
        ko: "현재 프로젝트: {source}",
        de: "Aktives Projekt: {source}",
        fr: "Projet actif : {source}",
        es: "Proyecto activo: {source}",
        pt_br: "Projeto ativo: {source}",
        ru: "Активный проект: {source}",
        source = source
    )
}

pub fn tr_studio_project_close() -> &'static str {
    tr_lang!(
        en: "Close Project",
        zh_tw: "關閉專案",
        zh_cn: "关闭项目",
        ja: "プロジェクトを閉じる",
        ko: "프로젝트 닫기",
        de: "Projekt schließen",
        fr: "Fermer le projet",
        es: "Cerrar proyecto",
        pt_br: "Fechar projeto",
        ru: "Закрыть проект",
    )
}

pub fn tr_studio_project_open_css() -> &'static str {
    tr_lang!(
        en: "Edit theme.css",
        zh_tw: "編輯 theme.css",
        zh_cn: "编辑 theme.css",
        ja: "theme.css を編集",
        ko: "theme.css 편집",
        de: "theme.css bearbeiten",
        fr: "Modifier theme.css",
        es: "Editar theme.css",
        pt_br: "Editar theme.css",
        ru: "Редактировать theme.css",
    )
}

pub fn tr_studio_project_required() -> &'static str {
    tr_lang!(
        en: "Please create a Studio project first.",
        zh_tw: "請先建立自訂主題專案。",
        zh_cn: "请先创建自定义主题项目。",
        ja: "先にテーマプロジェクトを作成してください。",
        ko: "먼저 테마 프로젝트를 만들어 주세요.",
        de: "Bitte erstelle zuerst ein Studio-Projekt.",
        fr: "Veuillez d'abord créer un projet Studio.",
        es: "Crea primero un proyecto de Studio.",
        pt_br: "Crie primeiro um projeto no Studio.",
        ru: "Сначала создайте проект Studio.",
    )
}

pub fn tr_studio_project_created(source: &str) -> String {
    tr_fmt!(
        en: "Created project from: {source}",
        zh_tw: "已建立專案：{source}",
        zh_cn: "已创建项目：{source}",
        ja: "プロジェクトを作成しました：{source}",
        ko: "프로젝트 생성됨: {source}",
        de: "Projekt erstellt aus: {source}",
        fr: "Projet créé à partir de : {source}",
        es: "Proyecto creado desde: {source}",
        pt_br: "Projeto criado a partir de: {source}",
        ru: "Проект создан из: {source}",
        source = source
    )
}

pub fn tr_studio_project_closed() -> &'static str {
    tr_lang!(
        en: "Studio project closed.",
        zh_tw: "已關閉自訂主題專案。",
        zh_cn: "已关闭自定义主题项目。",
        ja: "プロジェクトを閉じました。",
        ko: "프로젝트가 닫혔습니다.",
        de: "Studio-Projekt geschlossen.",
        fr: "Projet Studio fermé.",
        es: "Proyecto Studio cerrado.",
        pt_br: "Projeto Studio fechado.",
        ru: "Проект Studio закрыт.",
    )
}

pub fn tr_studio_close_modal_title() -> &'static str {
    tr_lang!(
        en: "Unsaved Studio Changes",
        zh_tw: "未儲存的 Studio 變更",
        zh_cn: "未保存的 Studio 更改",
        ja: "未保存の Studio 変更",
        ko: "저장되지 않은 Studio 변경 사항",
        de: "Ungespeicherte Studio-Änderungen",
        fr: "Modifications Studio non enregistrées",
        es: "Cambios de Studio sin guardar",
        pt_br: "Alterações não salvas no Studio",
        ru: "Несохранённые изменения Studio",
    )
}

pub fn tr_studio_close_modal_body() -> &'static str {
    tr_lang!(
        en: "You have unsaved changes in your Theme Studio project. Save to the project folder before closing?",
        zh_tw: "您的 Theme Studio 專案有尚未儲存的變更。要在關閉前儲存到專案資料夾嗎？",
        zh_cn: "您的 Theme Studio 项目有尚未保存的更改。要在关闭前保存到项目文件夹吗？",
        ja: "Theme Studio プロジェクトに未保存の変更があります。閉じる前にプロジェクトフォルダへ保存しますか？",
        ko: "Theme Studio 프로젝트에 저장되지 않은 변경 사항이 있습니다. 닫기 전에 프로젝트 폴더에 저장할까요?",
        de: "Ihr Theme Studio-Projekt enthält ungespeicherte Änderungen. Vor dem Schließen im Projektordner speichern?",
        fr: "Votre projet Theme Studio contient des modifications non enregistrées. Enregistrer dans le dossier du projet avant de fermer ?",
        es: "Tu proyecto de Theme Studio tiene cambios sin guardar. ¿Guardar en la carpeta del proyecto antes de cerrar?",
        pt_br: "Seu projeto do Theme Studio tem alterações não salvas. Salvar na pasta do projeto antes de fechar?",
        ru: "В проекте Theme Studio есть несохранённые изменения. Сохранить в папку проекта перед закрытием?",
    )
}

pub fn tr_studio_close_save() -> &'static str {
    tr_lang!(
        en: "Save & Close",
        zh_tw: "儲存並關閉",
        zh_cn: "保存并关闭",
        ja: "保存して閉じる",
        ko: "저장 후 닫기",
        de: "Speichern & Schließen",
        fr: "Enregistrer et fermer",
        es: "Guardar y cerrar",
        pt_br: "Salvar e fechar",
        ru: "Сохранить и закрыть",
    )
}

pub fn tr_studio_close_discard() -> &'static str {
    tr_lang!(
        en: "Discard",
        zh_tw: "不儲存直接關閉",
        zh_cn: "不保存直接关闭",
        ja: "破棄して閉じる",
        ko: "저장 안 함",
        de: "Verwerfen",
        fr: "Ignorer",
        es: "Descartar",
        pt_br: "Descartar",
        ru: "Не сохранять",
    )
}

pub fn tr_studio_close_cancel() -> &'static str {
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

pub fn tr_studio_project_saved() -> &'static str {
    tr_lang!(
        en: "Studio project saved to workspace folder.",
        zh_tw: "已儲存 Studio 專案至工作區資料夾。",
        zh_cn: "已保存 Studio 项目至工作区文件夹。",
        ja: "Studio プロジェクトをワークスペースフォルダに保存しました。",
        ko: "Studio 프로젝트가 작업 영역 폴더에 저장되었습니다.",
        de: "Studio-Projekt im Arbeitsbereichsordner gespeichert.",
        fr: "Projet Studio enregistré dans le dossier de travail.",
        es: "Proyecto Studio guardado en la carpeta del espacio de trabajo.",
        pt_br: "Projeto Studio salvo na pasta do espaço de trabalho.",
        ru: "Проект Studio сохранён в папку рабочей области.",
    )
}

pub fn tr_studio_objects_title() -> &'static str {
    tr_lang!(
        en: "Per-Panel & Object Styling",
        zh_tw: "各區塊與物件獨立樣式",
        zh_cn: "各区域与对象独立样式",
        ja: "パネル・オブジェクト別スタイル",
        ko: "패널 및 개체별 스타일",
        de: "Bereichs- & Objekt-Styling",
        fr: "Style par panneau et objet",
        es: "Estilo por panel y objeto",
        pt_br: "Estilo por painel e objeto",
        ru: "Стиль панелей и объектов",
    )
}

pub fn tr_studio_objects_desc() -> &'static str {
    tr_lang!(
        en: "Customize background color, opacity, and border per Discord UI region.",
        zh_tw: "針對 Discord 各個介面區塊獨立設定背景色、透明度與邊框。",
        zh_cn: "针对 Discord 各个界面区域独立设置背景色、透明度与边框。",
        ja: "Discord の各 UI 領域ごとに背景色・不透明度・枠線を個別に調整できます。",
        ko: "Discord UI 영역별로 배경색, 불투명도 및 테두리를 개별 설정합니다.",
        de: "Hintergrundfarbe, Deckkraft und Rahmen pro Discord-Bereich anpassen.",
        fr: "Personnalisez la couleur de fond, l'opacité et la bordure par zone Discord.",
        es: "Personaliza el color de fondo, opacidad y borde por región de Discord.",
        pt_br: "Personalize cor de fundo, opacidade e borda por região do Discord.",
        ru: "Настройте цвет фона, прозрачность и рамку для каждой области Discord.",
    )
}

pub fn tr_studio_obj_name(idx: usize) -> &'static str {
    match idx {
        0 => tr_lang!(
            en: "Server List",
            zh_tw: "伺服器列表",
            zh_cn: "服务器列表",
            ja: "サーバー一覧",
            ko: "서버 목록",
            de: "Serverliste",
            fr: "Liste des serveurs",
            es: "Lista de servidores",
            pt_br: "Lista de servidores",
            ru: "Список серверов",
        ),
        1 => tr_lang!(
            en: "Channel Sidebar",
            zh_tw: "頻道側欄",
            zh_cn: "频道侧栏",
            ja: "チャンネル一覧",
            ko: "채널 사이드바",
            de: "Kanalleiste",
            fr: "Barre des salons",
            es: "Barra de canales",
            pt_br: "Barra de canais",
            ru: "Список каналов",
        ),
        2 => tr_lang!(
            en: "Chat Area",
            zh_tw: "聊天室主區",
            zh_cn: "聊天室主区",
            ja: "チャット領域",
            ko: "채팅 영역",
            de: "Chatbereich",
            fr: "Zone de discussion",
            es: "Área de chat",
            pt_br: "Área de chat",
            ru: "Область чата",
        ),
        3 => tr_lang!(
            en: "Member List",
            zh_tw: "成員列表",
            zh_cn: "成员列表",
            ja: "メンバー一覧",
            ko: "멤버 목록",
            de: "Mitgliederliste",
            fr: "Liste des membres",
            es: "Lista de miembros",
            pt_br: "Lista de membros",
            ru: "Список участников",
        ),
        4 => tr_lang!(
            en: "User Panel",
            zh_tw: "使用者面板",
            zh_cn: "用户面板",
            ja: "ユーザーパネル",
            ko: "사용자 패널",
            de: "Benutzerleiste",
            fr: "Panneau utilisateur",
            es: "Panel de usuario",
            pt_br: "Painel do usuário",
            ru: "Панель пользователя",
        ),
        5 => tr_lang!(
            en: "Messages & Cards",
            zh_tw: "訊息與卡片",
            zh_cn: "消息与卡片",
            ja: "メッセージ・カード",
            ko: "메시지 및 카드",
            de: "Nachrichten & Karten",
            fr: "Messages et cartes",
            es: "Mensajes y tarjetas",
            pt_br: "Mensagens e cartões",
            ru: "Сообщения и карточки",
        ),
        6 => tr_lang!(
            en: "Message Composer",
            zh_tw: "訊息輸入框",
            zh_cn: "消息输入框",
            ja: "メッセージ入力欄",
            ko: "메시지 입력창",
            de: "Nachrichteneingabe",
            fr: "Zone de saisie",
            es: "Cuadro de mensaje",
            pt_br: "Campo de mensagem",
            ru: "Поле ввода",
        ),
        7 => tr_lang!(
            en: "Header Bar",
            zh_tw: "頂部標題列",
            zh_cn: "顶部标题栏",
            ja: "ヘッダーバー",
            ko: "상단 헤더 바",
            de: "Kopfleiste",
            fr: "Barre d'en-tête",
            es: "Barra superior",
            pt_br: "Barra superior",
            ru: "Верхняя панель",
        ),
        8 => tr_lang!(
            en: "Modals & Popouts",
            zh_tw: "彈窗與浮層",
            zh_cn: "弹窗与浮层",
            ja: "モーダル・ポップアウト",
            ko: "모달 및 팝아웃",
            de: "Modale & Popouts",
            fr: "Modales et popouts",
            es: "Modales y ventanas",
            pt_br: "Modais e popouts",
            ru: "Модальные окна",
        ),
        9 => tr_lang!(
            en: "Buttons & Pills",
            zh_tw: "按鈕與標籤",
            zh_cn: "按钮与标签",
            ja: "ボタン・ピル",
            ko: "버튼 및 배지",
            de: "Schaltflächen",
            fr: "Boutons et pilules",
            es: "Botones y etiquetas",
            pt_br: "Botões e etiquetas",
            ru: "Кнопки и теги",
        ),
        10 => tr_lang!(
            en: "Reactions & Badges",
            zh_tw: "反應與徽章",
            zh_cn: "反应与徽章",
            ja: "リアクション・バッジ",
            ko: "반응 및 배지",
            de: "Reaktionen & Abzeichen",
            fr: "Réactions et badges",
            es: "Reacciones e insignias",
            pt_br: "Reações e selos",
            ru: "Реакции и значки",
        ),
        11 => tr_lang!(
            en: "Scrollbars",
            zh_tw: "捲軸滑塊",
            zh_cn: "滚动条",
            ja: "スクロールバー",
            ko: "스크롤바",
            de: "Bildlaufleisten",
            fr: "Barres de défilement",
            es: "Barras de desplazamiento",
            pt_br: "Barras de rolagem",
            ru: "Полосы прокрутки",
        ),
        12 => tr_lang!(
            en: "Voice & Calls",
            zh_tw: "語音通話區",
            zh_cn: "语音通话区",
            ja: "ボイス・通話",
            ko: "음성 및 통화",
            de: "Sprache & Anrufe",
            fr: "Voix et appels",
            es: "Voz y llamadas",
            pt_br: "Voz e chamadas",
            ru: "Голос и звонки",
        ),
        _ => tr_lang!(
            en: "Text & Links",
            zh_tw: "文字與連結",
            zh_cn: "文本与链接",
            ja: "テキスト・リンク",
            ko: "텍스트 및 링크",
            de: "Text & Links",
            fr: "Texte et liens",
            es: "Texto y enlaces",
            pt_br: "Texto e links",
            ru: "Текст и ссылки",
        ),
    }
}

pub fn tr_studio_obj_location(idx: usize) -> &'static str {
    match idx {
        0 => tr_lang!(
            en: "Far-left vertical server icon rail",
            zh_tw: "最左側的直式伺服器圖示列",
            zh_cn: "最左侧的竖向服务器图标栏",
            ja: "一番左のサーバーアイコン列",
            ko: "맨 왼쪽 서버 아이콘 레일",
            de: "Linke Server-Symbolleiste",
            fr: "Barre verticale des serveurs à gauche",
            es: "Barra vertical de servidores a la izquierda",
            pt_br: "Barra lateral de servidores à esquerda",
            ru: "Крайняя левая панель серверов",
        ),
        1 => tr_lang!(
            en: "Left DM / channel list column",
            zh_tw: "左側私訊與頻道列表欄",
            zh_cn: "左侧私信与频道列表栏",
            ja: "左の DM・チャンネル一覧",
            ko: "왼쪽 DM/채널 목록 열",
            de: "Linke DM-/Kanalliste",
            fr: "Colonne des salons et MP à gauche",
            es: "Columna de canales y MD a la izquierda",
            pt_br: "Coluna de canais e DMs à esquerda",
            ru: "Левая колонка каналов и ЛС",
        ),
        2 => tr_lang!(
            en: "Center chat / friends / main workspace",
            zh_tw: "中央聊天室、好友與主要內容區",
            zh_cn: "中央聊天室、好友与主内容区",
            ja: "中央のチャット・フレンド領域",
            ko: "중앙 채팅/친구 메인 영역",
            de: "Mittlerer Chat-/Hauptbereich",
            fr: "Zone centrale de discussion / amis",
            es: "Área central de chat / amigos",
            pt_br: "Área central de chat / amigos",
            ru: "Центральная область чата и друзей",
        ),
        3 => tr_lang!(
            en: "Right member list / activity wall",
            zh_tw: "右側成員列表與動態牆",
            zh_cn: "右侧成员列表与动态墙",
            ja: "右のメンバー一覧・アクティビティ",
            ko: "오른쪽 멤버 목록/활동 벽",
            de: "Rechte Mitgliederliste / Aktivität",
            fr: "Liste des membres / activité à droite",
            es: "Lista de miembros / actividad a la derecha",
            pt_br: "Lista de membros / atividades à direita",
            ru: "Правая панель участников и активности",
        ),
        4 => tr_lang!(
            en: "Bottom-left account avatar & voice controls",
            zh_tw: "左下角帳號頭像與語音控制面板",
            zh_cn: "左下角账号头像与语音控制面板",
            ja: "左下のアカウント・音声パネル",
            ko: "왼쪽 하단 계정/음성 패널",
            de: "Benutzerleiste unten links",
            fr: "Panneau de compte en bas à gauche",
            es: "Panel de cuenta inferior izquierdo",
            pt_br: "Painel de conta inferior esquerdo",
            ru: "Панель аккаунта слева внизу",
        ),
        5 => tr_lang!(
            en: "Message bubbles, embeds, cards & hover blocks",
            zh_tw: "訊息背景、內嵌預覽、卡片與懸停底色",
            zh_cn: "消息背景、嵌入预览、卡片与悬停底色",
            ja: "メッセージ・埋め込み・カード",
            ko: "메시지, 임베드, 카드 영역",
            de: "Nachrichten, Einbettungen & Karten",
            fr: "Messages, intégrations et cartes",
            es: "Mensajes, incrustados y tarjetas",
            pt_br: "Mensagens, embeds e cartões",
            ru: "Сообщения, встраивания и карточки",
        ),
        6 => tr_lang!(
            en: "Bottom message input bar & search fields",
            zh_tw: "底部訊息輸入框與搜尋欄位",
            zh_cn: "底部消息输入框与搜索栏",
            ja: "下部の入力欄・検索ボックス",
            ko: "하단 메시지 입력창 및 검색창",
            de: "Eingabeleiste & Suchfelder",
            fr: "Barre de saisie et recherche",
            es: "Cuadro de mensaje y búsqueda",
            pt_br: "Campo de mensagem e busca",
            ru: "Поле ввода сообщений и поиска",
        ),
        7 => tr_lang!(
            en: "Top channel title bar & window header",
            zh_tw: "頂部頻道標題列與視窗標頭",
            zh_cn: "顶部频道标题栏与窗口头部",
            ja: "上部のチャンネルヘッダー",
            ko: "상단 채널 제목 바 및 헤더",
            de: "Obere Kanal- und Fensterleiste",
            fr: "Barre de titre du salon en haut",
            es: "Barra superior del canal",
            pt_br: "Barra superior do canal",
            ru: "Верхняя панель заголовка канала",
        ),
        8 => tr_lang!(
            en: "Pop-up dialogs, menus & profile popouts",
            zh_tw: "彈出視窗、右鍵選單與個人資料浮層",
            zh_cn: "弹出窗口、右键菜单与个人资料浮层",
            ja: "モーダル・メニュー・ポップアウト",
            ko: "팝업 모달, 메뉴 및 프로필",
            de: "Dialoge, Menüs & Profil-Popouts",
            fr: "Dialogues, menus et profils",
            es: "Diálogos, menús y perfiles",
            pt_br: "Diálogos, menus e perfis",
            ru: "Модальные окна, меню и профили",
        ),
        9 => tr_lang!(
            en: "Action buttons, toggles, switches & pills",
            zh_tw: "按鈕、開關、核取方塊與膠囊標籤",
            zh_cn: "按钮、开关、复选框与胶囊标签",
            ja: "ボタン・スイッチ・タグ",
            ko: "버튼, 스위치, 토글 및 배지",
            de: "Schaltflächen, Schalter & Pills",
            fr: "Boutons, interrupteurs et badges",
            es: "Botones, interruptores y etiquetas",
            pt_br: "Botões, alternadores e pílulas",
            ru: "Кнопки, переключатели и теги",
        ),
        10 => tr_lang!(
            en: "Message emoji reactions & notification badges",
            zh_tw: "訊息表情反應與通知徽章",
            zh_cn: "消息表情反应与通知徽章",
            ja: "リアクション・通知バッジ",
            ko: "메시지 반응 및 알림 배지",
            de: "Reaktionen & Benachrichtigungs-Badges",
            fr: "Réactions et badges de notification",
            es: "Reacciones e insignias",
            pt_br: "Reações e emblemas",
            ru: "Реакции и значки уведомлений",
        ),
        11 => tr_lang!(
            en: "Scrollbar track & draggable thumb",
            zh_tw: "捲軸軌道與滑塊顏色",
            zh_cn: "滚动条轨道与滑块颜色",
            ja: "スクロールバーのトラックとつまみ",
            ko: "스크롤바 트랙 및 막대",
            de: "Bildlaufleisten-Spur & Griff",
            fr: "Piste et curseur de défilement",
            es: "Barra y control de desplazamiento",
            pt_br: "Trilho e barra de rolagem",
            ru: "Дорожка и ползунок прокрутки",
        ),
        12 => tr_lang!(
            en: "Voice/video call tiles & speaking ring",
            zh_tw: "語音／視訊通話格與說話外框",
            zh_cn: "语音/视频通话格与说话外框",
            ja: "通話タイル・発話リング",
            ko: "음성/영상 통화 타일",
            de: "Sprach-/Video-Kacheln",
            fr: "Tuiles vocales / vidéo",
            es: "Mosaicos de voz / video",
            pt_br: "Blocos de voz / vídeo",
            ru: "Плитки голоса и видео",
        ),
        _ => tr_lang!(
            en: "Global body text, muted text & hyperlinks",
            zh_tw: "全域主文字、次要文字與超連結",
            zh_cn: "全局主文本、次要文本与超链接",
            ja: "全体の本文・補助文字・リンク",
            ko: "전체 텍스트, 보조 텍스트 및 링크",
            de: "Text, Nebentext & Links",
            fr: "Texte principal, secondaire et liens",
            es: "Texto principal, secundario y enlaces",
            pt_br: "Texto principal, secundário e links",
            ru: "Основной текст, подписи и ссылки",
        ),
    }
}

pub fn tr_studio_obj_bg_color() -> &'static str {
    tr_lang!(
        en: "Panel Color",
        zh_tw: "區塊背景色",
        zh_cn: "区域背景色",
        ja: "背景色",
        ko: "패널 색상",
        de: "Hintergrundfarbe",
        fr: "Couleur du panneau",
        es: "Color del panel",
        pt_br: "Cor do painel",
        ru: "Цвет панели",
    )
}

pub fn tr_studio_obj_border_color() -> &'static str {
    tr_lang!(
        en: "Border Color",
        zh_tw: "邊框顏色",
        zh_cn: "边框颜色",
        ja: "枠線の色",
        ko: "테두리 색상",
        de: "Rahmenfarbe",
        fr: "Couleur de bordure",
        es: "Color del borde",
        pt_br: "Cor da borda",
        ru: "Цвет рамки",
    )
}

pub fn tr_studio_obj_opacity() -> &'static str {
    tr_lang!(
        en: "Panel Opacity",
        zh_tw: "區塊透明度",
        zh_cn: "区域透明度",
        ja: "パネル不透明度",
        ko: "패널 불투명도",
        de: "Bereichs-Deckkraft",
        fr: "Opacité du panneau",
        es: "Opacidad del panel",
        pt_br: "Opacidade do painel",
        ru: "Прозрачность панели",
    )
}

pub fn tr_studio_obj_border_opacity() -> &'static str {
    tr_lang!(
        en: "Border Opacity",
        zh_tw: "邊框透明度",
        zh_cn: "边框透明度",
        ja: "枠線不透明度",
        ko: "테두리 불투명도",
        de: "Rahmen-Deckkraft",
        fr: "Opacité de bordure",
        es: "Opacidad del borde",
        pt_br: "Opacidade da borda",
        ru: "Прозрачность рамки",
    )
}

pub fn tr_studio_obj_auto() -> &'static str {
    tr_lang!(
        en: "Auto",
        zh_tw: "自動",
        zh_cn: "自动",
        ja: "自動",
        ko: "자동",
        de: "Auto",
        fr: "Auto",
        es: "Auto",
        pt_br: "Auto",
        ru: "Авто",
    )
}

pub fn tr_studio_obj_reset() -> &'static str {
    tr_lang!(
        en: "Reset Region",
        zh_tw: "重設此區塊",
        zh_cn: "重置此区域",
        ja: "この領域をリセット",
        ko: "영역 초기화",
        de: "Bereich zurücksetzen",
        fr: "Réinitialiser la zone",
        es: "Restablecer región",
        pt_br: "Redefinir região",
        ru: "Сбросить область",
    )
}

pub fn tr_studio_default_project_prefix() -> &'static str {
    tr_lang!(
        en: "Untitled Project ",
        zh_tw: "未命名的專案",
        zh_cn: "未命名的项目",
        ja: "無題のプロジェクト",
        ko: "제목 없는 프로젝트",
        de: "Unbenanntes Projekt ",
        fr: "Projet sans titre ",
        es: "Proyecto sin título ",
        pt_br: "Projeto sem título ",
        ru: "Проект без названия ",
    )
}

pub fn tr_studio_obj_global() -> &'static str {
    tr_lang!(
        en: "Global Frame & Backdrop",
        zh_tw: "全域外框與背景",
        zh_cn: "全局边框与背景",
        ja: "全体フレーム・背景",
        ko: "전체 프레임 및 배경",
        de: "Rahmen & Hintergrund",
        fr: "Cadre & Arrière-plan",
        es: "Marco y fondo global",
        pt_br: "Quadro e fundo global",
        ru: "Общая рамка и фон",
    )
}

pub fn tr_studio_obj_accent_color() -> &'static str {
    tr_lang!(
        en: "Accent Color",
        zh_tw: "強調色",
        zh_cn: "强调色",
        ja: "アクセントカラー",
        ko: "강조 색상",
        de: "Akzentfarbe",
        fr: "Couleur d'accent",
        es: "Color de acento",
        pt_br: "Cor de destaque",
        ru: "Акцентный цвет",
    )
}

pub fn tr_studio_obj_text_color() -> &'static str {
    tr_lang!(
        en: "Text Color",
        zh_tw: "文字顏色",
        zh_cn: "文字颜色",
        ja: "文字色",
        ko: "텍스트 색상",
        de: "Textfarbe",
        fr: "Couleur du texte",
        es: "Color de texto",
        pt_br: "Cor do texto",
        ru: "Цвет текста",
    )
}

pub fn tr_studio_obj_accent_opacity() -> &'static str {
    tr_lang!(
        en: "Accent Opacity",
        zh_tw: "強調色透明度",
        zh_cn: "强调色透明度",
        ja: "アクセント不透明度",
        ko: "강조 불투명도",
        de: "Akzent-Deckkraft",
        fr: "Opacité d'accent",
        es: "Opacidad de acento",
        pt_br: "Opacidade de destaque",
        ru: "Прозрачность акцента",
    )
}

pub fn tr_studio_obj_text_opacity() -> &'static str {
    tr_lang!(
        en: "Text Opacity",
        zh_tw: "文字透明度",
        zh_cn: "文字透明度",
        ja: "文字不透明度",
        ko: "텍스트 불투명도",
        de: "Text-Deckkraft",
        fr: "Opacité du texte",
        es: "Opacidad de texto",
        pt_br: "Opacidade do texto",
        ru: "Прозрачность текста",
    )
}

pub fn tr_studio_project_new() -> &'static str {
    tr_lang!(
        en: "New Project",
        zh_tw: "新增專案",
        zh_cn: "新建项目",
        ja: "新規プロジェクト",
        ko: "새 프로젝트",
        de: "Neues Projekt",
        fr: "Nouveau projet",
        es: "Nuevo proyecto",
        pt_br: "Novo projeto",
        ru: "Новый проект",
    )
}

pub fn tr_studio_project_switch() -> &'static str {
    tr_lang!(
        en: "Switch Project",
        zh_tw: "切換專案",
        zh_cn: "切换项目",
        ja: "プロジェクト切替",
        ko: "프로젝트 전환",
        de: "Projekt wechseln",
        fr: "Changer de projet",
        es: "Cambiar proyecto",
        pt_br: "Trocar projeto",
        ru: "Сменить проект",
    )
}

pub fn tr_studio_project_rename() -> &'static str {
    tr_lang!(
        en: "Rename",
        zh_tw: "重新命名",
        zh_cn: "重命名",
        ja: "名前を変更",
        ko: "이름 변경",
        de: "Umbenennen",
        fr: "Renommer",
        es: "Renombrar",
        pt_br: "Renomear",
        ru: "Переименовать",
    )
}

pub fn tr_studio_project_save_name() -> &'static str {
    tr_lang!(
        en: "Save Name",
        zh_tw: "儲存名稱",
        zh_cn: "保存名称",
        ja: "名前を保存",
        ko: "이름 저장",
        de: "Namen speichern",
        fr: "Enregistrer le nom",
        es: "Guardar nombre",
        pt_br: "Salvar nome",
        ru: "Сохранить имя",
    )
}

pub fn tr_studio_project_export() -> &'static str {
    tr_lang!(
        en: "Export .pvtheme",
        zh_tw: "匯出 .pvtheme",
        zh_cn: "导出 .pvtheme",
        ja: ".pvtheme をエクスポート",
        ko: ".pvtheme 내보내기",
        de: ".pvtheme exportieren",
        fr: "Exporter .pvtheme",
        es: "Exportar .pvtheme",
        pt_br: "Exportar .pvtheme",
        ru: "Экспорт .pvtheme",
    )
}

pub fn tr_studio_project_saved_list() -> &'static str {
    tr_lang!(
        en: "Saved Studio Projects",
        zh_tw: "已儲存的 Studio 專案",
        zh_cn: "已保存的 Studio 项目",
        ja: "保存済みプロジェクト",
        ko: "저장된 Studio 프로젝트",
        de: "Gespeicherte Projekte",
        fr: "Projets Studio enregistrés",
        es: "Proyectos guardados",
        pt_br: "Projetos salvos",
        ru: "Сохранённые проекты",
    )
}

pub fn tr_studio_project_none_saved() -> &'static str {
    tr_lang!(
        en: "No saved Studio projects yet.",
        zh_tw: "尚無已儲存的 Studio 專案。",
        zh_cn: "尚无已保存的 Studio 项目。",
        ja: "保存済みのプロジェクトはまだありません。",
        ko: "저장된 Studio 프로젝트가 없습니다.",
        de: "Noch keine Studio-Projekte gespeichert.",
        fr: "Aucun projet Studio enregistré.",
        es: "Aún no hay proyectos de Studio guardados.",
        pt_br: "Nenhum projeto do Studio salvo ainda.",
        ru: "Сохранённых проектов Studio пока нет.",
    )
}

pub fn tr_studio_project_switched(name: &str) -> String {
    tr_fmt!(
        en: "Switched to project: {name}",
        zh_tw: "已切換至專案：{name}",
        zh_cn: "已切换至项目：{name}",
        ja: "プロジェクトを切り替えました：{name}",
        ko: "프로젝트로 전환됨: {name}",
        de: "Zu Projekt gewechselt: {name}",
        fr: "Projet activé : {name}",
        es: "Cambiado al proyecto: {name}",
        pt_br: "Alternado para o projeto: {name}",
        ru: "Переключено на проект: {name}",
        name = name
    )
}

pub fn tr_studio_project_renamed(name: &str) -> String {
    tr_fmt!(
        en: "Renamed project to: {name}",
        zh_tw: "已將專案重新命名為：{name}",
        zh_cn: "已将项目重命名为：{name}",
        ja: "プロジェクト名を変更しました：{name}",
        ko: "프로젝트 이름 변경됨: {name}",
        de: "Projekt umbenannt in: {name}",
        fr: "Projet renommé en : {name}",
        es: "Proyecto renombrado a: {name}",
        pt_br: "Projeto renomeado para: {name}",
        ru: "Проект переименован в: {name}",
        name = name
    )
}

pub fn tr_studio_project_deleted() -> &'static str {
    tr_lang!(
        en: "Project deleted.",
        zh_tw: "已刪除專案。",
        zh_cn: "已删除项目。",
        ja: "プロジェクトを削除しました。",
        ko: "프로젝트가 삭제되었습니다.",
        de: "Projekt gelöscht.",
        fr: "Projet supprimé.",
        es: "Proyecto eliminado.",
        pt_br: "Projeto excluído.",
        ru: "Проект удалён.",
    )
}

pub fn tr_studio_project_non_editable_badge() -> &'static str {
    tr_lang!(
        en: "Non-editable",
        zh_tw: "不可編輯",
        zh_cn: "不可编辑",
        ja: "編集不可",
        ko: "편집 불가",
        de: "Nicht bearbeitbar",
        fr: "Non modifiable",
        es: "No editable",
        pt_br: "Não editável",
        ru: "Не редактируется",
    )
}

pub fn tr_studio_project_non_editable_title() -> &'static str {
    tr_lang!(
        en: "Non-editable Project",
        zh_tw: "不可編輯的專案",
        zh_cn: "不可编辑的项目",
        ja: "編集不可のプロジェクト",
        ko: "편집할 수 없는 프로젝트",
        de: "Nicht bearbeitbares Projekt",
        fr: "Projet non modifiable",
        es: "Proyecto no editable",
        pt_br: "Projeto não editável",
        ru: "Не редактируемый проект",
    )
}

pub fn tr_studio_project_non_editable_desc() -> &'static str {
    tr_lang!(
        en: "This project cannot be edited, so it was not switched to. It is shown here in read-only mode.",
        zh_tw: "此專案無法編輯，因此不會切換過去；目前以唯讀方式顯示。",
        zh_cn: "此项目无法编辑，因此不会切换过去；当前以只读方式显示。",
        ja: "このプロジェクトは編集できないため切り替えず、読み取り専用で表示しています。",
        ko: "이 프로젝트는 편집할 수 없어 전환하지 않았으며 읽기 전용으로 표시합니다.",
        de: "Dieses Projekt kann nicht bearbeitet werden und wurde daher nicht geöffnet. Es wird schreibgeschützt angezeigt.",
        fr: "Ce projet ne peut pas être modifié et n'a donc pas été activé. Il est affiché en lecture seule.",
        es: "Este proyecto no se puede editar, por lo que no se cambió a él. Se muestra en modo de solo lectura.",
        pt_br: "Este projeto não pode ser editado, por isso não foi ativado. Ele é exibido em modo somente leitura.",
        ru: "Этот проект нельзя редактировать, поэтому переключение не выполнено. Он показан только для чтения.",
    )
}

pub fn tr_studio_project_non_editable_status(name: &str) -> String {
    tr_fmt!(
        en: "Cannot edit project: {name} (shown as non-editable)",
        zh_tw: "無法編輯專案：{name}（已顯示為不可編輯）",
        zh_cn: "无法编辑项目：{name}（已显示为不可编辑）",
        ja: "プロジェクトを編集できません：{name}（編集不可として表示）",
        ko: "프로젝트를 편집할 수 없음: {name} (편집 불가로 표시)",
        de: "Projekt kann nicht bearbeitet werden: {name} (als nicht bearbeitbar angezeigt)",
        fr: "Impossible de modifier le projet : {name} (affiché comme non modifiable)",
        es: "No se puede editar el proyecto: {name} (mostrado como no editable)",
        pt_br: "Não é possível editar o projeto: {name} (exibido como não editável)",
        ru: "Невозможно редактировать проект: {name} (показан как не редактируемый)",
        name = name
    )
}

pub fn tr_studio_project_non_editable_locked() -> &'static str {
    tr_lang!(
        en: "This is a non-editable project. Return before editing other projects.",
        zh_tw: "這是不可編輯的專案，請先返回再編輯其他專案。",
        zh_cn: "这是不可编辑的项目，请先返回再编辑其他项目。",
        ja: "これは編集不可のプロジェクトです。戻ってから他のプロジェクトを編集してください。",
        ko: "편집할 수 없는 프로젝트입니다. 돌아간 후 다른 프로젝트를 편집하세요.",
        de: "Dies ist ein nicht bearbeitbares Projekt. Kehre zurück, bevor du andere Projekte bearbeitest.",
        fr: "Ce projet n'est pas modifiable. Revenez en arrière avant de modifier d'autres projets.",
        es: "Este es un proyecto no editable. Vuelve antes de editar otros proyectos.",
        pt_br: "Este é um projeto não editável. Volte antes de editar outros projetos.",
        ru: "Это не редактируемый проект. Вернитесь, прежде чем редактировать другие проекты.",
    )
}

pub fn tr_studio_project_non_editable_invalid_id() -> &'static str {
    tr_lang!(
        en: "The project identifier is invalid or points outside the project folder.",
        zh_tw: "專案識別碼無效，或指向專案資料夾之外。",
        zh_cn: "项目标识符无效，或指向项目文件夹之外。",
        ja: "プロジェクト識別子が無効、またはプロジェクトフォルダの外を指しています。",
        ko: "프로젝트 식별자가 잘못되었거나 프로젝트 폴더 밖을 가리킵니다.",
        de: "Die Projektkennung ist ungültig oder verweist außerhalb des Projektordners.",
        fr: "L'identifiant du projet est invalide ou pointe en dehors du dossier du projet.",
        es: "El identificador del proyecto no es válido o apunta fuera de la carpeta del proyecto.",
        pt_br: "O identificador do projeto é inválido ou aponta para fora da pasta do projeto.",
        ru: "Идентификатор проекта недействителен или указывает за пределы папки проекта.",
    )
}

pub fn tr_studio_project_non_editable_missing_folder() -> &'static str {
    tr_lang!(
        en: "The project folder is missing or unreadable.",
        zh_tw: "找不到專案資料夾，或無法讀取。",
        zh_cn: "找不到项目文件夹，或无法读取。",
        ja: "プロジェクトフォルダが見つからないか、読み取れません。",
        ko: "프로젝트 폴더가 없거나 읽을 수 없습니다.",
        de: "Der Projektordner fehlt oder ist nicht lesbar.",
        fr: "Le dossier du projet est introuvable ou illisible.",
        es: "La carpeta del proyecto no existe o no se puede leer.",
        pt_br: "A pasta do projeto está ausente ou não pode ser lida.",
        ru: "Папка проекта отсутствует или недоступна для чтения.",
    )
}

pub fn tr_studio_project_non_editable_invalid_source() -> &'static str {
    tr_lang!(
        en: "The project uses an unsupported or missing source type.",
        zh_tw: "專案使用了不支援或缺少的來源類型。",
        zh_cn: "项目使用了不支持或缺少的来源类型。",
        ja: "プロジェクトのソース種類が未対応、または欠落しています。",
        ko: "프로젝트에 지원되지 않거나 누락된 소스 유형이 사용되었습니다.",
        de: "Das Projekt verwendet einen nicht unterstützten oder fehlenden Quelltyp.",
        fr: "Le projet utilise un type de source non pris en charge ou manquant.",
        es: "El proyecto usa un tipo de origen no compatible o ausente.",
        pt_br: "O projeto usa um tipo de origem não suportado ou ausente.",
        ru: "В проекте используется неподдерживаемый или отсутствующий тип источника.",
    )
}

pub fn tr_studio_project_non_editable_unavailable() -> &'static str {
    tr_lang!(
        en: "The project files could not be opened for editing.",
        zh_tw: "無法開啟專案檔案進行編輯。",
        zh_cn: "无法打开项目文件进行编辑。",
        ja: "プロジェクトファイルを編集用に開けませんでした。",
        ko: "편집을 위해 프로젝트 파일을 열 수 없습니다.",
        de: "Die Projektdateien konnten nicht zum Bearbeiten geöffnet werden.",
        fr: "Les fichiers du projet n'ont pas pu être ouverts pour modification.",
        es: "No se pudieron abrir los archivos del proyecto para editar.",
        pt_br: "Não foi possível abrir os arquivos do projeto para edição.",
        ru: "Не удалось открыть файлы проекта для редактирования.",
    )
}

pub fn tr_studio_project_non_editable_packaged() -> &'static str {
    tr_lang!(
        en: "Packaged .pvtheme themes are read-only. Unpack the .pvtheme into a project to edit it.",
        zh_tw: "已打包的 .pvtheme 為唯讀，需解包成專案後才能編輯。",
        zh_cn: "已打包的 .pvtheme 为只读，需解包为项目后才能编辑。",
        ja: "パッケージ済みの .pvtheme は読み取り専用です。編集するにはプロジェクトへ展開してください。",
        ko: "패키지된 .pvtheme는 읽기 전용입니다. 편집하려면 프로젝트로 압축을 해제하세요.",
        de: "Gepackte .pvtheme-Dateien sind schreibgeschützt. Entpacke sie zum Bearbeiten in ein Projekt.",
        fr: "Les fichiers .pvtheme compressés sont en lecture seule. Décompressez-les dans un projet pour les modifier.",
        es: "Los archivos .pvtheme empaquetados son de solo lectura. Desempaquétalos en un proyecto para editarlos.",
        pt_br: "Arquivos .pvtheme empacotados são somente leitura. Extraia o .pvtheme em um projeto para editá-lo.",
        ru: "Упакованные файлы .pvtheme доступны только для чтения. Распакуйте .pvtheme в проект, чтобы редактировать.",
    )
}

pub fn tr_studio_project_back() -> &'static str {
    tr_lang!(
        en: "Back",
        zh_tw: "返回",
        zh_cn: "返回",
        ja: "戻る",
        ko: "뒤로",
        de: "Zurück",
        fr: "Retour",
        es: "Volver",
        pt_br: "Voltar",
        ru: "Назад",
    )
}

pub fn tr_studio_project_delete_btn() -> &'static str {
    tr_lang!(
        en: "Delete Project",
        zh_tw: "刪除專案",
        zh_cn: "删除项目",
        ja: "プロジェクトを削除",
        ko: "프로젝트 삭제",
        de: "Projekt löschen",
        fr: "Supprimer le projet",
        es: "Eliminar proyecto",
        pt_br: "Excluir projeto",
        ru: "Удалить проект",
    )
}

pub fn tr_ts_picker_title() -> &'static str {
    tr_lang!(
        en: "Timestamp Picker",
        zh_tw: "時間戳記選擇器",
        zh_cn: "时间戳选择器",
        ja: "タイムスタンプピッカー",
        ko: "타임스탬프 선택기",
        de: "Zeitstempel-Auswahl",
        fr: "Sélecteur d'horodatage",
        es: "Selector de marca de tiempo",
        pt_br: "Seletor de carimbo de data/hora",
        ru: "Выбор временной метки",
    )
}

pub fn tr_ts_picker_presets() -> &'static str {
    tr_lang!(
        en: "Quick Presets",
        zh_tw: "快速預設",
        zh_cn: "快速预设",
        ja: "クイックプリセット",
        ko: "빠른 프리셋",
        de: "Schnellauswahl",
        fr: "Préréglages rapides",
        es: "Preajustes rápidos",
        pt_br: "Predefinições rápidas",
        ru: "Быстрый выбор",
    )
}

pub fn tr_ts_picker_adjust() -> &'static str {
    tr_lang!(
        en: "Adjust Time",
        zh_tw: "微調時間",
        zh_cn: "微调时间",
        ja: "時間調整",
        ko: "시간 조정",
        de: "Zeit anpassen",
        fr: "Ajuster l'heure",
        es: "Ajustar hora",
        pt_br: "Ajustar horário",
        ru: "Настройка времени",
    )
}

pub fn tr_ts_picker_format() -> &'static str {
    tr_lang!(
        en: "Format Style",
        zh_tw: "顯示格式",
        zh_cn: "显示格式",
        ja: "表示形式",
        ko: "표시 형식",
        de: "Anzeigeformat",
        fr: "Format d'affichage",
        es: "Formato",
        pt_br: "Formato",
        ru: "Формат",
    )
}

pub fn tr_ts_picker_now() -> &'static str {
    tr_lang!(
        en: "Now",
        zh_tw: "現在",
        zh_cn: "现在",
        ja: "現在",
        ko: "현재",
        de: "Jetzt",
        fr: "Maintenant",
        es: "Ahora",
        pt_br: "Agora",
        ru: "Сейчас",
    )
}

pub fn tr_ts_picker_copy() -> &'static str {
    tr_lang!(
        en: "Copy Timestamp",
        zh_tw: "複製時間戳記",
        zh_cn: "复制时间戳",
        ja: "タイムスタンプをコピー",
        ko: "타임스탬프 복사",
        de: "Zeitstempel kopieren",
        fr: "Copier l'horodatage",
        es: "Copiar marca de tiempo",
        pt_br: "Copiar carimbo",
        ru: "Копировать метку",
    )
}

pub fn tr_ts_picker_copied() -> &'static str {
    tr_lang!(
        en: "Copied to Clipboard!",
        zh_tw: "已複製到剪貼簿！",
        zh_cn: "已复制到剪贴板！",
        ja: "クリップボードにコピーしました！",
        ko: "클립보드에 복사되었습니다!",
        de: "In die Zwischenablage kopiert!",
        fr: "Copié dans le presse-papiers !",
        es: "¡Copiado al portapapeles!",
        pt_br: "Copiado para a área de transferência!",
        ru: "Скопировано в буфер обмена!",
    )
}

pub fn tr_ts_fmt_label(fmt: char) -> &'static str {
    match fmt {
        't' => tr_lang!(
            en: "Short Time",
            zh_tw: "短時間",
            zh_cn: "短时间",
            ja: "短い時刻",
            ko: "짧은 시간",
            de: "Kurze Zeit",
            fr: "Heure courte",
            es: "Hora corta",
            pt_br: "Hora curta",
            ru: "Короткое время",
        ),
        'T' => tr_lang!(
            en: "Long Time",
            zh_tw: "長時間（含秒）",
            zh_cn: "长时间（含秒）",
            ja: "長い時刻",
            ko: "긴 시간",
            de: "Lange Zeit",
            fr: "Heure longue",
            es: "Hora larga",
            pt_br: "Hora longa",
            ru: "Длинное время",
        ),
        'd' => tr_lang!(
            en: "Short Date",
            zh_tw: "短日期",
            zh_cn: "短日期",
            ja: "短い日付",
            ko: "짧은 날짜",
            de: "Kurzes Datum",
            fr: "Date courte",
            es: "Fecha corta",
            pt_br: "Data curta",
            ru: "Короткая дата",
        ),
        'D' => tr_lang!(
            en: "Long Date",
            zh_tw: "長日期",
            zh_cn: "长日期",
            ja: "長い日付",
            ko: "긴 날짜",
            de: "Langes Datum",
            fr: "Date longue",
            es: "Fecha larga",
            pt_br: "Data longa",
            ru: "Длинная дата",
        ),
        'f' => tr_lang!(
            en: "Short Date/Time",
            zh_tw: "短日期與時間",
            zh_cn: "短日期与时间",
            ja: "短い日時",
            ko: "짧은 날짜/시간",
            de: "Kurzes Datum/Zeit",
            fr: "Date/heure courte",
            es: "Fecha/hora corta",
            pt_br: "Data/hora curta",
            ru: "Короткие дата и время",
        ),
        'F' => tr_lang!(
            en: "Long Date/Time",
            zh_tw: "完整日期與時間",
            zh_cn: "完整日期与时间",
            ja: "長い日時",
            ko: "긴 날짜/시간",
            de: "Langes Datum/Zeit",
            fr: "Date/heure longue",
            es: "Fecha/hora larga",
            pt_br: "Data/hora longa",
            ru: "Полные дата и время",
        ),
        _ => tr_lang!(
            en: "Relative",
            zh_tw: "相對時間",
            zh_cn: "相对时间",
            ja: "相対時間",
            ko: "상대 시간",
            de: "Relativ",
            fr: "Relatif",
            es: "Relativo",
            pt_br: "Relativo",
            ru: "Относительное время",
        ),
    }
}
