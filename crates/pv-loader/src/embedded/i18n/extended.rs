//! Extended localized strings, context menus, common buttons, and click-dispatch dialogs.

use super::*;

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

