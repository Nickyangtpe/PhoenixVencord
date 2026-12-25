//! Localized strings for MCP handlers and status messages.

use super::*;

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

