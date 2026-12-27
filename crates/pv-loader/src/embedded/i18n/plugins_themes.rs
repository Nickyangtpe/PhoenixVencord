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

