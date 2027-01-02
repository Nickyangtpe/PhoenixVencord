//! 10-language localization for built-in plugins, settings, actions,
//! context menus, modals, and notifications.
//!
//! Generated from validated translation tables; UTF-8 strings are stored
//! directly and selected via `pv_core::i18n::current_lang()`.

use pv_core::i18n::current_lang;
use std::fmt::Display;

type LocaleRow = [&'static str; 10];

#[inline]
fn pick(row: &LocaleRow) -> &'static str {
    row[current_lang() as usize]
}

pub fn plugin_name(plugin_id: &str, fallback: &'static str) -> &'static str {
    let row: Option<&LocaleRow> = match plugin_id {
        "alwaysAnimate" => Some(&["AlwaysAnimate", "永遠播放動畫", "始终播放动画", "常にアニメーション", "항상 애니메이션", "Immer animieren", "Toujours animé", "Siempre animar", "Sempre animar", "Всегда анимировать"]),
        "anonymiseFileNames" => Some(&["AnonymiseFileNames", "匿名化檔案名稱", "匿名化文件名", "ファイル名を匿名化", "파일 이름 익명화", "Dateinamen anonymisieren", "Anonymiser les noms de fichiers", "Anonimizar nombres de archivo", "Anonimizar nomes de arquivos", "Анонимизация имён файлов"]),
        "autoDndWhilePlaying" => Some(&["AutoDNDWhilePlaying", "遊戲時自動勿擾", "游戏时自动勿扰", "プレイ中自動DND", "게임 중 자동 방해 금지", "Auto-DND beim Spielen", "DND auto en jeu", "No molestar automático al jugar", "Não perturbe automático ao jogar", "Авто-Не беспокоить в играх"]),
        "clearURLs" => Some(&["ClearURLs", "清除URL", "清除URL", "URLをクリア", "URL 정리", "URLs bereinigen", "Nettoyer les URL", "Limpiar URL", "Limpar URLs", "Очистка URL"]),
        "copyUserUrls" => Some(&["CopyUserURLs", "複製使用者URL", "复制用户URL", "ユーザーURLをコピー", "사용자 URL 복사", "Benutzer-URLs kopieren", "Copier les URL utilisateur", "Copiar URL de usuario", "Copiar URLs do usuário", "Копировать URL пользователя"]),
        "customCommands" => Some(&["CustomCommands", "自訂指令", "自定义命令", "カスタムコマンド", "사용자 지정 명령어", "Benutzerdefinierte Befehle", "Commandes personnalisées", "Comandos personalizados", "Comandos personalizados", "Пользовательские команды"]),
        "customIdle" => Some(&["CustomIdle", "自訂閒置時間", "自定义闲置时间", "カスタム退席時間", "사용자 지정 자리 비움", "Benutzerdefiniertes Idle", "Inactivité personnalisée", "Inactividad personalizada", "Ausência personalizada", "Настраиваемый простой"]),
        "customRPC" => Some(&["CustomRPC", "CustomRPC", "CustomRPC", "CustomRPC", "CustomRPC", "CustomRPC", "CustomRPC", "CustomRPC", "CustomRPC", "CustomRPC"]),
        "disableCallIdle" => Some(&["DisableCallIdle", "停用通話閒置", "禁用通话空闲", "通話アイドル無効化", "통화 유휴 비활성화", "Anruf-Leerlauf deaktivieren", "Désactiver l'inactivité d'appel", "Desactivar inactividad de llamada", "Desativar inatividade de chamada", "Отключить простой в звонке"]),
        "experiments" => Some(&["Experiments", "實驗功能", "实验功能", "実験機能", "실험 기능", "Experimente", "Expériences", "Experimentos", "Experimentos", "Эксперименты"]),
        "fakeNitro" => Some(&["FakeNitro", "偽造 Nitro", "伪造 Nitro", "偽 Nitro", "가짜 Nitro", "Fake-Nitro", "Faux Nitro", "Nitro falso", "Nitro falso", "Поддельный Nitro"]),
        "fakeProfileThemes" => Some(&["FakeProfileThemes", "假個人資料主題", "假个人资料主题", "偽プロフィールテーマ", "가짜 프로필 테마", "Fake-Profil-Designs", "Faux thèmes de profil", "Temas falsos de perfil", "Temas falsos de perfil", "Фейковые темы профиля"]),
        "fixImagesQuality" => Some(&["FixImagesQuality", "修正圖片品質", "修复图片质量", "画像品質を修正", "이미지 품질 수정", "Bildqualität reparieren", "Corriger la qualité des images", "Corregir calidad de imágenes", "Corrigir qualidade das imagens", "Исправить качество изображений"]),
        "forceOwnerCrown" => Some(&["ForceOwnerCrown", "強制顯示擁有者皇冠", "强制显示所有者皇冠", "オーナー王冠を強制表示", "소유자 왕관 강제 표시", "Besitzerkrone erzwingen", "Forcer la couronne du propriétaire", "Forzar corona de propietario", "Forçar coroa do proprietário", "Принудительно показывать корону владельца"]),
        "gameActivityToggle" => Some(&["GameActivityToggle", "切換遊戲動態", "切换游戏动态", "ゲームアクティビティ切替", "게임 활동 전환", "Spielaktivität umschalten", "Basculer l'activité de jeu", "Alternar actividad de juego", "Alternar atividade de jogo", "Переключение игровой активности"]),
        "hideAttachments" => Some(&["HideMedia", "隱藏媒體", "隐藏媒体", "メディアを隠す", "미디어 숨기기", "Medien ausblenden", "Masquer les médias", "Ocultar medios", "Ocultar mídia", "Скрыть медиа"]),
        "iLoveSpam" => Some(&["iLoveSpam", "我愛垃圾訊息", "我爱垃圾信息", "スパム大好き", "스팸 사랑", "Ich liebe Spam", "J'aime le spam", "Amo el spam", "Amo spam", "Люблю спам"]),
        "ignoreActivities" => Some(&["IgnoreActivities", "忽略動態", "忽略动态", "アクティビティを無視", "활동 무시", "Aktivitäten ignorieren", "Ignorer les activités", "Ignorar actividades", "Ignorar atividades", "Игнорировать активности"]),
        "messageLogger" => Some(&["MessageLogger", "MessageLogger", "MessageLogger", "MessageLogger", "MessageLogger", "MessageLogger", "MessageLogger", "MessageLogger", "MessageLogger", "MessageLogger"]),
        "newGuildSettings" => Some(&["NewGuildSettings", "新伺服器設定", "新服务器设置", "新規サーバー設定", "새 서버 설정", "Neue Server-Einstellungen", "Paramètres des nouveaux serveurs", "Ajustes de nuevos servidores", "Configurações de novos servidores", "Настройки новых серверов"]),
        "noBlockedMessages" => Some(&["NoBlockedMessages", "封鎖訊息隱藏", "屏蔽消息隐藏", "ブロックメッセージ非表示", "차단 메시지 숨기기", "Blockierte Nachrichten ausblenden", "Masquer les messages bloqués", "Ocultar mensajes bloqueados", "Ocultar mensagens bloqueadas", "Скрытие заблокированных сообщений"]),
        "noOnboardingDelay" => Some(&["NoOnboardingDelay", "略過新手導覽延遲", "跳过新手引导延迟", "オンボーディング遅延なし", "온보딩 지연 없음", "Keine Onboarding-Verzögerung", "Sans délai d'intégration", "Sin retraso de bienvenida", "Sem atraso de integração", "Без задержки онбординга"]),
        "noPendingCount" => Some(&["NoPendingCount", "不顯示待處理好友邀請數", "不显示待处理好友请求数", "保留中フレンドリクエスト数を非表示", "대기 친구 요청 수 숨기기", "Ausstehende Freundschaftsanfragen ausblenden", "Masquer les demandes d'ami en attente", "Ocultar solicitudes de amistad pendientes", "Ocultar pedidos de amizade pendentes", "Скрыть ожидающие запросы в друзья"]),
        "noProfileThemes" => Some(&["NoProfileThemes", "無個人檔案主題", "无个人资料主题", "プロフィールテーマなし", "프로필 테마 없음", "Keine Profilthemen", "Aucun thème de profil", "Sin temas de perfil", "Sem temas de perfil", "Без тем профиля"]),
        "noReplyMention" => Some(&["NoReplyMention", "回覆不提及", "回复不提及", "返信メンションなし", "답장 멘션 없음", "Kein Antwort-Ping", "Pas de mention en réponse", "Sin mención al responder", "Sem menção ao responder", "Без упоминания при ответе"]),
        "noServerEmojis" => Some(&["NoServerEmojis", "無伺服器表情符號", "无服务器表情符号", "サーバー絵文字なし", "서버 이모지 없음", "Keine Server-Emojis", "Aucun émoji de serveur", "Sin emojis del servidor", "Sem emojis do servidor", "Без эмодзи сервера"]),
        "noTrack" => Some(&["NoTrack", "不追蹤", "不追踪", "追跡なし", "추적 없음", "Kein Tracking", "Aucun suivi", "Sin rastreo", "Sem rastreamento", "Без отслеживания"]),
        "noTypingAnimation" => Some(&["NoTypingAnimation", "無輸入動畫", "无输入动画", "入力中アニメーションなし", "입력 중 애니메이션 없음", "Keine Tipp-Animation", "Aucune animation de saisie", "Sin animación de escritura", "Sem animação de digitação", "Без анимации набора"]),
        "onePingPerDM" => Some(&["OnePingPerDM", "每個私訊僅一次通知", "每个私信仅一次通知", "DMごとに1回の通知", "DM당 한 번 알림", "Ein Ping pro DM", "Un seul ping par DM", "Un aviso por MD", "Um ping por DM", "Одно уведомление на ЛС"]),
        "pauseInvitesForever" => Some(&["PauseInvitesForever", "永久暫停邀請", "永久暂停邀请", "招待を永久に一時停止", "초대 영구 일시중지", "Einladungen dauerhaft pausieren", "Mettre les invitations en pause pour toujours", "Pausar invitaciones para siempre", "Pausar convites para sempre", "Навсегда приостановить приглашения"]),
        "relationshipNotifier" => Some(&["RelationshipNotifier", "關係通知器", "关系通知器", "リレーション通知", "관계 알림", "Beziehungs-Notifier", "Notificateur de relations", "Notificador de relaciones", "Notificador de relações", "Уведомления о связях"]),
        "sendTimestamps" => Some(&["SendTimestamps", "傳送時間戳", "发送时间戳", "タイムスタンプ送信", "타임스탬프 전송", "Zeitstempel senden", "Envoyer horodatages", "Enviar marcas de tiempo", "Enviar carimbos de data/hora", "Отправка меток времени"]),
        "showHiddenChannels" => Some(&["ShowHiddenChannels", "顯示隱藏頻道", "显示隐藏频道", "非表示チャンネルを表示", "숨겨진 채널 표시", "Versteckte Kanäle anzeigen", "Afficher les salons cachés", "Mostrar canales ocultos", "Mostrar canais ocultos", "Показ скрытых каналов"]),
        "silentMessageToggle" => Some(&["SilentMessageToggle", "靜音訊息切換", "静默消息切换", "サイレントメッセージ切替", "조용한 메시지 전환", "Leise-Nachricht-Schalter", "Bascule message silencieux", "Alternar mensaje silencioso", "Alternar mensagem silenciosa", "Переключатель тихих сообщений"]),
        "silentTyping" => Some(&["SilentTyping", "靜音輸入中", "静默输入中", "入力中を非表示", "입력 중 숨기기", "Stumm tippen", "Saisie silencieuse", "Escritura silenciosa", "Digitando em silêncio", "Скрыть набор текста"]),
        "spotifyCrack" => Some(&["SpotifyCrack", "Spotify 解鎖", "Spotify 解锁", "Spotify 改造", "Spotify 크랙", "Spotify-Knacker", "Craquage Spotify", "Desbloqueo de Spotify", "Desbloqueio do Spotify", "Взлом Spotify"]),
        "streamerModeOnStream" => Some(&["StreamerModeOnStream", "串流自動實況主模式", "直播自动主播模式", "配信時ストリーマーモード", "방송 시 스트리머 모드", "Streamer-Modus beim Streamen", "Mode streamer en direct", "Modo streamer al transmitir", "Modo Streamer ao Transmitir", "Режим стримера при трансляции"]),
        "superReactionTweaks" => Some(&["SuperReactionTweaks", "超級反應微調", "超级反应微调", "スーパーリアクション調整", "슈퍼 반응 조정", "Super-Reaktions-Optimierungen", "Ajustements des super réactions", "Ajustes de superreacciones", "Ajustes de Super Reações", "Настройки суперреакций"]),
        "textReplace" => Some(&["TextReplace", "文字取代", "文本替换", "テキスト置換", "텍스트 바꾸기", "Textersetzung", "Remplacement de texte", "Reemplazo de texto", "Substituição de Texto", "Замена текста"]),
        "unindent" => Some(&["Unindent", "取消程式碼縮排", "取消代码缩进", "インデント解除", "들여쓰기 제거", "Einrückung entfernen", "Désindenter", "Quitar sangría", "Remover Indentação", "Убрать отступы"]),
        "unsuppressEmbeds" => Some(&["UnsuppressEmbeds", "顯示隱藏嵌入內容", "显示隐藏嵌入内容", "埋め込みの非表示解除", "임베드 숨김 해제", "Einbettungen einblenden", "Réafficher les intégrations", "Mostrar incrustaciones", "Reexibir Incorporações", "Показать скрытые вложения"]),
        "validReply" => Some(&["ValidReply", "有效回覆修復", "有效回复修复", "有効な返信の修復", "유효한 답장 복구", "Gültige Antworten", "Réponse valide", "Respuesta válida", "Resposta Válida", "Корректные ответы"]),
        "validUser" => Some(&["ValidUser", "有效使用者修復", "有效用户修复", "有効なユーザー修復", "유효한 사용자 복구", "Gültige Benutzer", "Utilisateur valide", "Usuario válido", "Usuário Válido", "Корректный пользователь"]),
        "reverseImageSearch" => Some(&["ReverseImageSearch", "以圖搜圖", "以图搜图", "画像逆検索", "이미지 역검색", "Rückwärts-Bildersuche", "Recherche d'image inversée", "Búsqueda inversa de imágenes", "Pesquisa reversa de imagem", "Обратный поиск по картинке"]),
        "replaceGoogleSearch" => Some(&["ReplaceGoogleSearch", "自訂搜尋引擎", "自定义搜索引擎", "検索エンジン変更", "검색 엔진 변경", "Suchmaschine ersetzen", "Remplacer Google Search", "Reemplazar búsqueda de Google", "Substituir busca do Google", "Замена поиска Google"]),
        "viewIcons" => Some(&["ViewIcons", "檢視頭像與圖示", "查看头像与图标", "アイコン表示", "아이콘 보기", "Symbole ansehen", "Voir les icônes", "Ver iconos", "Ver Ícones", "Просмотр значков"]),
        "viewRaw" => Some(&["ViewRaw", "檢視原始資料", "查看原始数据", "生データを表示", "원본 데이터 보기", "Rohdaten anzeigen", "Voir les données brutes", "Ver datos sin procesar", "Ver dados brutos", "Просмотр исходных данных"]),
        _ => None,
    };
    row.map_or(fallback, pick)
}

pub fn plugin_desc(plugin_id: &str, fallback: &'static str) -> &'static str {
    let row: Option<&LocaleRow> = match plugin_id {
        "alwaysAnimate" => Some(&["Ensure animated emojis, avatars, and icons stay animated", "確保動態表情符號、頭像和圖示保持動態效果", "确保动态表情符号、头像和图标保持动态效果", "アニメーション付きの絵文字、アバター、アイコンを常にアニメーションさせます", "애니메이션 이모지, 아바타, 아이콘이 계속 움직이도록 유지합니다", "Sorgt dafür, dass animierte Emojis, Avatare und Symbole animiert bleiben", "Garantit que les émojis animés, avatars et icônes restent animés", "Asegura que los emojis, avatares e iconos animados sigan animándose", "Garante que emojis, avatares e ícones animados continuem animados", "Следит за тем, чтобы анимированные эмодзи, аватары и значки оставались анимированными"]),
        "anonymiseFileNames" => Some(&["Anonymise uploaded file names", "匿名化上傳的檔案名稱", "匿名化上传的文件名", "アップロードするファイル名を匿名化します", "업로드하는 파일 이름을 익명화합니다", "Anonymisiert die Namen hochgeladener Dateien", "Anonymise les noms des fichiers téléversés", "Anonimiza los nombres de los archivos subidos", "Anonimiza os nomes dos arquivos enviados", "Анонимизирует имена загружаемых файлов"]),
        "autoDndWhilePlaying" => Some(&["Automatically set your status to Do Not Disturb while playing a game", "遊玩遊戲時自動將狀態設為「請勿打擾」", "玩游戏时自动将状态设为“请勿打扰”", "ゲームをプレイ中にステータスを自動で「取り込み中」に設定します", "게임을 플레이하는 동안 상태를 자동으로 '방해 금지'로 설정합니다", "Setzt deinen Status beim Spielen eines Spiels automatisch auf „Nicht stören“", "Définit automatiquement votre statut sur « Ne pas déranger » pendant que vous jouez à un jeu", "Establece automáticamente tu estado en «No molestar» mientras juegas a un juego", "Define automaticamente seu status como \"Não perturbe\" enquanto você joga", "Автоматически устанавливает статус «Не беспокоить» во время игры"]),
        "clearURLs" => Some(&["Automatically removes tracking elements from URLs you send", "自動移除你傳送的 URL 中的追蹤元素", "自动移除你发送的 URL 中的跟踪元素", "送信するURLから追跡要素を自動的に削除します", "보내는 URL에서 추적 요소를 자동으로 제거합니다", "Entfernt automatisch Tracking-Elemente aus den von dir gesendeten URLs", "Supprime automatiquement les éléments de suivi des URL que vous envoyez", "Elimina automáticamente los elementos de rastreo de las URL que envías", "Remove automaticamente elementos de rastreamento das URLs que você envia", "Автоматически удаляет элементы отслеживания из отправляемых вами URL"]),
        "copyUserUrls" => Some(&["Adds a 'Copy User URL' option to the user context menu", "在使用者右鍵選單中新增「複製使用者 URL」選項", "在用户右键菜单中添加“复制用户 URL”选项", "ユーザーのコンテキストメニューに「ユーザーURLをコピー」オプションを追加します", "사용자 컨텍스트 메뉴에 '사용자 URL 복사' 옵션을 추가합니다", "Fügt dem Kontextmenü des Benutzers die Option „Benutzer-URL kopieren“ hinzu", "Ajoute une option « Copier l'URL de l'utilisateur » au menu contextuel de l'utilisateur", "Añade una opción «Copiar URL del usuario» al menú contextual del usuario", "Adiciona a opção \"Copiar URL do usuário\" ao menu de contexto do usuário", "Добавляет в контекстное меню пользователя пункт «Копировать URL пользователя»"]),
        "customCommands" => Some(&["Expand custom command triggers in outgoing messages", "在傳出的訊息中展開自訂指令觸發詞", "在发出的消息中展开自定义命令触发词", "送信メッセージ内のカスタムコマンドのトリガーを展開します", "보내는 메시지에서 사용자 지정 명령어 트리거를 확장합니다", "Erweitert benutzerdefinierte Befehlsauslöser in ausgehenden Nachrichten", "Développe les déclencheurs de commandes personnalisées dans les messages sortants", "Expande los desencadenantes de comandos personalizados en los mensajes salientes", "Expande gatilhos de comandos personalizados nas mensagens enviadas", "Разворачивает триггеры пользовательских команд в исходящих сообщениях"]),
        "customIdle" => Some(&["Allows you to set the time before Discord goes idle (or disable auto-idle)", "讓你設定 Discord 進入閒置前的時間（或停用自動閒置）", "让你设置 Discord 进入闲置前的时间（或禁用自动闲置）", "Discord が退席中になるまでの時間を設定できます（自動退席を無効にすることも可能）", "Discord가 자리 비움 상태가 되기 전의 시간을 설정할 수 있습니다(자동 자리 비움 비활성화 가능)", "Ermöglicht es dir, die Zeit festzulegen, bevor Discord in den Leerlauf wechselt (oder Auto-Leerlauf zu deaktivieren)", "Vous permet de définir le délai avant que Discord ne passe en inactivité (ou de désactiver l'inactivité automatique)", "Te permite establecer el tiempo antes de que Discord pase a inactivo (o desactivar la inactividad automática)", "Permite definir o tempo antes de o Discord ficar ausente (ou desativar a ausência automática)", "Позволяет задать время до перехода Discord в режим простоя (или отключить автоматический простой)"]),
        "customRPC" => Some(&["Add a custom Rich Presence activity to your Discord status", "在 Discord 狀態中加入自訂的 Rich Presence 活動", "在 Discord 状态中添加自定义的 Rich Presence 活动", "Discord ステータスにカスタム Rich Presence アクティビティを追加", "Discord 상태에 사용자 지정 Rich Presence 활동 추가", "Eine benutzerdefinierte Rich-Presence-Aktivität zum Discord-Status hinzufügen", "Ajouter une activité Rich Presence personnalisée à votre statut Discord", "Añadir una actividad de Rich Presence personalizada a tu estado de Discord", "Adicionar uma atividade de Rich Presence personalizada ao seu status do Discord", "Добавить пользовательскую активность Rich Presence в ваш статус Discord"]),
        "disableCallIdle" => Some(&["Prevents Discord from marking you idle / disconnecting calls after inactivity", "防止 Discord 因閒置而將你標記為閒置或中斷通話", "防止 Discord 因不活跃而将你标记为空闲或断开通话", "非アクティブ時に Discord があなたをアイドル状態にしたり通話を切断したりするのを防ぎます", "비활성 상태로 인해 Discord가 사용자를 자리 비움으로 표시하거나 통화를 끊는 것을 방지합니다", "Verhindert, dass Discord dich nach Inaktivität als abwesend markiert oder Anrufe trennt", "Empêche Discord de vous marquer comme inactif ou de couper les appels après une période d'inactivité", "Evita que Discord te marque como inactivo o desconecte llamadas tras la inactividad", "Impede que o Discord marque você como ausente ou desconecte chamadas após inatividade", "Не позволяет Discord помечать вас как неактивного или отключать звонки при бездействии"]),
        "experiments" => Some(&["Enable Discord Experiments and Developer Options in User Settings", "在使用者設定中啟用 Discord 實驗功能和開發者選項", "在用户设置中启用 Discord 实验功能和开发者选项", "ユーザー設定で Discord の実験機能と開発者向けオプションを有効にします", "사용자 설정에서 Discord 실험 기능 및 개발자 옵션을 활성화합니다", "Aktiviert Discord-Experimente und Entwickleroptionen in den Benutzereinstellungen", "Active les expériences Discord et les options développeur dans les paramètres utilisateur", "Activa los experimentos de Discord y las opciones de desarrollador en la configuración de usuario", "Ativa os experimentos do Discord e as opções de desenvolvedor nas configurações do usuário", "Включает эксперименты Discord и опции разработчика в настройках пользователя"]),
        "fakeNitro" => Some(&["Send custom emojis and stickers as image links, and unlock local Nitro themes", "以圖片連結傳送自訂表情符號與貼圖，並解鎖本地 Nitro 主題", "以图片链接发送自定义表情符号与贴纸，并解锁本地 Nitro 主题", "カスタム絵文字やスタンプを画像リンクとして送信し、ローカルの Nitro テーマを解放します", "사용자 지정 이모지와 스티커를 이미지 링크로 보내고 로컬 Nitro 테마를 잠금 해제합니다", "Sendet benutzerdefinierte Emojis und Sticker als Bildlinks und schaltet lokale Nitro-Designs frei", "Envoie les émojis et autocollants personnalisés en liens d'image et débloque les thèmes Nitro locaux", "Envía emojis y stickers personalizados como enlaces de imagen y desbloquea temas locales de Nitro", "Envia emojis e figurinhas personalizados como links de imagem e desbloqueia temas locais do Nitro", "Отправляет пользовательские эмодзи и стикеры как ссылки на изображения и открывает локальные темы Nitro"]),
        "fakeProfileThemes" => Some(&["Show custom profile theme colors hidden in user bios", "顯示隱藏在使用者個人簡介中的自訂個人資料主題色彩", "显示隐藏在用户个人简介中的自定义个人资料主题颜色", "ユーザーの自己紹介に埋め込まれたカスタムプロフィールテーマカラーを表示します", "사용자 소개에 포함된 사용자 지정 프로필 테마 색상을 표시합니다", "Zeigt benutzerdefinierte Profilthema-Farben an, die in Benutzer-Bios hinterlegt sind", "Affiche les couleurs de thème de profil personnalisées indiquées dans les bios des utilisateurs", "Muestra los colores de tema de perfil personalizados incluidos en las biografías de los usuarios", "Exibe cores personalizadas de tema de perfil incluídas nas bios dos usuários", "Показывает пользовательские цвета темы профиля, указанные в описании пользователя"]),
        "fixImagesQuality" => Some(&["Load images in their original full quality instead of compressed previews", "以原始高畫質載入圖片，而非壓縮後的預覽圖", "以原始高画质加载图片，而非压缩后的预览图", "圧縮されたプレビューではなく元の高画質で画像を読み込みます", "압축된 미리보기 대신 원본 고화질로 이미지를 불러옵니다", "Lädt Bilder in voller Originalqualität statt als komprimierte Vorschauen", "Charge les images dans leur qualité d'origine plutôt qu'en aperçus compressés", "Carga las imágenes en su calidad original completa en lugar de vistas previas comprimidas", "Carrega imagens na qualidade original completa em vez de prévias comprimidas", "Загружает изображения в исходном качестве вместо сжатых превью"]),
        "forceOwnerCrown" => Some(&["Force the owner crown next to usernames even if the server is large", "即使伺服器很大，也在使用者名稱旁強制顯示擁有者皇冠", "即使服务器很大，也在用户名旁强制显示所有者皇冠", "サーバーが大きくてもユーザー名の横にオーナー王冠を強制表示", "서버가 커도 사용자 이름 옆에 소유자 왕관 강제 표시", "Erzwingt die Besitzerkrone neben Benutzernamen, auch bei großen Servern", "Force la couronne du propriétaire à côté des noms d'utilisateur même si le serveur est grand", "Fuerza la corona de propietario junto a los nombres de usuario aunque el servidor sea grande", "Força a coroa do proprietário ao lado dos nomes de usuário mesmo em servidores grandes", "Принудительно показывает корону владельца рядом с именами пользователей даже на больших серверах"]),
        "gameActivityToggle" => Some(&["Hide the game you are currently playing from your status", "在個人狀態中隱藏你目前正在遊玩的遊戲", "在个人状态中隐藏你当前正在游玩的游戏", "現在プレイ中のゲームをステータスから隠します", "현재 플레이 중인 게임을 상태 표시에서 숨깁니다", "Verbirgt das aktuell gespielte Spiel in deinem Status", "Masque le jeu auquel vous jouez actuellement dans votre statut", "Oculta de tu estado el juego al que estás jugando actualmente", "Oculta do seu status o jogo que você está jogando no momento", "Скрывает игру, в которую вы сейчас играете, из вашего статуса"]),
        "hideAttachments" => Some(&["Hide attachments and embeds for individual messages via hover button", "透過懸停按鈕隱藏個別訊息的附件與嵌入內容", "通过悬停按钮隐藏单条消息的附件与嵌入内容", "ホバーボタンで個々のメッセージの添付ファイルと埋め込みを隠す", "마우스 오버 버튼으로 개별 메시지의 첨부 파일과 임베드 숨기기", "Anhänge und Einbettungen einzelner Nachrichten per Hover-Schaltfläche ausblenden", "Masquer les pièces jointes et intégrations de messages individuels via un bouton au survol", "Ocultar archivos adjuntos e incrustaciones de mensajes individuales mediante un botón al pasar el cursor", "Ocultar anexos e incorporações de mensagens individuais por botão de foco", "Скрывать вложения и эмбеды отдельных сообщений кнопкой при наведении"]),
        "iLoveSpam" => Some(&["Do not hide messages from 'likely spammers'", "不要隱藏來自「可能為垃圾訊息發送者」的訊息", "不要隐藏来自“可能是垃圾信息发送者”的消息", "「スパムの可能性が高い」ユーザーのメッセージを隠さない", "'스팸 가능성이 높은' 사용자의 메시지를 숨기지 않음", "Nachrichten von „wahrscheinlichen Spammern“ nicht ausblenden", "Ne pas masquer les messages des « spammeurs probables »", "No ocultar los mensajes de «posibles spammers»", "Não ocultar mensagens de 'prováveis spammers'", "Не скрывать сообщения от «вероятных спамеров»"]),
        "ignoreActivities" => Some(&["Hide specific games, apps, or activity types from your Discord status", "在 Discord 狀態中隱藏特定遊戲、應用程式或動態類型", "在 Discord 状态中隐藏特定游戏、应用或动态类型", "Discord のステータスから特定のゲーム、アプリ、アクティビティの種類を隠す", "Discord 상태에서 특정 게임, 앱 또는 활동 유형 숨기기", "Bestimmte Spiele, Apps oder Aktivitätstypen aus deinem Discord-Status ausblenden", "Masquer des jeux, applications ou types d'activité spécifiques de votre statut Discord", "Ocultar juegos, aplicaciones o tipos de actividad específicos de tu estado de Discord", "Ocultar jogos, aplicativos ou tipos de atividade específicos do seu status do Discord", "Скрывать определённые игры, приложения или типы активности из вашего статуса Discord"]),
        "messageLogger" => Some(&["Temporarily logs deleted and edited messages.", "暫時記錄已刪除和已編輯的訊息。", "临时记录已删除和已编辑的消息。", "削除・編集されたメッセージを一時的に記録します。", "삭제 및 수정된 메시지를 임시로 기록합니다.", "Protokolliert vorübergehend gelöschte und bearbeitete Nachrichten.", "Enregistre temporairement les messages supprimés et modifiés.", "Registra temporalmente los mensajes eliminados y editados.", "Registra temporariamente mensagens excluídas e editadas.", "Временно сохраняет удалённые и изменённые сообщения."]),
        "newGuildSettings" => Some(&["Automatically mute new servers and suppress @everyone / role pings", "自動將新伺服器靜音，並停用 @everyone / 身分組的提示", "自动将新服务器静音，并屏蔽 @everyone / 身份组的提示", "新しいサーバーを自動的にミュートし、@everyone / ロールの通知を抑制", "새 서버를 자동으로 음소거하고 @everyone / 역할 멘션 알림 억제", "Neue Server automatisch stummschalten und @everyone- / Rollen-Benachrichtigungen unterdrücken", "Met automatiquement les nouveaux serveurs en sourdine et supprime les notifications @everyone / de rôle", "Silencia automáticamente los nuevos servidores y suprime las notificaciones de @everyone / roles", "Silencia automaticamente novos servidores e suprime notificações de @everyone / cargos", "Автоматически отключает уведомления на новых серверах и подавляет упоминания @everyone / ролей"]),
        "noBlockedMessages" => Some(&["Hide all messages from blocked/ignored users", "隱藏所有來自封鎖／忽略使用者的訊息", "隐藏所有来自屏蔽／忽略用户的消息", "ブロック／無視したユーザーからのすべてのメッセージを非表示", "차단/무시한 사용자의 모든 메시지 숨기기", "Alle Nachrichten von blockierten/ignorierten Benutzern ausblenden", "Masquer tous les messages des utilisateurs bloqués/ignorés", "Ocultar todos los mensajes de usuarios bloqueados/ignorados", "Ocultar todas as mensagens de usuários bloqueados/ignorados", "Скрывать все сообщения от заблокированных/игнорируемых пользователей"]),
        "noOnboardingDelay" => Some(&["Skips the slow server onboarding delay", "略過伺服器新手導覽的漫長延遲", "跳过服务器新手引导的漫长延迟", "サーバーの遅いオンボーディング遅延をスキップ", "서버 온보딩의 느린 지연을 건너뛰기", "Überspringt die langsame Server-Onboarding-Verzögerung", "Ignore le long délai d'intégration du serveur", "Omite la lenta espera de bienvenida del servidor", "Pula a lenta espera de integração do servidor", "Пропускает медленную задержку онбординга на сервере"]),
        "noPendingCount" => Some(&["Removes the unread badge count for pending friend requests", "移除待處理交友邀請的未讀徽章計數", "移除待处理好友请求的未读徽章计数", "保留中のフレンドリクエストの未読バッジ数を削除", "대기 중인 친구 요청의 읽지 않음 배지 수 제거", "Entfernt die Anzahl ungelesener Benachrichtigungen für ausstehende Freundschaftsanfragen", "Supprime le badge de non-lus pour les demandes d'ami en attente", "Elimina el contador de insignias no leídas para solicitudes de amistad pendientes", "Remove o contador de emblemas não lidos para pedidos de amizade pendentes", "Убирает счётчик непрочитанных уведомлений для ожидающих запросов в друзья"]),
        "noProfileThemes" => Some(&["Remove Nitro profile theme colors from other users", "移除其他使用者的 Nitro 個人檔案主題色彩", "移除其他用户的 Nitro 个人资料主题颜色", "他のユーザーの Nitro プロフィールテーマカラーを削除します", "다른 사용자의 Nitro 프로필 테마 색상을 제거합니다", "Entfernt Nitro-Profilthemenfarben von anderen Benutzern", "Supprime les couleurs de thème de profil Nitro des autres utilisateurs", "Elimina los colores del tema de perfil Nitro de otros usuarios", "Remove as cores do tema de perfil Nitro de outros usuários", "Удаляет цвета тем профиля Nitro у других пользователей"]),
        "noReplyMention" => Some(&["Disables reply pings by default", "預設停用回覆時的提及通知", "默认禁用回复时的提及通知", "デフォルトで返信時のメンション通知を無効にします", "기본적으로 답장 시 멘션 알림을 비활성화합니다", "Deaktiviert standardmäßig Pings bei Antworten", "Désactive par défaut les pings lors des réponses", "Desactiva por defecto los avisos al responder", "Desativa por padrão os pings ao responder", "По умолчанию отключает уведомления при ответах"]),
        "noServerEmojis" => Some(&["Do not show server emojis in the autocomplete menu.", "不在自動完成選單中顯示伺服器表情符號。", "不在自动补全菜单中显示服务器表情符号。", "オートコンプリートメニューにサーバー絵文字を表示しません。", "자동 완성 메뉴에 서버 이모지를 표시하지 않습니다.", "Zeigt keine Server-Emojis im Autovervollständigungsmenü an.", "N'affiche pas les émojis de serveur dans le menu d'autocomplétion.", "No muestra emojis del servidor en el menú de autocompletado.", "Não mostra emojis do servidor no menu de autocompletar.", "Не показывает эмодзи сервера в меню автодополнения."]),
        "noTrack" => Some(&["Block Discord's usage tracking, analytics, and error reporting", "停用 Discord 的使用行為追蹤、數據分析與錯誤回報", "禁用 Discord 的使用行为追踪、数据分析与错误报告", "Discord の利用状況トラッキング、分析、エラー報告をブロックします", "Discord의 사용량 추적, 분석 및 오류 보고를 차단합니다", "Blockiert Discords Nutzungs-Tracking, Analysen und Fehlerberichte", "Bloque le suivi d'utilisation, les analyses et les rapports d'erreurs de Discord", "Bloquea el seguimiento de uso, las analíticas y los informes de errores de Discord", "Bloqueia o rastreamento de uso, análises e relatórios de erros do Discord", "Блокирует отслеживание использования, аналитику и отчёты об ошибках Discord"]),
        "noTypingAnimation" => Some(&["Disables incoming typing indicators and typing dots animation", "停用傳入的輸入中指示與輸入中點點動畫", "禁用收到的正在输入指示和输入中省略号动画", "受信した入力中インジケーターと入力中のドットアニメーションを無効にします", "수신되는 입력 중 표시와 입력 중 점 애니메이션을 비활성화합니다", "Deaktiviert eingehende Tipp-Anzeigen und die Punkte-Animation beim Tippen", "Désactive les indicateurs de saisie entrants et l'animation des points de saisie", "Desactiva los indicadores de escritura entrantes y la animación de puntos al escribir", "Desativa os indicadores de digitação recebidos e a animação de pontos de digitação", "Отключает входящие индикаторы набора и анимацию точек при наборе"]),
        "onePingPerDM" => Some(&["Receive only one ping per unread DM channel until you read it", "每個未讀私訊頻道在已讀前只會收到一次通知", "每个未读私信频道在已读前只会收到一次通知", "未読の DM チャンネルごとに、既読にするまで通知は1回のみです", "읽지 않은 DM 채널당 읽을 때까지 한 번만 알림을 받습니다", "Erhält nur einen Ping pro ungelesenem DM-Kanal, bis du ihn liest", "Ne reçois qu'un seul ping par salon DM non lu jusqu'à ce que tu l'aies lu", "Recibe solo un aviso por canal de MD no leído hasta que lo leas", "Recebe apenas um ping por canal de DM não lido até que você o leia", "Получать только одно уведомление на непрочитанный канал ЛС, пока вы его не прочитаете"]),
        "pauseInvitesForever" => Some(&["Keep guild invites paused indefinitely without auto-expiring", "讓伺服器邀請無限期保持暫停，不會自動過期", "让服务器邀请无限期保持暂停，不会自动过期", "サーバーの招待を期限切れにならず無期限に一時停止したままにします", "서버 초대가 자동 만료되지 않고 무기한 일시 중지된 상태로 유지됩니다", "Hält Servereinladungen unbegrenzt pausiert, ohne automatisch abzulaufen", "Garde les invitations de serveur en pause indéfiniment, sans expiration automatique", "Mantiene las invitaciones de servidor en pausa indefinidamente sin caducar automáticamente", "Mantém os convites do servidor pausados indefinidamente, sem expirar automaticamente", "Бессрочно держит приглашения на сервер на паузе, без автоматического истечения"]),
        "relationshipNotifier" => Some(&["Notifies you when a friend, group chat, or server removes you", "當朋友、群組聊天或伺服器將你移除時通知你", "当好友、群聊或服务器将你移除时通知你", "フレンド、グループチャット、またはサーバーから削除されたときに通知します", "친구, 그룹 채팅 또는 서버에서 나를 제거하면 알려줍니다", "Benachrichtigt dich, wenn dich ein Freund, ein Gruppenchat oder ein Server entfernt", "Vous notifie lorsqu'un ami, un chat de groupe ou un serveur vous retire", "Te notifica cuando un amigo, un chat grupal o un servidor te elimina", "Notifica você quando um amigo, chat em grupo ou servidor remove você", "Уведомляет, когда друг, групповой чат или сервер удаляет вас"]),
        "sendTimestamps" => Some(&["Send timestamps easily via `HH:MM` text shortcuts", "透過 `HH:MM` 文字快捷方式輕鬆傳送時間戳", "通过 `HH:MM` 文本快捷方式轻松发送时间戳", "`HH:MM` のテキストショートカットで簡単にタイムスタンプを送信", "`HH:MM` 텍스트 단축키로 타임스탬프를 쉽게 전송", "Zeitstempel einfach per `HH:MM`-Textkürzel senden", "Envoyez facilement des horodatages via des raccourcis texte `HH:MM`", "Envía marcas de tiempo fácilmente mediante atajos de texto `HH:MM`", "Envie carimbos de data/hora facilmente com atalhos de texto `HH:MM`", "Легко отправляйте метки времени с помощью текстовых сокращений `HH:MM`"]),
        "showHiddenChannels" => Some(&["Show channels that are normally hidden from your view", "顯示原本對你隱藏的頻道", "显示原本对你隐藏的频道", "通常は非表示になっているチャンネルを表示", "일반적으로 숨겨진 채널 표시", "Kanäle anzeigen, die normalerweise vor dir verborgen sind", "Affiche les salons normalement masqués", "Muestra canales que normalmente están ocultos para ti", "Mostra canais que normalmente ficam ocultos para você", "Показывает каналы, которые обычно скрыты от вас"]),
        "silentMessageToggle" => Some(&["Send messages silently without notifying recipients", "靜默傳送訊息，不通知收件人", "静默发送消息，不通知收件人", "受信者に通知せずメッセージをサイレント送信", "수신자에게 알리지 않고 조용히 메시지 전송", "Sendet Nachrichten still, ohne Empfänger zu benachrichtigen", "Envoyer des messages silencieusement sans notifier les destinataires", "Envía mensajes silenciosamente sin notificar a los destinatarios", "Envia mensagens silenciosamente sem notificar os destinatários", "Отправляет сообщения тихо, не уведомляя получателей"]),
        "silentTyping" => Some(&["Hide that you are typing", "隱藏你正在輸入的狀態", "隐藏你正在输入的状态", "入力中であることを隠す", "입력 중인 상태 숨기기", "Versteckt, dass du gerade tippst", "Masquer le fait que vous êtes en train d'écrire", "Oculta que estás escribiendo", "Oculta que você está digitando", "Скрывает, что вы печатаете"]),
        "spotifyCrack" => Some(&["Free listen along and keep Spotify activity playing when idling", "免費一同聆聽，並在閒置時保持 Spotify 活動播放狀態", "免费一起听，并在闲置时保持 Spotify 活动播放状态", "無料での同時リスニングを有効化し、アイドル中も Spotify のアクティビティ再生を維持します", "무료 함께 듣기를 사용하고 자리 비움 중에도 Spotify 활동을 계속 재생합니다", "Kostenloses Mithören und Spotify-Aktivität im Leerlauf aktiv halten", "Écoute commune gratuite et maintien de l'activité Spotify en mode inactif", "Escucha conjunta gratuita y mantén la actividad de Spotify al estar inactivo", "Ouça junto gratuitamente e mantenha a atividade do Spotify ativa ao ficar ausente", "Бесплатное совместное прослушивание и сохранение активности Spotify при простое"]),
        "streamerModeOnStream" => Some(&["Automatically enables streamer mode when you start streaming in Discord", "當您在 Discord 開始串流時自動啟用實況主模式", "当您在 Discord 开始直播时自动启用主播模式", "Discord で配信を開始すると自動的にストリーマーモードを有効にします", "Discord에서 방송을 시작하면 자동으로 스트리머 모드를 활성화합니다", "Aktiviert automatisch den Streamer-Modus, wenn Sie in Discord einen Stream starten", "Active automatiquement le mode streamer lorsque vous commencez à diffuser sur Discord", "Activa automáticamente el modo streamer cuando empiezas a transmitir en Discord", "Ativa automaticamente o modo streamer ao iniciar uma transmissão no Discord", "Автоматически включает режим стримера при запуске трансляции в Discord"]),
        "superReactionTweaks" => Some(&["Customize super reaction animations, limits, and burst effects", "自訂超級反應的動畫、上限與爆發效果", "自定义超级反应的动画、上限与爆发效果", "スーパーリアクションのアニメーション、上限、バースト効果をカスタマイズします", "슈퍼 반응 애니메이션, 제한 및 버스트 효과를 사용자 지정합니다", "Passen Sie Animationen, Limits und Burst-Effekte von Super-Reaktionen an", "Personnalisez les animations, limites et effets d'éclatement des super réactions", "Personaliza las animaciones, límites y efectos de ráfaga de las superreacciones", "Personalize animações, limites e efeitos de explosão das super reações", "Настройте анимации, лимиты и эффекты вспышки суперреакций"]),
        "textReplace" => Some(&["Replace text in your messages", "取代您訊息中的文字", "替换您消息中的文本", "メッセージ内のテキストを置換します", "메시지의 텍스트를 바꿉니다", "Ersetzt Text in Ihren Nachrichten", "Remplace du texte dans vos messages", "Reemplaza texto en tus mensajes", "Substitui texto nas suas mensagens", "Заменяет текст в ваших сообщениях"]),
        "unindent" => Some(&["Trims leading indentation from codeblocks", "修剪程式碼區塊前方多餘的縮排", "修剪代码块前方多余的缩进", "コードブロックの先頭インデントを取り除きます", "코드 블록의 앞쪽 들여쓰기를 제거합니다", "Entfernt führende Einrückungen aus Codeblöcken", "Supprime l'indentation initiale des blocs de code", "Recorta la sangría inicial de los bloques de código", "Remove a indentação inicial dos blocos de código", "Удаляет начальные отступы из блоков кода"]),
        "unsuppressEmbeds" => Some(&["Allows you to unsuppress or suppress embeds in messages", "讓您取消隱藏或隱藏訊息中的嵌入內容", "让您取消隐藏或隐藏消息中的嵌入内容", "メッセージ内の埋め込みを非表示解除または非表示にできます", "메시지의 임베드를 숨기거나 다시 표시할 수 있습니다", "Ermöglicht das Ein- oder Ausblenden von Einbettungen in Nachrichten", "Permet d'afficher ou de masquer les intégrations dans les messages", "Te permite mostrar u ocultar incrustaciones en los mensajes", "Permite reexibir ou ocultar incorporações nas mensagens", "Позволяет показывать или скрывать вложения в сообщениях"]),
        "validReply" => Some(&["Fixes 'Message could not be loaded' on replies using cached message data", "使用快取資料修復回覆訊息顯示「無法載入訊息」的問題", "使用缓存数据修复回复消息显示“无法加载消息”的问题", "キャッシュ済みデータを使用して返信時の「メッセージを読み込めませんでした」を修正します", "캐시된 데이터를 사용해 답장의 '메시지를 불러올 수 없음' 문제를 수정합니다", "Behebt „Nachricht konnte nicht geladen werden“ bei Antworten mithilfe zwischengespeicherter Daten", "Corrige « Impossible de charger le message » sur les réponses grâce aux données en cache", "Corrige «No se pudo cargar el mensaje» en las respuestas usando datos en caché", "Corrige 'Não foi possível carregar a mensagem' em respostas usando dados em cache", "Исправляет ошибку «Не удалось загрузить сообщение» в ответах с помощью кэшированных данных"]),
        "validUser" => Some(&["Fix mentions for unknown users showing up as '@unknown-user'", "自動取得未知提及使用者的資料，修復顯示為「@unknown-user」的問題", "自动获取未知提及用户的资料，修复显示为“@unknown-user”的问题", "不明なユーザーのメンションが '@unknown-user' と表示される問題を修正します", "알 수 없는 사용자 멘션이 '@unknown-user'로 표시되는 문제를 수정합니다", "Behebt Erwähnungen unbekannter Benutzer, die als '@unknown-user' angezeigt werden", "Corrige les mentions d'utilisateurs inconnus affichées comme '@unknown-user'", "Corrige menciones de usuarios desconocidos que aparecen como '@unknown-user'", "Corrige menções de usuários desconhecidos exibidas como '@unknown-user'", "Исправляет упоминания неизвестных пользователей, отображаемые как '@unknown-user'"]),
        "reverseImageSearch" => Some(&["Adds ImageSearch to image context menus", "在圖片訊息右鍵選單中新增以圖搜圖選項", "在图片消息右键菜单中添加以图搜图选项", "画像メッセージのコンテキストメニューに画像検索を追加します", "이미지 메시지 컨텍스트 메뉴에 이미지 검색을 추가합니다", "Fügt Bild-Kontextmenüs eine Rückwärts-Bildersuche hinzu", "Ajoute la recherche d'image inversée aux menus contextuels", "Añade búsqueda de imagen a los menús contextuales", "Adiciona pesquisa de imagem aos menus de contexto", "Добавляет обратный поиск по картинке в контекстное меню"]),
        "replaceGoogleSearch" => Some(&["Adds a message context menu search action with configurable search engine", "在訊息右鍵選單中新增搜尋文字功能，並可自訂搜尋引擎", "在消息右键菜单中添加搜索文本功能，并可自定义搜索引擎", "メッセージのコンテキストメニューに設定可能な検索エンジンでの検索を追加します", "메시지 컨텍스트 메뉴에 사용자 지정 검색 엔진으로 검색 기능을 추가합니다", "Fügt dem Nachrichten-Kontextmenü eine Suche mit konfigurierbarer Suchmaschine hinzu", "Ajoute une action de recherche au menu contextuel avec moteur configurable", "Añade una acción de búsqueda al menú contextual con motor configurable", "Adiciona uma ação de busca no menu de contexto com mecanismo configurável", "Добавляет поиск текста в контекстное меню с выбором поисковой системы"]),
        "viewIcons" => Some(&["Adds options to view and copy user avatars, server icons, and banners directly from context menus", "在右鍵選單中新增直接檢視與複製使用者頭像、伺服器圖示與橫幅的選項", "在右键菜单中新增直接查看与复制用户头像、服务器图标与横幅的选项", "コンテキストメニューからユーザーのアイコン、サーバーアイコン、バナーを直接表示・コピーするオプションを追加します", "컨텍스트 메뉴에서 사용자 아바타, 서버 아이콘 및 배너를 바로 보고 복사하는 옵션을 추가합니다", "Fügt Optionen im Kontextmenü hinzu, um Benutzeravatare, Serversymbole und Banner direkt anzusehen und zu kopieren", "Ajoute des options dans le menu contextuel pour afficher et copier les avatars, icônes de serveur et bannières", "Agrega opciones en el menú contextual para ver y copiar avatares, iconos de servidor y banners", "Adiciona opções no menu de contexto para ver e copiar avatares, ícones de servidor e banners", "Добавляет в контекстное меню просмотр и копирование аватаров, значков сервера и баннеров"]),
        "viewRaw" => Some(&["Adds a 'View Raw' option to context menus to inspect and copy raw objects", "在右鍵選單中新增「檢視原始資料」選項，以檢查並複製原始物件", "在右键菜单中添加“查看原始数据”选项，用于检查和复制原始对象", "コンテキストメニューに「生データを表示」オプションを追加し、生のオブジェクトを検査・コピーできるようにします", "컨텍스트 메뉴에 '원본 보기' 옵션을 추가하여 원본 개체를 검사하고 복사합니다", "Fügt Kontextmenüs die Option „Rohdaten anzeigen“ hinzu, um Rohobjekte zu prüfen und zu kopieren", "Ajoute une option « Voir les données brutes » aux menus contextuels pour inspecter et copier des objets bruts", "Añade una opción «Ver datos sin procesar» a los menús contextuales para inspeccionar y copiar objetos sin procesar", "Adiciona uma opção \"Ver dados brutos\" aos menus de contexto para inspecionar e copiar objetos brutos", "Добавляет в контекстные меню пункт «Просмотр исходных данных» для просмотра и копирования исходных объектов"]),
        _ => None,
    };
    row.map_or(fallback, pick)
}

pub fn setting_label(plugin_id: &str, setting_key: &str, fallback: &'static str) -> &'static str {
    let row: Option<&LocaleRow> = match (plugin_id, setting_key) {
        ("anonymiseFileNames", "anonymiseByDefault") => Some(&["Anonymise by default", "預設匿名化", "默认匿名化", "デフォルトで匿名化", "기본적으로 익명화", "Standardmäßig anonymisieren", "Anonymiser par défaut", "Anonimizar de forma predeterminada", "Anonimizar por padrão", "Анонимизировать по умолчанию"]),
        ("anonymiseFileNames", "method") => Some(&["Method", "方法", "方法", "方法", "방법", "Methode", "Méthode", "Método", "Método", "Метод"]),
        ("anonymiseFileNames", "randomisedLength") => Some(&["Randomised length", "隨機長度", "随机长度", "ランダムな長さ", "무작위 길이", "Zufällige Länge", "Longueur aléatoire", "Longitud aleatoria", "Comprimento aleatório", "Случайная длина"]),
        ("anonymiseFileNames", "consistent") => Some(&["Consistent filename", "固定檔案名稱", "固定文件名", "固定ファイル名", "일관된 파일 이름", "Konsistenter Dateiname", "Nom de fichier cohérent", "Nombre de archivo consistente", "Nome de arquivo consistente", "Постоянное имя файла"]),
        ("autoDndWhilePlaying", "statusToSet") => Some(&["Status to set", "要設定的狀態", "要设置的状态", "設定するステータス", "설정할 상태", "Festzulegender Status", "Statut à définir", "Estado a establecer", "Status a definir", "Устанавливаемый статус"]),
        ("clearURLs", "customParams") => Some(&["Custom parameters", "自訂參數", "自定义参数", "カスタムパラメーター", "사용자 지정 매개변수", "Benutzerdefinierte Parameter", "Paramètres personnalisés", "Parámetros personalizados", "Parâmetros personalizados", "Пользовательские параметры"]),
        ("customCommands", "tags") => Some(&["Tags", "標籤指令", "标签指令", "タグ", "태그", "Tags", "Tags", "Etiquetas", "Tags", "Теги"]),
        ("customIdle", "idleTimeout") => Some(&["Idle timeout", "閒置逾時", "闲置超时", "退席タイムアウト", "자리 비움 시간 제한", "Leerlauf-Timeout", "Délai d'inactivité", "Tiempo de inactividad", "Tempo limite de ausência", "Тайм-аут простоя"]),
        ("customIdle", "remainInIdle") => Some(&["Remain idle", "保持閒置", "保持闲置", "退席中のままにする", "자리 비움 유지", "Abwesend bleiben", "Rester inactif", "Permanecer inactivo", "Permanecer ausente", "Оставаться в простое"]),
        ("customIdle", "preventAutoIdle") => Some(&["Prevent auto-idle", "防止自動閒置", "防止自动闲置", "自動アイドルを防止", "자동 유휴 방지", "Automatischen Leerlauf verhindern", "Empêcher l'inactivité automatique", "Evitar inactividad automática", "Impedir inatividade automática", "Предотвращать автоматическую неактивность"]),
        ("customRPC", "enablePresence") => Some(&["Enable custom presence", "啟用自訂狀態", "启用自定义状态", "カスタムプレゼンスを有効にする", "사용자 지정 상태 사용", "Benutzerdefinierte Präsenz aktivieren", "Activer la présence personnalisée", "Activar presencia personalizada", "Ativar presença personalizada", "Включить пользовательский статус"]),
        ("customRPC", "appID") => Some(&["Application ID", "應用程式 ID", "应用程序 ID", "アプリケーション ID", "애플리케이션 ID", "Anwendungs-ID", "ID d'application", "ID de aplicación", "ID do aplicativo", "ID приложения"]),
        ("customRPC", "appName") => Some(&["Activity name", "活動名稱", "活动名称", "アクティビティ名", "활동 이름", "Aktivitätsname", "Nom de l'activité", "Nombre de la actividad", "Nome da atividade", "Название активности"]),
        ("customRPC", "type") => Some(&["Activity type", "活動類型", "活动类型", "アクティビティの種類", "활동 유형", "Aktivitätstyp", "Type d'activité", "Tipo de actividad", "Tipo de atividade", "Тип активности"]),
        ("customRPC", "streamLink") => Some(&["Stream URL", "直播 URL", "直播 URL", "配信 URL", "스트리밍 URL", "Stream-URL", "URL du flux", "URL de transmisión", "URL da transmissão", "URL трансляции"]),
        ("customRPC", "details") => Some(&["Details", "詳細資訊", "详细信息", "詳細", "세부 정보", "Details", "Détails", "Detalles", "Detalhes", "Подробности"]),
        ("customRPC", "detailsURL") => Some(&["Details URL", "詳細資訊 URL", "详细信息 URL", "詳細 URL", "세부 정보 URL", "Details-URL", "URL des détails", "URL de detalles", "URL dos detalhes", "URL подробностей"]),
        ("customRPC", "state") => Some(&["State", "狀態", "状态", "ステート", "상태", "Zustand", "État", "Estado", "Estado", "Состояние"]),
        ("customRPC", "stateURL") => Some(&["State URL", "狀態 URL", "状态 URL", "ステート URL", "상태 URL", "Zustands-URL", "URL de l'état", "URL del estado", "URL do estado", "URL состояния"]),
        ("customRPC", "timestampMode") => Some(&["Timestamp mode", "時間戳記模式", "时间戳模式", "タイムスタンプモード", "타임스탬프 모드", "Zeitstempelmodus", "Mode d'horodatage", "Modo de marca de tiempo", "Modo de carimbo de data/hora", "Режим временной метки"]),
        ("customRPC", "startTime") => Some(&["Start time", "開始時間", "开始时间", "開始時刻", "시작 시간", "Startzeit", "Heure de début", "Hora de inicio", "Hora de início", "Время начала"]),
        ("customRPC", "endTime") => Some(&["End time", "結束時間", "结束时间", "終了時刻", "종료 시간", "Endzeit", "Heure de fin", "Hora de finalización", "Hora de término", "Время окончания"]),
        ("customRPC", "imageBig") => Some(&["Large image", "大圖示", "大图标", "大きな画像", "큰 이미지", "Großes Bild", "Grande image", "Imagen grande", "Imagem grande", "Большое изображение"]),
        ("customRPC", "imageBigURL") => Some(&["Large image URL", "大圖示 URL", "大图标 URL", "大きな画像の URL", "큰 이미지 URL", "URL für großes Bild", "URL de la grande image", "URL de la imagen grande", "URL da imagem grande", "URL большого изображения"]),
        ("customRPC", "imageBigTooltip") => Some(&["Large image tooltip", "大圖示工具提示", "大图标工具提示", "大きな画像のツールチップ", "큰 이미지 도움말", "Tooltip für großes Bild", "Info-bulle de la grande image", "Información sobre herramientas de la imagen grande", "Dica da imagem grande", "Подсказка большого изображения"]),
        ("customRPC", "imageSmall") => Some(&["Small image", "小圖示", "小图标", "小さな画像", "작은 이미지", "Kleines Bild", "Petite image", "Imagen pequeña", "Imagem pequena", "Маленькое изображение"]),
        ("customRPC", "imageSmallURL") => Some(&["Small image URL", "小圖示 URL", "小图标 URL", "小さい画像の URL", "작은 이미지 URL", "URL des kleinen Bilds", "URL de la petite image", "URL de la imagen pequeña", "URL da imagem pequena", "URL маленького изображения"]),
        ("customRPC", "imageSmallTooltip") => Some(&["Small image tooltip", "小圖示工具提示", "小图标工具提示", "小さい画像のツールチップ", "작은 이미지 툴팁", "Tooltip für kleines Bild", "Info-bulle de la petite image", "Información sobre imagen pequeña", "Dica da imagem pequena", "Подсказка маленького изображения"]),
        ("customRPC", "buttonOneText") => Some(&["Button 1 text", "按鈕 1 文字", "按钮 1 文本", "ボタン 1 のテキスト", "버튼 1 텍스트", "Text von Schaltfläche 1", "Texte du bouton 1", "Texto del botón 1", "Texto do botão 1", "Текст кнопки 1"]),
        ("customRPC", "buttonOneURL") => Some(&["Button 1 URL", "按鈕 1 URL", "按钮 1 URL", "ボタン 1 の URL", "버튼 1 URL", "URL von Schaltfläche 1", "URL du bouton 1", "URL del botón 1", "URL do botão 1", "URL кнопки 1"]),
        ("customRPC", "buttonTwoText") => Some(&["Button 2 text", "按鈕 2 文字", "按钮 2 文本", "ボタン 2 のテキスト", "버튼 2 텍스트", "Text von Schaltfläche 2", "Texte du bouton 2", "Texto del botón 2", "Texto do botão 2", "Текст кнопки 2"]),
        ("customRPC", "buttonTwoURL") => Some(&["Button 2 URL", "按鈕 2 URL", "按钮 2 URL", "ボタン 2 の URL", "버튼 2 URL", "URL von Schaltfläche 2", "URL du bouton 2", "URL del botón 2", "URL do botão 2", "URL кнопки 2"]),
        ("customRPC", "partySize") => Some(&["Party size", "派對人數", "派对人数", "パーティー人数", "파티 인원", "Party-Größe", "Taille du groupe", "Tamaño del grupo", "Tamanho do grupo", "Размер группы"]),
        ("customRPC", "partyMaxSize") => Some(&["Party max size", "派對人數上限", "派对人数上限", "パーティーの最大人数", "최대 파티 인원", "Maximale Party-Größe", "Taille max du groupe", "Tamaño máximo del grupo", "Tamanho máximo do grupo", "Макс. размер группы"]),
        ("disableCallIdle", "blockIdleStatus") => Some(&["Block idle status", "封鎖閒置狀態", "阻止空闲状态", "アイドル状態をブロック", "자리 비움 상태 차단", "Abwesenheitsstatus blockieren", "Bloquer le statut inactif", "Bloquear estado inactivo", "Bloquear status ausente", "Блокировать статус «Неактивен»"]),
        ("experiments", "enableStaffFlag") => Some(&["Enable staff flag", "啟用員工旗標", "启用员工标志", "スタッフフラグを有効化", "스태프 플래그 활성화", "Mitarbeiter-Flag aktivieren", "Activer le drapeau staff", "Activar indicador de staff", "Ativar sinalizador de equipe", "Включить флаг сотрудника"]),
        ("fakeNitro", "enableEmojiBypass") => Some(&["Enable emoji bypass", "啟用表情符號繞過", "启用表情符号绕过", "絵文字バイパスを有効化", "이모지 우회 활성화", "Emoji-Umgehung aktivieren", "Activer le contournement des émojis", "Activar omisión de emojis", "Ativar contorno de emojis", "Включить обход эмодзи"]),
        ("fakeNitro", "emojiSize") => Some(&["Emoji size", "表情符號大小", "表情符号大小", "絵文字サイズ", "이모지 크기", "Emoji-Größe", "Taille des émojis", "Tamaño del emoji", "Tamanho do emoji", "Размер эмодзи"]),
        ("fakeNitro", "enableStickerBypass") => Some(&["Enable sticker bypass", "啟用貼圖繞過", "启用贴纸绕过", "スタンプバイパスを有効化", "스티커 우회 활성화", "Sticker-Umgehung aktivieren", "Activer le contournement des autocollants", "Activar omisión de stickers", "Ativar contorno de figurinhas", "Включить обход стикеров"]),
        ("fakeNitro", "stickerSize") => Some(&["Sticker size", "貼圖大小", "贴纸大小", "スタンプサイズ", "스티커 크기", "Stickergröße", "Taille des autocollants", "Tamaño del sticker", "Tamanho da figurinha", "Размер стикера"]),
        ("fakeNitro", "transformEmojis") => Some(&["Transform emojis", "轉換表情符號", "转换表情符号", "絵文字を変換", "이모지 변환", "Emojis umwandeln", "Transformer les émojis", "Transformar emojis", "Transformar emojis", "Преобразовывать эмодзи"]),
        ("fakeNitro", "transformCompoundSentence") => Some(&["Transform compound sentences", "轉換複合句子", "转换复合句子", "複合文も変換", "복합 문장 변환", "Zusammengesetzte Sätze umwandeln", "Transformer les phrases composées", "Transformar oraciones compuestas", "Transformar frases compostas", "Преобразовывать составные предложения"]),
        ("fakeNitro", "useHyperLinks") => Some(&["Use hyperlinks", "使用超連結", "使用超链接", "ハイパーリンクを使用", "하이퍼링크 사용", "Hyperlinks verwenden", "Utiliser des hyperliens", "Usar hipervínculos", "Usar hiperlinks", "Использовать гиперссылки"]),
        ("fakeNitro", "hyperLinkText") => Some(&["Hyperlink text", "超連結文字", "超链接文本", "ハイパーリンクのテキスト", "하이퍼링크 텍스트", "Hyperlink-Text", "Texte du lien hypertexte", "Texto del hipervínculo", "Texto do hiperlink", "Текст гиперссылки"]),
        ("fakeNitro", "unlockClientThemes") => Some(&["Unlock client themes", "解鎖用戶端主題", "解锁客户端主题", "クライアントテーマを解除", "클라이언트 테마 잠금 해제", "Client-Designs freischalten", "Débloquer les thèmes du client", "Desbloquear temas del cliente", "Desbloquear temas do cliente", "Разблокировать темы клиента"]),
        ("fakeProfileThemes", "nitroFirst") => Some(&["Prefer Nitro theme", "優先使用 Nitro 主題", "优先使用 Nitro 主题", "Nitro テーマを優先", "Nitro 테마 우선", "Nitro-Design bevorzugen", "Préférer le thème Nitro", "Preferir tema Nitro", "Preferir tema Nitro", "Предпочитать тему Nitro"]),
        ("fixImagesQuality", "originalImagesInChat") => Some(&["Original images in chat", "聊天室中的原始圖片", "聊天中的原始图片", "チャット内の元画像", "채팅에서 원본 이미지", "Originalbilder im Chat", "Images originales dans le chat", "Imágenes originales en el chat", "Imagens originais no chat", "Оригинальные изображения в чате"]),
        ("forceOwnerCrown", "showOfflineOwner") => Some(&["Show owner even when offline", "即使離線也強制顯示擁有者", "即使离线也强制显示所有者", "オフラインでもオーナーを強制表示", "오프라인일 때도 소유자 강제 표시", "Besitzer auch offline anzeigen", "Afficher le propriétaire même hors ligne", "Mostrar propietario aunque esté desconectado", "Mostrar proprietário mesmo offline", "Показывать владельца даже офлайн"]),
        ("gameActivityToggle", "hideActivity") => Some(&["Hide activity", "隱藏動態", "隐藏动态", "アクティビティを隠す", "활동 숨기기", "Aktivität verbergen", "Masquer l'activité", "Ocultar actividad", "Ocultar atividade", "Скрыть активность"]),
        ("ignoreActivities", "listMode") => Some(&["List mode", "清單模式", "列表模式", "リストモード", "목록 모드", "Listenmodus", "Mode de liste", "Modo de lista", "Modo de lista", "Режим списка"]),
        ("ignoreActivities", "idsList") => Some(&["Application IDs", "應用程式 ID", "应用程序 ID", "アプリケーション ID", "애플리케이션 ID", "Anwendungs-IDs", "ID d'application", "ID de aplicación", "IDs de aplicativo", "ID приложений"]),
        ("ignoreActivities", "ignoredNames") => Some(&["Ignored names", "忽略的名稱", "忽略的名称", "無視する名前", "무시할 이름", "Ignorierte Namen", "Noms ignorés", "Nombres ignorados", "Nomes ignorados", "Игнорируемые названия"]),
        ("ignoreActivities", "whitelistMode") => Some(&["Whitelist mode", "白名單模式", "白名单模式", "ホワイトリストモード", "화이트리스트 모드", "Whitelist-Modus", "Mode liste blanche", "Modo lista blanca", "Modo lista branca", "Режим белого списка"]),
        ("ignoreActivities", "ignorePlaying") => Some(&["Ignore Playing", "忽略「正在玩」", "忽略“正在玩”", "「プレイ中」を無視", "\"플레이 중\" 무시", "\"Spielt\" ignorieren", "Ignorer « Jouer »", "Ignorar \"Jugando\"", "Ignorar \"Jogando\"", "Игнорировать «Играет»"]),
        ("ignoreActivities", "ignoreStreaming") => Some(&["Ignore Streaming", "忽略「正在直播」", "忽略“正在直播”", "「配信中」を無視", "\"방송 중\" 무시", "\"Streamt\" ignorieren", "Ignorer « Diffuser »", "Ignorar \"Transmitiendo\"", "Ignorar \"Transmitindo\"", "Игнорировать «Стримит»"]),
        ("ignoreActivities", "ignoreListening") => Some(&["Ignore Listening", "忽略「正在聆聽」", "忽略“正在聆听”", "「リスニング中」を無視", "\"듣는 중\" 무시", "\"Hört zu\" ignorieren", "Ignorer « Écouter »", "Ignorar \"Escuchando\"", "Ignorar \"Ouvindo\"", "Игнорировать «Слушает»"]),
        ("ignoreActivities", "ignoreWatching") => Some(&["Ignore Watching", "忽略「正在觀看」", "忽略“正在观看”", "「視聴中」を無視", "\"시청 중\" 무시", "\"Schaut zu\" ignorieren", "Ignorer « Regarder »", "Ignorar \"Viendo\"", "Ignorar \"Assistindo\"", "Игнорировать «Смотрит»"]),
        ("ignoreActivities", "ignoreCompeting") => Some(&["Ignore Competing", "忽略「正在參賽」", "忽略“正在参赛”", "「参加中」を無視", "\"경쟁 중\" 무시", "\"Konkurriert\" ignorieren", "Ignorer « Concourir »", "Ignorar \"Compitiendo\"", "Ignorar \"Competindo\"", "Игнорировать «Соревнуется»"]),
        ("messageLogger", "deleteStyle") => Some(&["Deleted message style", "已刪除訊息樣式", "已删除消息样式", "削除されたメッセージのスタイル", "삭제된 메시지 스타일", "Stil gelöschter Nachrichten", "Style des messages supprimés", "Estilo de mensajes eliminados", "Estilo de mensagens excluídas", "Стиль удалённых сообщений"]),
        ("messageLogger", "logDeletes") => Some(&["Log deletions", "記錄刪除", "记录删除", "削除を記録", "삭제 기록", "Löschungen protokollieren", "Enregistrer les suppressions", "Registrar eliminaciones", "Registrar exclusões", "Записывать удаления"]),
        ("messageLogger", "collapseDeleted") => Some(&["Collapse deleted", "摺疊已刪除訊息", "折叠已删除消息", "削除済みを折りたたむ", "삭제된 메시지 접기", "Gelöschte einklappen", "Réduire les suppressions", "Contraer eliminados", "Recolher excluídas", "Сворачивать удалённые"]),
        ("messageLogger", "logEdits") => Some(&["Log edits", "記錄編輯", "记录编辑", "編集を記録", "수정 기록", "Bearbeitungen protokollieren", "Enregistrer les modifications", "Registrar ediciones", "Registrar edições", "Записывать изменения"]),
        ("messageLogger", "logDeletedAttachments") => Some(&["Log deleted attachments", "記錄已刪除的附件", "记录已删除的附件", "削除された添付ファイルを記録", "삭제된 첨부파일 기록", "Gelöschte Anhänge protokollieren", "Enregistrer les pièces jointes supprimées", "Registrar archivos adjuntos eliminados", "Registrar anexos excluídos", "Записывать удалённые вложения"]),
        ("messageLogger", "inlineEdits") => Some(&["Inline edits", "內嵌編輯", "内联编辑", "インライン編集", "인라인 수정", "Inline-Bearbeitungen", "Modifications en ligne", "Ediciones en línea", "Edições em linha", "Встроенные изменения"]),
        ("messageLogger", "ignoreBots") => Some(&["Ignore bots", "忽略機器人", "忽略机器人", "ボットを無視", "봇 무시", "Bots ignorieren", "Ignorer les bots", "Ignorar bots", "Ignorar bots", "Игнорировать ботов"]),
        ("messageLogger", "ignoreSelf") => Some(&["Ignore self", "忽略自己", "忽略自己", "自分を無視", "자신 무시", "Sich selbst ignorieren", "S'ignorer soi-même", "Ignorarse a sí mismo", "Ignorar a si mesmo", "Игнорировать себя"]),
        ("messageLogger", "ignoreUsers") => Some(&["Ignored user IDs", "忽略的使用者 ID", "忽略的用户 ID", "無視するユーザー ID", "무시할 사용자 ID", "Ignorierte Benutzer-IDs", "ID d'utilisateurs ignorés", "ID de usuarios ignorados", "IDs de usuários ignorados", "Игнорируемые ID пользователей"]),
        ("messageLogger", "ignoreChannels") => Some(&["Ignored channel IDs", "忽略的頻道 ID", "忽略的频道 ID", "無視するチャンネル ID", "무시할 채널 ID", "Ignorierte Kanal-IDs", "ID de salons ignorés", "ID de canales ignorados", "IDs de canais ignorados", "Игнорируемые ID каналов"]),
        ("messageLogger", "ignoreGuilds") => Some(&["Ignored server IDs", "忽略的伺服器 ID", "忽略的服务器 ID", "無視するサーバー ID", "무시할 서버 ID", "Ignorierte Server-IDs", "ID de serveurs ignorés", "ID de servidores ignorados", "IDs de servidores ignorados", "Игнорируемые ID серверов"]),
        ("newGuildSettings", "guild") => Some(&["Mute new servers", "將新伺服器靜音", "将新服务器静音", "新しいサーバーをミュート", "새 서버 음소거", "Neue Server stummschalten", "Mettre les nouveaux serveurs en sourdine", "Silenciar nuevos servidores", "Silenciar novos servidores", "Отключать уведомления новых серверов"]),
        ("newGuildSettings", "messages") => Some(&["Default notifications", "預設通知", "默认通知", "デフォルトの通知", "기본 알림", "Standardbenachrichtigungen", "Notifications par défaut", "Notificaciones predeterminadas", "Notificações padrão", "Уведомления по умолчанию"]),
        ("newGuildSettings", "everyone") => Some(&["Suppress @everyone", "停用 @everyone", "屏蔽 @everyone", "@everyone を抑制", "@everyone 억제", "@everyone unterdrücken", "Supprimer @everyone", "Suprimir @everyone", "Suprimir @everyone", "Подавлять @everyone"]),
        ("newGuildSettings", "role") => Some(&["Suppress role mentions", "停用身分組提及", "屏蔽身份组提及", "ロールメンションを抑制", "역할 멘션 억제", "Rollenerwähnungen unterdrücken", "Supprimer les mentions de rôle", "Suprimir menciones de roles", "Suprimir menções de cargos", "Подавлять упоминания ролей"]),
        ("newGuildSettings", "highlights") => Some(&["Mute highlights", "將重點提示靜音", "将高亮提示静音", "ハイライトをミュート", "하이라이트 음소거", "Hervorhebungen stummschalten", "Mettre les mises en surbrillance en sourdine", "Silenciar destacados", "Silenciar destaques", "Отключить уведомления о выделениях"]),
        ("newGuildSettings", "events") => Some(&["Mute new events", "將新活動靜音", "将新活动静音", "新しいイベントをミュート", "새 이벤트 음소거", "Neue Events stummschalten", "Mettre les nouveaux événements en sourdine", "Silenciar nuevos eventos", "Silenciar novos eventos", "Отключать уведомления о новых событиях"]),
        ("newGuildSettings", "showAllChannels") => Some(&["Show all channels", "顯示所有頻道", "显示所有频道", "すべてのチャンネルを表示", "모든 채널 표시", "Alle Kanäle anzeigen", "Afficher tous les salons", "Mostrar todos los canales", "Mostrar todos os canais", "Показать все каналы"]),
        ("noBlockedMessages", "ignoreMessages") => Some(&["Ignore messages", "忽略訊息", "忽略消息", "メッセージを無視", "메시지 무시", "Nachrichten ignorieren", "Ignorer les messages", "Ignorar mensajes", "Ignorar mensagens", "Игнорировать сообщения"]),
        ("noBlockedMessages", "applyToIgnoredUsers") => Some(&["Apply to ignored users", "套用至忽略的使用者", "应用于忽略的用户", "無視したユーザーにも適用", "무시한 사용자에게도 적용", "Auf ignorierte Benutzer anwenden", "Appliquer aux utilisateurs ignorés", "Aplicar a usuarios ignorados", "Aplicar a usuários ignorados", "Применять к игнорируемым пользователям"]),
        ("noPendingCount", "hideFriendRequestsCount") => Some(&["Hide friend requests count", "隱藏交友邀請數量", "隐藏好友请求数量", "フレンドリクエスト数を非表示", "친구 요청 수 숨기기", "Anzahl der Freundschaftsanfragen ausblenden", "Masquer le nombre de demandes d'ami", "Ocultar el recuento de solicitudes de amistad", "Ocultar contagem de pedidos de amizade", "Скрыть количество запросов в друзья"]),
        ("noReplyMention", "userList") => Some(&["User list", "使用者清單", "用户列表", "ユーザーリスト", "사용자 목록", "Benutzerliste", "Liste des utilisateurs", "Lista de usuarios", "Lista de usuários", "Список пользователей"]),
        ("noReplyMention", "roleList") => Some(&["Role list", "身分組清單", "身份组列表", "ロールリスト", "역할 목록", "Rollenliste", "Liste des rôles", "Lista de roles", "Lista de cargos", "Список ролей"]),
        ("noReplyMention", "shouldPingListed") => Some(&["Ping listed only", "僅提及清單內對象", "仅提及列表内对象", "リスト内のみメンション", "목록에 있는 대상만 멘션", "Nur gelistete anpingen", "Ping uniquement les éléments listés", "Avisar solo a los listados", "Mencionar apenas os listados", "Уведомлять только из списка"]),
        ("noReplyMention", "inverseShiftReply") => Some(&["Inverse shift reply", "反轉 Shift 回覆", "反转 Shift 回复", "Shift 返信を反転", "Shift 답장 반전", "Shift-Antwort umkehren", "Inverser la réponse avec Shift", "Invertir respuesta con Shift", "Inverter resposta com Shift", "Инвертировать ответ с Shift"]),
        ("noServerEmojis", "shownEmojis") => Some(&["Shown emojis", "顯示的表情符號", "显示的表情符号", "表示する絵文字", "표시할 이모지", "Angezeigte Emojis", "Émojis affichés", "Emojis mostrados", "Emojis exibidos", "Отображаемые эмодзи"]),
        ("noTrack", "disableAnalytics") => Some(&["Disable analytics", "停用分析", "禁用分析", "分析を無効化", "분석 비활성화", "Analysen deaktivieren", "Désactiver les analyses", "Desactivar analítica", "Desativar análises", "Отключить аналитику"]),
        ("noTrack", "allowBadgeTracking") => Some(&["Allow badge tracking", "允許徽章追蹤", "允许徽章追踪", "バッジの追跡を許可", "배지 추적 허용", "Badge-Tracking erlauben", "Autoriser le suivi des badges", "Permitir el rastreo de insignias", "Permitir rastreamento de emblemas", "Разрешить отслеживание значков"]),
        ("onePingPerDM", "channelToAffect") => Some(&["Affected DM types", "受影響的私訊類型", "受影响的私信类型", "対象の DM の種類", "적용할 DM 유형", "Betroffene DM-Typen", "Types de DM concernés", "Tipos de MD afectados", "Tipos de DM afetados", "Типы затрагиваемых ЛС"]),
        ("onePingPerDM", "allowMentions") => Some(&["Allow mention pings", "允許提及通知", "允许提及通知", "メンション通知を許可", "멘션 알림 허용", "Erwähnungs-Pings erlauben", "Autoriser les pings de mention", "Permitir avisos de mención", "Permitir pings de menção", "Разрешить уведомления об упоминаниях"]),
        ("onePingPerDM", "allowEveryone") => Some(&["Allow @everyone pings", "允許 @everyone 通知", "允许 @everyone 通知", "@everyone の通知を許可", "@everyone 알림 허용", "@everyone-Pings erlauben", "Autoriser les pings @everyone", "Permitir avisos de @everyone", "Permitir pings de @everyone", "Разрешить уведомления @everyone"]),
        ("pauseInvitesForever", "keepPaused") => Some(&["Keep invites paused", "保持邀請暫停", "保持邀请暂停", "招待を一時停止したままにする", "초대 일시 중지 유지", "Einladungen pausiert lassen", "Garder les invitations en pause", "Mantener invitaciones en pausa", "Manter convites pausados", "Держать приглашения на паузе"]),
        ("relationshipNotifier", "notices") => Some(&["Log removal notices", "記錄移除通知", "记录移除通知", "削除通知をログに記録", "제거 알림 기록", "Entfernungsbenachrichtigungen protokollieren", "Journaliser les avis de retrait", "Registrar avisos de eliminación", "Registrar avisos de remoção", "Записывать уведомления об удалении"]),
        ("relationshipNotifier", "offlineRemovals") => Some(&["Offline removals", "離線期間移除", "离线期间移除", "オフライン中の削除", "오프라인 중 제거", "Entfernungen im Offline-Zustand", "Retraits hors ligne", "Eliminaciones sin conexión", "Remoções offline", "Удаления в офлайне"]),
        ("relationshipNotifier", "friends") => Some(&["Friend removals", "好友移除", "好友移除", "フレンド削除", "친구 제거", "Freundentfernungen", "Retraits d'amis", "Eliminaciones de amigos", "Remoções de amigos", "Удаления из друзей"]),
        ("relationshipNotifier", "friendRequestCancels") => Some(&["Friend request cancels", "交友邀請取消", "好友请求取消", "フレンドリクエストの取り消し", "친구 요청 취소", "Abgebrochene Freundschaftsanfragen", "Annulations de demande d'ami", "Cancelaciones de solicitud de amistad", "Cancelamentos de pedido de amizade", "Отмены запросов в друзья"]),
        ("relationshipNotifier", "servers") => Some(&["Server removals", "伺服器移除", "服务器移除", "サーバーからの削除", "서버 제거", "Serverentfernungen", "Retraits de serveurs", "Eliminaciones de servidores", "Remoções de servidores", "Удаления с серверов"]),
        ("relationshipNotifier", "groups") => Some(&["Group removals", "群組移除", "群组移除", "グループからの削除", "그룹 제거", "Gruppenentfernungen", "Retraits de groupes", "Eliminaciones de grupos", "Remoções de grupos", "Удаления из групп"]),
        ("sendTimestamps", "replaceMessageContents") => Some(&["Replace message contents", "取代訊息內容", "替换消息内容", "メッセージ内容を置換", "메시지 내용 바꾸기", "Nachrichteninhalt ersetzen", "Remplacer le contenu des messages", "Reemplazar el contenido de los mensajes", "Substituir o conteúdo das mensagens", "Заменять содержимое сообщений"]),
        ("showHiddenChannels", "showInReady") => Some(&["Show in channel list", "在頻道清單中顯示", "在频道列表中显示", "チャンネル一覧に表示", "채널 목록에 표시", "In Kanalliste anzeigen", "Afficher dans la liste des salons", "Mostrar en lista de canales", "Mostrar na lista de canais", "Показывать в списке каналов"]),
        ("silentMessageToggle", "enabled") => Some(&["Silent mode", "靜音模式", "静音模式", "サイレントモード", "조용한 모드", "Stillmodus", "Mode silencieux", "Modo silencioso", "Modo silencioso", "Тихий режим"]),
        ("silentMessageToggle", "autoDisable") => Some(&["Auto-disable", "自動停用", "自动停用", "自動無効化", "자동 비활성화", "Automatisch deaktivieren", "Désactivation auto", "Desactivación automática", "Desativação automática", "Автоотключение"]),
        ("silentTyping", "isEnabled") => Some(&["Enabled", "啟用", "启用", "有効", "활성화", "Aktiviert", "Activé", "Activado", "Ativado", "Включено"]),
        ("silentTyping", "showTypingIn") => Some(&["Always show typing in", "永遠顯示輸入中於", "始终显示输入中于", "常に入力中を表示するチャンネル", "항상 입력 중 표시할 채널", "Tippen immer anzeigen in", "Toujours afficher la saisie dans", "Mostrar siempre escritura en", "Sempre mostrar digitando em", "Всегда показывать набор текста в"]),
        ("spotifyCrack", "noSpotifyAutoPause") => Some(&["No Spotify auto-pause", "停用 Spotify 自動暫停", "禁用 Spotify 自动暂停", "Spotify 自動一時停止を無効化", "Spotify 자동 일시정지 해제", "Keine Spotify-Autopause", "Désactiver la pause auto Spotify", "Sin pausa automática de Spotify", "Sem pausa automática do Spotify", "Без автопаузы Spotify"]),
        ("spotifyCrack", "keepSpotifyActivityOnIdle") => Some(&["Keep activity while idle", "閒置時保持活動", "闲置时保持活动", "アイドル中もアクティビティを維持", "자리 비움 시 활동 유지", "Aktivität im Leerlauf behalten", "Garder l'activité en inactivité", "Mantener actividad al estar inactivo", "Manter atividade ao ficar ausente", "Сохранять активность при простое"]),
        ("superReactionTweaks", "disableSuperReactions") => Some(&["Disable super reactions", "停用超級反應", "禁用超级反应", "スーパーリアクションを無効化", "슈퍼 반응 비활성화", "Super-Reaktionen deaktivieren", "Désactiver les super réactions", "Desactivar superreacciones", "Desativar super reações", "Отключить суперреакции"]),
        ("superReactionTweaks", "superReactByDefault") => Some(&["Super react by default", "預設使用超級反應", "默认使用超级反应", "デフォルトでスーパーリアクション", "기본으로 슈퍼 반응 사용", "Standardmäßig Super-Reaktion", "Super réaction par défaut", "Superreacción por defecto", "Super reação por padrão", "Суперреакция по умолчанию"]),
        ("superReactionTweaks", "unlimitedSuperReactionPlaying") => Some(&["Unlimited super reactions", "無限制超級反應", "无限制超级反应", "スーパーリアクション無制限再生", "무제한 슈퍼 반응", "Unbegrenzte Super-Reaktionen", "Super réactions illimitées", "Superreacciones ilimitadas", "Super reações ilimitadas", "Неограниченные суперреакции"]),
        ("superReactionTweaks", "superReactionPlayingLimit") => Some(&["Super reaction limit", "超級反應數量上限", "超级反应数量上限", "スーパーリアクション上限", "슈퍼 반응 제한", "Super-Reaktions-Limit", "Limite de super réactions", "Límite de superreacciones", "Limite de super reações", "Лимит суперреакций"]),
        ("textReplace", "stringRules") => Some(&["String rules", "字串規則", "字符串规则", "文字列ルール", "문자열 규칙", "Zeichenkettenregeln", "Règles de chaîne", "Reglas de cadena", "Regras de texto", "Строковые правила"]),
        ("textReplace", "regexRules") => Some(&["Regex rules", "Regex 規則", "Regex 规则", "Regex ルール", "Regex 규칙", "Regex-Regeln", "Règles Regex", "Reglas Regex", "Regras Regex", "Правила Regex"]),
        ("unsuppressEmbeds", "autoUnsuppress") => Some(&["Auto-unsuppress embeds", "自動顯示嵌入內容", "自动显示嵌入内容", "埋め込みを自動表示", "임베드 자동 표시", "Einbettungen automatisch einblenden", "Afficher auto les intégrations", "Mostrar incrustaciones auto", "Reexibir incorporações auto", "Автопоказ вложений"]),
        ("viewIcons", "format") => Some(&["Image format", "圖片格式", "图片格式", "画像形式", "이미지 형식", "Bildformat", "Format d'image", "Formato de imagen", "Formato da imagem", "Формат изображения"]),
        ("viewIcons", "imgSize") => Some(&["Image size", "圖片尺寸", "图片尺寸", "画像サイズ", "이미지 크기", "Bildgröße", "Taille d'image", "Tamaño de imagen", "Tamanho da imagem", "Размер изображения"]),
        ("viewRaw", "messageContextMenu") => Some(&["Message context menu", "訊息右鍵選單", "消息右键菜单", "メッセージのコンテキストメニュー", "메시지 컨텍스트 메뉴", "Nachrichten-Kontextmenü", "Menu contextuel des messages", "Menú contextual de mensajes", "Menu de contexto de mensagens", "Контекстное меню сообщений"]),
        ("viewRaw", "sortKeys") => Some(&["Sort keys", "排序鍵值", "排序键", "キーを並べ替え", "키 정렬", "Schlüssel sortieren", "Trier les clés", "Ordenar claves", "Ordenar chaves", "Сортировать ключи"]),
        ("viewRaw", "stripSensitiveData") => Some(&["Strip sensitive data", "移除敏感資料", "移除敏感数据", "機密データを除去", "민감한 데이터 제거", "Sensible Daten entfernen", "Supprimer les données sensibles", "Eliminar datos sensibles", "Remover dados sensíveis", "Удалять конфиденциальные данные"]),
        ("reverseImageSearch", "engine") => Some(&["Search engine", "搜尋引擎", "搜索引擎", "検索エンジン", "검색 엔진", "Suchmaschine", "Moteur de recherche", "Motor de búsqueda", "Mecanismo de pesquisa", "Поисковик"]),
        ("replaceGoogleSearch", "engine") => Some(&["Search engine", "搜尋引擎", "搜索引擎", "検索エンジン", "검색 엔진", "Suchmaschine", "Moteur de recherche", "Motor de búsqueda", "Mecanismo de pesquisa", "Поисковик"]),
        ("replaceGoogleSearch", "customEngineUrl") => Some(&["Custom engine URL", "自訂引擎 URL", "自定义引擎 URL", "カスタムエンジン URL", "사용자 지정 엔진 URL", "Benutzerdefinierte Engine-URL", "URL du moteur personnalisé", "URL del motor personalizado", "URL do mecanismo personalizado", "URL своего поисковика"]),
        ("validUser", "autoFix") => Some(&["Auto-fix mentions", "自動修正提及", "自动修复提及", "メンションを自動修正", "멘션 자동 수정", "Erwähnungen automatisch reparieren", "Corriger auto les mentions", "Corregir menciones auto", "Corrigir menções auto", "Автоисправление упоминаний"]),
        _ => None,
    };
    row.map_or(fallback, pick)
}

pub fn setting_desc(plugin_id: &str, setting_key: &str, fallback: &'static str) -> &'static str {
    let row: Option<&LocaleRow> = match (plugin_id, setting_key) {
        ("anonymiseFileNames", "anonymiseByDefault") => Some(&["Whether to anonymise file names by default", "是否預設匿名化檔案名稱", "是否默认匿名化文件名", "ファイル名をデフォルトで匿名化するかどうか", "기본적으로 파일 이름을 익명화할지 여부", "Ob Dateinamen standardmäßig anonymisiert werden sollen", "Indique s'il faut anonymiser les noms de fichiers par défaut", "Indica si se deben anonimizar los nombres de archivo de forma predeterminada", "Define se os nomes dos arquivos devem ser anonimizados por padrão", "Определяет, анонимизировать ли имена файлов по умолчанию"]),
        ("anonymiseFileNames", "method") => Some(&["Anonymising method: random, consistent, or timestamp", "匿名化方法：random、consistent 或 timestamp", "匿名化方法：random、consistent 或 timestamp", "匿名化方法：random、consistent、timestamp", "익명화 방식: random, consistent, timestamp", "Anonymisierungsmethode: random, consistent oder timestamp", "Méthode d'anonymisation : random, consistent ou timestamp", "Método de anonimización: random, consistent o timestamp", "Método de anonimização: random, consistent ou timestamp", "Метод анонимизации: random, consistent или timestamp"]),
        ("anonymiseFileNames", "randomisedLength") => Some(&["Length of generated random filename when method=random", "當 method=random 時，產生的隨機檔案名稱長度", "当 method=random 时，生成的随机文件名长度", "method=random のときに生成されるランダムなファイル名の長さ", "method=random일 때 생성되는 무작위 파일 이름의 길이", "Länge des erzeugten zufälligen Dateinamens bei method=random", "Longueur du nom de fichier aléatoire généré lorsque method=random", "Longitud del nombre de archivo aleatorio generado cuando method=random", "Comprimento do nome de arquivo aleatório gerado quando method=random", "Длина генерируемого случайного имени файла при method=random"]),
        ("anonymiseFileNames", "consistent") => Some(&["Filename stem when method=consistent (default: image)", "當 method=consistent 時的檔案名稱主幹（預設：image）", "当 method=consistent 时的文件名主干（默认：image）", "method=consistent のときのファイル名のベース（デフォルト：image）", "method=consistent일 때의 파일 이름 기본 부분(기본값: image)", "Dateinamensstamm bei method=consistent (Standard: image)", "Base du nom de fichier lorsque method=consistent (par défaut : image)", "Raíz del nombre de archivo cuando method=consistent (predeterminado: image)", "Base do nome do arquivo quando method=consistent (padrão: image)", "Основа имени файла при method=consistent (по умолчанию: image)"]),
        ("autoDndWhilePlaying", "statusToSet") => Some(&["Status to set while playing a game (dnd, idle, invisible, online)", "遊玩遊戲時要設定的狀態（dnd、idle、invisible、online）", "玩游戏时要设置的状态（dnd、idle、invisible、online）", "ゲームプレイ中に設定するステータス（dnd、idle、invisible、online）", "게임을 플레이하는 동안 설정할 상태(dnd, idle, invisible, online)", "Status, der beim Spielen eines Spiels gesetzt wird (dnd, idle, invisible, online)", "Statut à définir pendant une partie (dnd, idle, invisible, online)", "Estado que se establecerá mientras juegas (dnd, idle, invisible, online)", "Status a definir enquanto joga (dnd, idle, invisible, online)", "Статус, устанавливаемый во время игры (dnd, idle, invisible, online)"]),
        ("clearURLs", "customParams") => Some(&["Extra comma-separated query parameter names to strip", "要以逗號分隔的額外查詢參數名稱，供移除", "要以逗号分隔的额外查询参数名称，供移除", "削除する追加のクエリパラメーター名（カンマ区切り）", "제거할 추가 쿼리 매개변수 이름(쉼표로 구분)", "Zusätzliche durch Kommas getrennte Abfrageparameternamen zum Entfernen", "Noms de paramètres de requête supplémentaires séparés par des virgules à supprimer", "Nombres de parámetros de consulta adicionales separados por comas que se eliminarán", "Nomes extras de parâmetros de consulta separados por vírgula a serem removidos", "Дополнительные имена параметров запроса через запятую, которые нужно удалить"]),
        ("customCommands", "tags") => Some(&["Semicolon/newline-separated `trigger=expansion` pairs (supports {{arg=default}} and \\n)", "以分號或換行分隔的 `trigger=expansion` 配對（支援 {{arg=default}} 與 \\n）", "以分号或换行分隔的 `trigger=expansion` 配对（支持 {{arg=default}} 和 \\n）", "セミコロン／改行区切りの `trigger=expansion` ペア（{{arg=default}} と \\n に対応）", "세미콜론/줄바꿈으로 구분된 `trigger=expansion` 쌍 ({{arg=default}} 및 \\n 지원)", "Durch Semikolon/Zeilenumbruch getrennte `trigger=expansion`-Paare (unterstützt {{arg=default}} und \\n)", "Paires `trigger=expansion` séparées par point-virgule ou retour à la ligne (prend en charge {{arg=default}} et \\n)", "Pares `trigger=expansion` separados por punto y coma o salto de línea (admite {{arg=default}} y \\n)", "Pares `trigger=expansion` separados por ponto e vírgula ou quebra de linha (suporta {{arg=default}} e \\n)", "Пары `trigger=expansion`, разделённые точкой с заптой или переносом строки (поддерживает {{arg=default}} и \\n)"]),
        ("customIdle", "idleTimeout") => Some(&["Minutes before Discord goes idle (0 = disable auto-idle)", "Discord 進入閒置前的分鐘數（0 = 停用自動閒置）", "Discord 进入闲置前的分钟数（0 = 禁用自动闲置）", "Discord が退席中になるまでの分数（0 = 自動退席を無効化）", "Discord가 자리 비움 상태가 되기 전의 분(0 = 자동 자리 비움 비활성화)", "Minuten bis Discord in den Leerlauf wechselt (0 = Auto-Leerlauf deaktivieren)", "Minutes avant que Discord ne passe en inactivité (0 = désactiver l'inactivité automatique)", "Minutos antes de que Discord pase a inactivo (0 = desactivar la inactividad automática)", "Minutos antes de o Discord ficar ausente (0 = desativar a ausência automática)", "Минуты до перехода Discord в режим простоя (0 = отключить автоматический простой)"]),
        ("customIdle", "remainInIdle") => Some(&["Remain idle when returning until manually changed", "返回時保持閒置，直到手動變更為止", "返回时保持闲置，直到手动更改为止", "戻ったときは手動で変更するまでアイドル状態を維持", "돌아왔을 때 수동으로 변경할 때까지 유휴 상태 유지", "Beim Zurückkehren im Leerlauf bleiben, bis es manuell geändert wird", "Rester inactif au retour jusqu'à modification manuelle", "Permanecer inactivo al volver hasta cambiarlo manualmente", "Permanecer inativo ao voltar até ser alterado manualmente", "Оставаться в режиме неактивности при возвращении до ручного изменения"]),
        ("customIdle", "preventAutoIdle") => Some(&["Prevent Discord from automatically switching your status to Idle", "防止 Discord 自動將你的狀態切換為閒置", "防止 Discord 自动将你的状态切换为空闲", "Discord がステータスを自動で退席中に切り替えるのを防ぎます", "Discord가 상태를 자동으로 자리 비움으로 전환하지 못하게 합니다", "Verhindert, dass Discord deinen Status automatisch auf Abwesend setzt", "Empêche Discord de passer automatiquement votre statut en inactif", "Evita que Discord cambie automáticamente tu estado a Ausente", "Impede que o Discord mude automaticamente seu status para Ausente", "Не даёт Discord автоматически переключать ваш статус в «Неактивен»"]),
        ("customRPC", "enablePresence") => Some(&["Show your custom Rich Presence activity on your profile", "在個人檔案上顯示自訂的 Rich Presence 活動", "在个人资料上显示自定义的 Rich Presence 活动", "プロフィールにカスタム Rich Presence アクティビティを表示", "프로필에 사용자 지정 Rich Presence 활동 표시", "Zeigt deine benutzerdefinierte Rich-Presence-Aktivität im Profil an", "Afficher votre activité Rich Presence personnalisée sur votre profil", "Mostrar tu actividad de Rich Presence personalizada en tu perfil", "Exibir sua atividade de Rich Presence personalizada no seu perfil", "Показывать пользовательскую активность Rich Presence в вашем профиле"]),
        ("customRPC", "appID") => Some(&["Application ID", "應用程式 ID", "应用程序 ID", "アプリケーション ID", "애플리케이션 ID", "Anwendungs-ID", "ID d'application", "ID de aplicación", "ID do aplicativo", "ID приложения"]),
        ("customRPC", "appName") => Some(&["Activity name shown in profile (defaults to PhoenixVencord)", "顯示於個人檔案中的活動名稱（預設為 PhoenixVencord）", "显示在个人资料中的活动名称（默认为 PhoenixVencord）", "プロフィールに表示されるアクティビティ名（デフォルトは PhoenixVencord）", "프로필에 표시되는 활동 이름 (기본값: PhoenixVencord)", "Im Profil angezeigter Aktivitätsname (Standard: PhoenixVencord)", "Nom de l'activité affiché dans le profil (par défaut PhoenixVencord)", "Nombre de la actividad que se muestra en el perfil (por defecto PhoenixVencord)", "Nome da atividade exibido no perfil (padrão: PhoenixVencord)", "Название активности, отображаемое в профиле (по умолчанию PhoenixVencord)"]),
        ("customRPC", "type") => Some(&["Activity type (0=Playing, 1=Streaming, 2=Listening, 3=Watching, 5=Competing)", "活動類型（0=遊玩中、1=直播中、2=聆聽中、3=觀看中、5=競爭中）", "活动类型（0=正在玩、1=正在直播、2=正在聆听、3=正在观看、5=正在竞争）", "アクティビティの種類（0=プレイ中、1=配信中、2=聴取中、3=視聴中、5=競争中）", "활동 유형 (0=플레이 중, 1=스트리밍 중, 2=듣는 중, 3=시청 중, 5=경쟁 중)", "Aktivitätstyp (0=Spielt, 1=Streamt, 2=Hört, 3=Schaut, 5=Konkurriert)", "Type d'activité (0=Joue, 1=Diffuse, 2=Écoute, 3=Regarde, 5=Concourt)", "Tipo de actividad (0=Jugando, 1=Transmitiendo, 2=Escuchando, 3=Viendo, 5=Compitiendo)", "Tipo de atividade (0=Jogando, 1=Transmitindo, 2=Ouvindo, 3=Assistindo, 5=Competindo)", "Тип активности (0=Играет, 1=Транслирует, 2=Слушает, 3=Смотрит, 5=Соревнуется)"]),
        ("customRPC", "streamLink") => Some(&["Twitch/YouTube stream URL when type=1 (Streaming)", "type=1（直播中）時的 Twitch/YouTube 直播 URL", "type=1（正在直播）时的 Twitch/YouTube 直播 URL", "type=1（配信中）の Twitch/YouTube 配信 URL", "type=1(스트리밍 중)일 때의 Twitch/YouTube 스트리밍 URL", "Twitch/YouTube-Stream-URL, wenn type=1 (Streamt)", "URL du flux Twitch/YouTube lorsque type=1 (Diffusion)", "URL de transmisión de Twitch/YouTube cuando type=1 (Transmitiendo)", "URL da transmissão do Twitch/YouTube quando type=1 (Transmitindo)", "URL трансляции Twitch/YouTube при type=1 (Трансляция)"]),
        ("customRPC", "details") => Some(&["First line of activity details", "活動詳細資訊的第一行", "活动详细信息的第一行", "アクティビティ詳細の 1 行目", "활동 세부 정보의 첫 번째 줄", "Erste Zeile der Aktivitätsdetails", "Première ligne des détails de l'activité", "Primera línea de los detalles de la actividad", "Primeira linha dos detalhes da atividade", "Первая строка подробностей активности"]),
        ("customRPC", "detailsURL") => Some(&["Clickable URL for details line", "詳細資訊行的可點擊 URL", "详细信息行的可点击 URL", "詳細行のクリック可能な URL", "세부 정보 줄의 클릭 가능한 URL", "Klickbare URL für die Details-Zeile", "URL cliquable pour la ligne de détails", "URL en la que se puede hacer clic para la línea de detalles", "URL clicável para a linha de detalhes", "Кликабельный URL для строки подробностей"]),
        ("customRPC", "state") => Some(&["Second line of activity state", "活動狀態的第二行", "活动状态的第二行", "アクティビティ状態の 2 行目", "활동 상태의 두 번째 줄", "Zweite Zeile des Aktivitätszustands", "Deuxième ligne de l'état de l'activité", "Segunda línea del estado de la actividad", "Segunda linha do estado da atividade", "Вторая строка состояния активности"]),
        ("customRPC", "stateURL") => Some(&["Clickable URL for state line", "狀態行的可點擊 URL", "状态行的可点击 URL", "ステート行のクリック可能な URL", "상태 줄의 클릭 가능한 URL", "Klickbare URL für die Zustandszeile", "URL cliquable pour la ligne d'état", "URL en la que se puede hacer clic para la línea de estado", "URL clicável para a linha de estado", "Кликабельный URL для строки состояния"]),
        ("customRPC", "timestampMode") => Some(&["Timestamp mode: none, now, or custom", "時間戳記模式：none、now 或 custom", "时间戳模式：none、now 或 custom", "タイムスタンプモード：none、now、または custom", "타임스탬프 모드: none, now 또는 custom", "Zeitstempelmodus: none, now oder custom", "Mode d'horodatage : none, now ou custom", "Modo de marca de tiempo: none, now o custom", "Modo de carimbo de data/hora: none, now ou custom", "Режим временной метки: none, now или custom"]),
        ("customRPC", "startTime") => Some(&["Custom start timestamp (epoch ms) when timestampMode=custom", "timestampMode=custom 時的自訂開始時間戳記（epoch 毫秒）", "timestampMode=custom 时的自定义开始时间戳（epoch 毫秒）", "timestampMode=custom のときのカスタム開始タイムスタンプ（epoch ミリ秒）", "timestampMode=custom일 때 사용자 지정 시작 타임스탬프 (epoch 밀리초)", "Benutzerdefinierter Start-Zeitstempel (Epoch-Millisekunden), wenn timestampMode=custom", "Horodatage de début personnalisé (ms epoch) lorsque timestampMode=custom", "Marca de tiempo de inicio personalizada (ms de época) cuando timestampMode=custom", "Carimbo de data/hora de início personalizado (ms de época) quando timestampMode=custom", "Пользовательская временная метка начала (мс эпохи) при timestampMode=custom"]),
        ("customRPC", "endTime") => Some(&["Custom end timestamp (epoch ms) when timestampMode=custom", "timestampMode=custom 時的自訂結束時間戳記（epoch 毫秒）", "timestampMode=custom 时的自定义结束时间戳（epoch 毫秒）", "timestampMode=custom のときのカスタム終了タイムスタンプ（epoch ミリ秒）", "timestampMode=custom일 때 사용자 지정 종료 타임스탬프 (epoch 밀리초)", "Benutzerdefinierter End-Zeitstempel (Epoch-Millisekunden), wenn timestampMode=custom", "Horodatage de fin personnalisé (ms epoch) lorsque timestampMode=custom", "Marca de tiempo de finalización personalizada (ms de época) cuando timestampMode=custom", "Carimbo de data/hora de término personalizado (ms de época) quando timestampMode=custom", "Пользовательская временная метка окончания (мс эпохи) при timestampMode=custom"]),
        ("customRPC", "imageBig") => Some(&["Large image URL or asset key", "大圖示 URL 或素材索引鍵", "大图标 URL 或素材键", "大きな画像の URL またはアセットキー", "큰 이미지 URL 또는 에셋 키", "URL oder Asset-Schlüssel für großes Bild", "URL ou clé d'asset de la grande image", "URL o clave de recurso de la imagen grande", "URL ou chave de recurso da imagem grande", "URL или ключ ресурса большого изображения"]),
        ("customRPC", "imageBigURL") => Some(&["Clickable URL for large image", "大圖示的可點擊 URL", "大图标的可点击 URL", "大きな画像のクリック可能な URL", "큰 이미지의 클릭 가능한 URL", "Klickbare URL für das große Bild", "URL cliquable pour la grande image", "URL en la que se puede hacer clic para la imagen grande", "URL clicável para a imagem grande", "Кликабельный URL для большого изображения"]),
        ("customRPC", "imageBigTooltip") => Some(&["Hover tooltip for large image", "大圖示的懸停工具提示", "大图标的悬停工具提示", "大きな画像のホバーツールチップ", "큰 이미지의 호버 도움말", "Tooltip beim Überfahren des großen Bildes", "Info-bulle au survol de la grande image", "Información sobre herramientas al pasar el cursor por la imagen grande", "Dica ao passar o mouse sobre a imagem grande", "Всплывающая подсказка при наведении на большое изображение"]),
        ("customRPC", "imageSmall") => Some(&["Small image URL or asset key", "小圖示 URL 或素材金鑰", "小图标 URL 或素材键", "小さい画像の URL またはアセットキー", "작은 이미지 URL 또는 에셋 키", "URL oder Asset-Schlüssel für kleines Bild", "URL ou clé d'asset pour la petite image", "URL o clave de recurso de la imagen pequeña", "URL ou chave de asset da imagem pequena", "URL или ключ ресурса для маленького изображения"]),
        ("customRPC", "imageSmallURL") => Some(&["Clickable URL for small image", "小圖示的可點擊 URL", "小图标的可点击 URL", "小さい画像のクリック可能な URL", "작은 이미지의 클릭 가능한 URL", "Klickbare URL für das kleine Bild", "URL cliquable pour la petite image", "URL enlazable para la imagen pequeña", "URL clicável da imagem pequena", "URL-ссылка для маленького изображения"]),
        ("customRPC", "imageSmallTooltip") => Some(&["Hover tooltip for small image", "小圖示的滑鼠懸停工具提示", "小图标的悬停工具提示", "小さい画像のホバーツールチップ", "작은 이미지의 호버 툴팁", "Hover-Tooltip für das kleine Bild", "Info-bulle au survol de la petite image", "Información al pasar el cursor sobre la imagen pequeña", "Dica ao passar o mouse na imagem pequena", "Всплывающая подсказка для маленького изображения"]),
        ("customRPC", "buttonOneText") => Some(&["First button label", "第一個按鈕標籤", "第一个按钮标签", "1 つ目のボタンのラベル", "첫 번째 버튼 라벨", "Beschriftung der ersten Schaltfläche", "Libellé du premier bouton", "Etiqueta del primer botón", "Rótulo do primeiro botão", "Надпись первой кнопки"]),
        ("customRPC", "buttonOneURL") => Some(&["First button URL", "第一個按鈕 URL", "第一个按钮 URL", "1 つ目のボタンの URL", "첫 번째 버튼 URL", "URL der ersten Schaltfläche", "URL du premier bouton", "URL del primer botón", "URL do primeiro botão", "URL первой кнопки"]),
        ("customRPC", "buttonTwoText") => Some(&["Second button label", "第二個按鈕標籤", "第二个按钮标签", "2 つ目のボタンのラベル", "두 번째 버튼 라벨", "Beschriftung der zweiten Schaltfläche", "Libellé du deuxième bouton", "Etiqueta del segundo botón", "Rótulo do segundo botão", "Надпись второй кнопки"]),
        ("customRPC", "buttonTwoURL") => Some(&["Second button URL", "第二個按鈕 URL", "第二个按钮 URL", "2 つ目のボタンの URL", "두 번째 버튼 URL", "URL der zweiten Schaltfläche", "URL du deuxième bouton", "URL del segundo botón", "URL do segundo botão", "URL второй кнопки"]),
        ("customRPC", "partySize") => Some(&["Current party size (requires partyMaxSize > 0)", "目前的派對人數（需要 partyMaxSize > 0）", "当前派对人数（需要 partyMaxSize > 0）", "現在のパーティー人数（partyMaxSize > 0 が必要）", "현재 파티 인원 (partyMaxSize > 0 필요)", "Aktuelle Party-Größe (erfordert partyMaxSize > 0)", "Taille actuelle du groupe (nécessite partyMaxSize > 0)", "Tamaño actual del grupo (requiere partyMaxSize > 0)", "Tamanho atual do grupo (requer partyMaxSize > 0)", "Текущий размер группы (требуется partyMaxSize > 0)"]),
        ("customRPC", "partyMaxSize") => Some(&["Maximum party size", "派對人數上限", "派对人数上限", "パーティーの最大人数", "최대 파티 인원", "Maximale Party-Größe", "Taille maximale du groupe", "Tamaño máximo del grupo", "Tamanho máximo do grupo", "Максимальный размер группы"]),
        ("disableCallIdle", "blockIdleStatus") => Some(&["Keep your status from automatically switching to Idle during calls", "通話期間防止狀態自動切換為閒置", "通话期间防止状态自动切换为空闲", "通話中にステータスが自動で退席中に切り替わるのを防ぎます", "통화 중 상태가 자동으로 자리 비움으로 전환되는 것을 방지합니다", "Verhindert das automatische Wechseln in den Leerlauf während Anrufen", "Empêche votre statut de passer automatiquement en inactif pendant les appels", "Evita que tu estado cambie automáticamente a Ausente durante las llamadas", "Impede que seu status mude automaticamente para Ausente durante chamadas", "Не даёт статусу автоматически переключаться в «Неактивен» во время звонков"]),
        ("experiments", "enableStaffFlag") => Some(&["Unlock Discord Experiments and Developer Options in User Settings", "在使用者設定中解鎖 Discord 實驗功能與開發者選項", "在用户设置中解锁 Discord 实验功能与开发者选项", "ユーザー設定で Discord の実験機能と開発者向けオプションを解放します", "사용자 설정에서 Discord 실험 기능 및 개발자 옵션을 잠금 해제합니다", "Schaltet Discord-Experimente und Entwickleroptionen in den Benutzereinstellungen frei", "Débloque les expériences Discord et les options développeur dans les paramètres utilisateur", "Desbloquea los experimentos de Discord y las opciones de desarrollador en los ajustes de usuario", "Desbloqueia os Experimentos do Discord e as Opções de Desenvolvedor nas Configurações de Usuário", "Открывает эксперименты Discord и опции разработчика в настройках пользователя"]),
        ("fakeNitro", "enableEmojiBypass") => Some(&["Allow sending custom emojis as image links", "允許以圖片連結傳送自訂表情符號", "允许以图片链接发送自定义表情符号", "カスタム絵文字を画像リンクとして送信できるようにします", "사용자 지정 이모지를 이미지 링크로 보낼 수 있습니다", "Erlaubt das Senden benutzerdefinierter Emojis als Bildlinks", "Autorise l'envoi d'émojis personnalisés sous forme de liens d'image", "Permite enviar emojis personalizados como enlaces de imagen", "Permite enviar emojis personalizados como links de imagem", "Позволяет отправлять пользовательские эмодзи в виде ссылок на изображения"]),
        ("fakeNitro", "emojiSize") => Some(&["Emoji image size in pixels (e.g. 48)", "表情符號圖片大小（像素，例如 48）", "表情符号图片大小（像素，例如 48）", "絵文字画像のサイズ（ピクセル、例: 48）", "이모지 이미지 크기(픽셀, 예: 48)", "Größe des Emoji-Bilds in Pixeln (z. B. 48)", "Taille de l'image de l'émoji en pixels (par ex. 48)", "Tamaño de la imagen del emoji en píxeles (p. ej. 48)", "Tamanho da imagem do emoji em pixels (ex.: 48)", "Размер изображения эмодзи в пикселях (например, 48)"]),
        ("fakeNitro", "enableStickerBypass") => Some(&["Allow sending custom stickers as image links", "允許以圖片連結傳送自訂貼圖", "允许以图片链接发送自定义贴纸", "カスタムスタンプを画像リンクとして送信できるようにする", "사용자 지정 스티커를 이미지 링크로 전송 허용", "Erlaubt das Senden benutzerdefinierter Sticker als Bildlinks", "Autoriser l'envoi d'autocollants personnalisés sous forme de liens d'image", "Permitir enviar stickers personalizados como enlaces de imagen", "Permitir enviar figurinhas personalizadas como links de imagem", "Позволяет отправлять пользовательские стикеры в виде ссылок на изображения"]),
        ("fakeNitro", "stickerSize") => Some(&["Sticker image size in pixels (e.g. 160)", "貼圖圖片大小（像素，例如 160）", "贴纸图片大小（像素，例如 160）", "スタンプ画像のサイズ（ピクセル、例：160）", "스티커 이미지 크기(픽셀, 예: 160)", "Stickerbildgröße in Pixeln (z. B. 160)", "Taille de l'image de l'autocollant en pixels (ex. 160)", "Tamaño de la imagen del sticker en píxeles (p. ej. 160)", "Tamanho da imagem da figurinha em pixels (ex.: 160)", "Размер изображения стикера в пикселях (например, 160)"]),
        ("fakeNitro", "transformEmojis") => Some(&["Convert custom emojis in your messages into shareable emoji images", "將訊息中的自訂表情符號轉換為可分享的表情圖片", "将消息中的自定义表情符号转换为可分享的表情图片", "メッセージ内のカスタム絵文字を共有可能な絵文字画像に変換", "메시지의 사용자 지정 이모지를 공유 가능한 이모지 이미지로 변환", "Wandelt benutzerdefinierte Emojis in Ihren Nachrichten in teilbare Emoji-Bilder um", "Convertit les émojis personnalisés de vos messages en images d'émoji partageables", "Convierte los emojis personalizados de tus mensajes en imágenes de emoji compartibles", "Converte emojis personalizados nas suas mensagens em imagens de emoji compartilháveis", "Преобразует пользовательские эмодзи в ваших сообщениях в изображения эмодзи"]),
        ("fakeNitro", "transformCompoundSentence") => Some(&["Transform emojis/stickers even inside compound sentences", "即使在複合句子中也轉換表情符號／貼圖", "即使在复合句子中也转换表情符号／贴纸", "複合文の中でも絵文字やスタンプを変換する", "복합 문장 안에서도 이모지/스티커 변환", "Emojis/Sticker auch in zusammengesetzten Sätzen umwandeln", "Transformer les émojis/autocollants même dans les phrases composées", "Transformar emojis/stickers incluso dentro de oraciones compuestas", "Transformar emojis/figurinhas mesmo dentro de frases compostas", "Преобразовывать эмодзи/стикеры даже внутри составных предложений"]),
        ("fakeNitro", "useHyperLinks") => Some(&["Format fake emojis as markdown hyperlinks [name](url)", "將假表情符號格式化為 Markdown 超連結 [name](url)", "将假表情符号格式化为 Markdown 超链接 [name](url)", "偽絵文字を Markdown ハイパーリンク [name](url) として整形", "가짜 이모지를 마크다운 하이퍼링크 [name](url)로 형식 지정", "Gefälschte Emojis als Markdown-Hyperlinks [name](url) formatieren", "Formater les faux émojis en hyperliens Markdown [name](url)", "Formatear emojis falsos como hipervínculos Markdown [name](url)", "Formatar emojis falsos como hiperlinks Markdown [name](url)", "Форматировать поддельные эмодзи как Markdown-гиперссылки [name](url)"]),
        ("fakeNitro", "hyperLinkText") => Some(&["Hyperlink label template ({{NAME}} = emoji name)", "超連結標籤範本（{{NAME}} = 表情符號名稱）", "超链接标签模板（{{NAME}} = 表情符号名称）", "ハイパーリンクラベルのテンプレート（{{NAME}} = 絵文字名）", "하이퍼링크 레이블 템플릿 ({{NAME}} = 이모지 이름)", "Vorlage für Hyperlink-Beschriftung ({{NAME}} = Emoji-Name)", "Modèle d'étiquette de lien hypertexte ({{NAME}} = nom de l'émoji)", "Plantilla de etiqueta de hipervínculo ({{NAME}} = nombre del emoji)", "Modelo de rótulo do hiperlink ({{NAME}} = nome do emoji)", "Шаблон подписи гиперссылки ({{NAME}} = имя эмодзи)"]),
        ("fakeNitro", "unlockClientThemes") => Some(&["Unlock Discord's built-in Nitro themes locally on your client", "在本地端解鎖 Discord 內建的 Nitro 主題", "在本地端解锁 Discord 内置的 Nitro 主题", "クライアント側で Discord 組み込みの Nitro テーマを解放", "클라이언트에서 Discord 기본 Nitro 테마 잠금 해제", "Schaltet Discords integrierte Nitro-Designs lokal frei", "Débloque localement les thèmes Nitro intégrés de Discord", "Desbloquea localmente los temas Nitro integrados de Discord", "Desbloqueia localmente os temas Nitro integrados do Discord", "Локально разблокирует встроенные темы Nitro в Discord"]),
        ("fakeProfileThemes", "nitroFirst") => Some(&["Use the user's real Nitro profile colors when available", "若使用者已有真正的 Nitro 個人檔案配色則優先使用", "若用户已有真正的 Nitro 个人资料配色则优先使用", "本物の Nitro プロフィールカラーがある場合はそちらを優先", "실제 Nitro 프로필 색상이 있으면 우선 사용", "Echte Nitro-Profilfarben verwenden, wenn vorhanden", "Utiliser les vraies couleurs de profil Nitro si disponibles", "Usar los colores reales de perfil Nitro cuando estén disponibles", "Usar as cores reais de perfil Nitro quando disponíveis", "Использовать настоящие цвета профиля Nitro, если они доступны"]),
        ("fixImagesQuality", "originalImagesInChat") => Some(&["Also load full-resolution images directly in chat (off by default)", "同時在聊天室中直接載入原始高畫質圖片（預設關閉）", "同时在聊天中直接加载原始高画质图片（默认关闭）", "チャット内でもフル解像度の画像を直接読み込む（既定ではオフ）", "채팅에서도 원본 고화질 이미지를 직접 불러오기(기본값 꺼짐)", "Auch im Chat Bilder in voller Auflösung direkt laden (standardmäßig aus)", "Charger aussi les images en pleine résolution directement dans le chat (désactivé par défaut)", "Cargar también las imágenes en resolución completa directamente en el chat (desactivado por defecto)", "Carregar também as imagens em resolução total diretamente no chat (desativado por padrão)", "Также загружать изображения в полном разрешении прямо в чате (по умолчанию выкл.)"]),
        ("forceOwnerCrown", "showOfflineOwner") => Some(&["Force showing the guild owner with the owner crown even when offline", "即使擁有者處於離線狀態，也在成員清單強制顯示擁有者與皇冠", "即使所有者处于离线状态，也在成员列表强制显示所有者与皇冠", "オーナーがオフラインでもメンバー一覧にオーナー王冠を強制表示", "소유자가 오프라인이어도 멤버 목록에 소유자 왕관을 강제 표시", "Zeigt den Serverbesitzer auch offline mit der Besitzerkrone an", "Force l'affichage du propriétaire du serveur avec la couronne même hors ligne", "Fuerza mostrar al propietario del servidor con la corona aunque esté desconectado", "Força exibir o proprietário do servidor com a coroa mesmo offline", "Принудительно показывать владельца сервера с короной даже в офлайне"]),
        ("gameActivityToggle", "hideActivity") => Some(&["Hide your current game and activity status from other users", "對其他使用者隱藏你目前的遊戲與活動狀態", "对其他用户隐藏你当前的游戏与活动状态", "現在のゲームとアクティビティのステータスを他のユーザーから隠します", "현재 게임 및 활동 상태를 다른 사용자에게 숨깁니다", "Verbirgt deinen aktuellen Spiel- und Aktivitätsstatus vor anderen Nutzern", "Masque votre jeu actuel et votre statut d'activité aux autres utilisateurs", "Oculta tu juego actual y tu estado de actividad a los demás usuarios", "Oculta seu jogo atual e status de atividade de outros usuários", "Скрывает вашу текущую игру и статус активности от других пользователей"]),
        ("ignoreActivities", "listMode") => Some(&["Filter mode: Blacklist (hide listed) or Whitelist (only keep listed)", "篩選模式：黑名單（隱藏清單中的項目）或白名單（僅保留清單中的項目）", "筛选模式：黑名单（隐藏列表中的项目）或白名单（仅保留列表中的项目）", "フィルターモード：ブラックリスト（記載項目を隠す）またはホワイトリスト（記載項目のみ保持）", "필터 모드: 블랙리스트(목록 항목 숨김) 또는 화이트리스트(목록 항목만 유지)", "Filtermodus: Blacklist (Aufgeführte ausblenden) oder Whitelist (nur Aufgeführte behalten)", "Mode de filtrage : liste noire (masquer les éléments listés) ou liste blanche (ne garder que les éléments listés)", "Modo de filtrado: lista negra (ocultar los listados) o lista blanca (conservar solo los listados)", "Modo de filtro: lista negra (ocultar os listados) ou lista branca (manter apenas os listados)", "Режим фильтрации: чёрный список (скрыть перечисленные) или белый список (оставить только перечисленные)"]),
        ("ignoreActivities", "idsList") => Some(&["Comma-separated application IDs to filter", "以逗號分隔的應用程式 ID 以供篩選", "以逗号分隔的应用程序 ID 以供筛选", "カンマ区切りのアプリケーション ID（フィルター対象）", "쉼표로 구분된 필터링할 애플리케이션 ID", "Kommagetrennte Anwendungs-IDs zum Filtern", "ID d'application séparés par des virgules à filtrer", "ID de aplicación separados por comas para filtrar", "IDs de aplicativo separados por vírgula para filtrar", "ID приложений через запятую для фильтрации"]),
        ("ignoreActivities", "ignoredNames") => Some(&["Comma-separated activity names to filter (case-insensitive)", "以逗號分隔的活動名稱，用於篩選（不區分大小寫）", "以逗号分隔的活动名称，用于筛选（不区分大小写）", "フィルタリングするアクティビティ名のカンマ区切りリスト（大文字小文字を区別しない）", "필터링할 활동 이름의 쉼표로 구분된 목록 (대소문자 구분 없음)", "Kommagetrennte Aktivitätsnamen zum Filtern (Groß-/Kleinschreibung wird ignoriert)", "Noms d'activités séparés par des virgules à filtrer (insensible à la casse)", "Nombres de actividades separados por comas para filtrar (sin distinguir mayúsculas)", "Nomes de atividades separados por vírgula para filtrar (sem diferenciar maiúsculas)", "Названия активностей через запятую для фильтрации (без учёта регистра)"]),
        ("ignoreActivities", "whitelistMode") => Some(&["Legacy alias for listMode=Whitelist", "listMode=Whitelist 的舊版別名", "listMode=Whitelist 的旧版别名", "listMode=Whitelist の旧式エイリアス", "listMode=Whitelist의 레거시 별칭", "Veralteter Alias für listMode=Whitelist", "Ancien alias pour listMode=Whitelist", "Alias heredado de listMode=Whitelist", "Alias legado para listMode=Whitelist", "Устаревший псевдоним для listMode=Whitelist"]),
        ("ignoreActivities", "ignorePlaying") => Some(&["Ignore all Playing (type 0) activities", "忽略所有「正在玩」(類型 0) 的活動", "忽略所有“正在玩”(类型 0)的活动", "すべての「プレイ中」(タイプ 0) アクティビティを無視", "모든 \"플레이 중\"(유형 0) 활동 무시", "Alle \"Spielt\"-Aktivitäten (Typ 0) ignorieren", "Ignorer toutes les activités « Jouer » (type 0)", "Ignorar todas las actividades \"Jugando\" (tipo 0)", "Ignorar todas as atividades \"Jogando\" (tipo 0)", "Игнорировать все активности «Играет» (тип 0)"]),
        ("ignoreActivities", "ignoreStreaming") => Some(&["Ignore all Streaming (type 1) activities", "忽略所有「正在直播」(類型 1) 的活動", "忽略所有“正在直播”(类型 1)的活动", "すべての「配信中」(タイプ 1) アクティビティを無視", "모든 \"방송 중\"(유형 1) 활동 무시", "Alle \"Streamt\"-Aktivitäten (Typ 1) ignorieren", "Ignorer toutes les activités « Diffuser » (type 1)", "Ignorar todas las actividades \"Transmitiendo\" (tipo 1)", "Ignorar todas as atividades \"Transmitindo\" (tipo 1)", "Игнорировать все активности «Стримит» (тип 1)"]),
        ("ignoreActivities", "ignoreListening") => Some(&["Ignore all Listening (type 2) activities", "忽略所有「正在聆聽」(類型 2) 的活動", "忽略所有“正在聆听”(类型 2)的活动", "すべての「リスニング中」(タイプ 2) アクティビティを無視", "모든 \"듣는 중\"(유형 2) 활동 무시", "Alle \"Hört zu\"-Aktivitäten (Typ 2) ignorieren", "Ignorer toutes les activités « Écouter » (type 2)", "Ignorar todas las actividades \"Escuchando\" (tipo 2)", "Ignorar todas as atividades \"Ouvindo\" (tipo 2)", "Игнорировать все активности «Слушает» (тип 2)"]),
        ("ignoreActivities", "ignoreWatching") => Some(&["Ignore all Watching (type 3) activities", "忽略所有「正在觀看」(類型 3) 的活動", "忽略所有“正在观看”(类型 3)的活动", "すべての「視聴中」(タイプ 3) アクティビティを無視", "모든 \"시청 중\"(유형 3) 활동 무시", "Alle \"Schaut zu\"-Aktivitäten (Typ 3) ignorieren", "Ignorer toutes les activités « Regarder » (type 3)", "Ignorar todas las actividades \"Viendo\" (tipo 3)", "Ignorar todas as atividades \"Assistindo\" (tipo 3)", "Игнорировать все активности «Смотрит» (тип 3)"]),
        ("ignoreActivities", "ignoreCompeting") => Some(&["Ignore all Competing (type 5) activities", "忽略所有「正在參賽」(類型 5) 的活動", "忽略所有“正在参赛”(类型 5)的活动", "すべての「参加中」(タイプ 5) アクティビティを無視", "모든 \"경쟁 중\"(유형 5) 활동 무시", "Alle \"Konkurriert\"-Aktivitäten (Typ 5) ignorieren", "Ignorer toutes les activités « Concourir » (type 5)", "Ignorar todas las actividades \"Compitiendo\" (tipo 5)", "Ignorar todas as atividades \"Competindo\" (tipo 5)", "Игнорировать все активности «Соревнуется» (тип 5)"]),
        ("messageLogger", "deleteStyle") => Some(&["The style of deleted messages", "已刪除訊息的顯示樣式", "已删除消息的显示样式", "削除されたメッセージの表示スタイル", "삭제된 메시지의 표시 스타일", "Der Stil gelöschter Nachrichten", "Le style des messages supprimés", "El estilo de los mensajes eliminados", "O estilo das mensagens excluídas", "Стиль отображения удалённых сообщений"]),
        ("messageLogger", "logDeletes") => Some(&["Whether to log deleted messages", "是否記錄已刪除的訊息", "是否记录已删除的消息", "削除されたメッセージを記録するかどうか", "삭제된 메시지를 기록할지 여부", "Ob gelöschte Nachrichten protokolliert werden", "Indique si les messages supprimés doivent être enregistrés", "Si se deben registrar los mensajes eliminados", "Se as mensagens excluídas devem ser registradas", "Записывать ли удалённые сообщения"]),
        ("messageLogger", "collapseDeleted") => Some(&["Whether to collapse deleted messages, similar to blocked messages", "是否摺疊已刪除的訊息，類似於被封鎖的訊息", "是否折叠已删除的消息，类似于被屏蔽的消息", "ブロックされたメッセージと同様に、削除されたメッセージを折りたたむかどうか", "차단된 메시지처럼 삭제된 메시지를 접을지 여부", "Ob gelöschte Nachrichten ähnlich wie blockierte Nachrichten eingeklappt werden", "Indique si les messages supprimés doivent être réduits, comme les messages bloqués", "Si se deben contraer los mensajes eliminados, de forma similar a los mensajes bloqueados", "Se as mensagens excluídas devem ser recolhidas, semelhante às mensagens bloqueadas", "Сворачивать ли удалённые сообщения, как заблокированные"]),
        ("messageLogger", "logEdits") => Some(&["Whether to log edited messages", "是否記錄已編輯的訊息", "是否记录已编辑的消息", "編集されたメッセージを記録するかどうか", "수정된 메시지를 기록할지 여부", "Ob bearbeitete Nachrichten protokolliert werden", "Indique si les messages modifiés doivent être enregistrés", "Si se deben registrar los mensajes editados", "Se as mensagens editadas devem ser registradas", "Записывать ли изменённые сообщения"]),
        ("messageLogger", "logDeletedAttachments") => Some(&["Whether to log deleted attachments", "是否記錄已刪除的附件", "是否记录已删除的附件", "削除された添付ファイルを記録するかどうか", "삭제된 첨부파일을 기록할지 여부", "Ob gelöschte Anhänge protokolliert werden", "Indique si les pièces jointes supprimées doivent être enregistrées", "Si se deben registrar los archivos adjuntos eliminados", "Se os anexos excluídos devem ser registrados", "Записывать ли удалённые вложения"]),
        ("messageLogger", "inlineEdits") => Some(&["Whether to display edit history as part of message content", "是否將編輯歷史顯示為訊息內容的一部分", "是否将编辑历史显示为消息内容的一部分", "編集履歴をメッセージ内容の一部として表示するかどうか", "수정 기록을 메시지 내용의 일부로 표시할지 여부", "Ob der Bearbeitungsverlauf als Teil des Nachrichteninhalts angezeigt wird", "Indique si l'historique des modifications doit être affiché dans le contenu du message", "Si se debe mostrar el historial de ediciones como parte del contenido del mensaje", "Se o histórico de edições deve ser exibido como parte do conteúdo da mensagem", "Показывать ли историю изменений как часть содержимого сообщения"]),
        ("messageLogger", "ignoreBots") => Some(&["Whether to ignore messages by bots", "是否忽略機器人發送的訊息", "是否忽略机器人发送的消息", "ボットによるメッセージを無視するかどうか", "봇이 보낸 메시지를 무시할지 여부", "Ob Nachrichten von Bots ignoriert werden", "Indique si les messages des bots doivent être ignorés", "Si se deben ignorar los mensajes de bots", "Se as mensagens de bots devem ser ignoradas", "Игнорировать ли сообщения от ботов"]),
        ("messageLogger", "ignoreSelf") => Some(&["Whether to ignore messages by yourself", "是否忽略自己發送的訊息", "是否忽略自己发送的消息", "自分自身のメッセージを無視するかどうか", "자신이 보낸 메시지를 무시할지 여부", "Ob eigene Nachrichten ignoriert werden", "Indique si vos propres messages doivent être ignorés", "Si se deben ignorar tus propios mensajes", "Se as suas próprias mensagens devem ser ignoradas", "Игнорировать ли собственные сообщения"]),
        ("messageLogger", "ignoreUsers") => Some(&["Comma-separated list of user IDs to ignore", "以逗號分隔要忽略的使用者 ID 清單", "以逗号分隔要忽略的用户 ID 列表", "無視するユーザー ID のカンマ区切りリスト", "무시할 사용자 ID의 쉼표로 구분된 목록", "Kommagetrennte Liste der zu ignorierenden Benutzer-IDs", "Liste d'ID d'utilisateurs à ignorer, séparés par des virgules", "Lista de ID de usuarios a ignorar, separados por comas", "Lista de IDs de usuários a ignorar, separados por vírgula", "Список ID пользователей для игнорирования через запятую"]),
        ("messageLogger", "ignoreChannels") => Some(&["Comma-separated list of channel IDs to ignore", "以逗號分隔的頻道 ID 清單，將予以忽略", "以逗号分隔的频道 ID 列表，将被忽略", "無視するチャンネル ID のカンマ区切りリスト", "무시할 채널 ID의 쉼표로 구분된 목록", "Kommagetrennte Liste der zu ignorierenden Kanal-IDs", "Liste d'ID de salons à ignorer, séparés par des virgules", "Lista de ID de canales a ignorar, separados por comas", "Lista de IDs de canais a ignorar, separados por vírgulas", "Список ID каналов для игнорирования через запятую"]),
        ("messageLogger", "ignoreGuilds") => Some(&["Comma-separated list of guild IDs to ignore", "以逗號分隔的伺服器 ID 清單，將予以忽略", "以逗号分隔的服务器 ID 列表，将被忽略", "無視するサーバー ID のカンマ区切りリスト", "무시할 서버 ID의 쉼표로 구분된 목록", "Kommagetrennte Liste der zu ignorierenden Server-IDs", "Liste d'ID de serveurs à ignorer, séparés par des virgules", "Lista de ID de servidores a ignorar, separados por comas", "Lista de IDs de servidores a ignorar, separados por vírgulas", "Список ID серверов для игнорирования через запятую"]),
        ("newGuildSettings", "guild") => Some(&["Mute newly joined guilds automatically", "自動將新加入的伺服器靜音", "自动将新加入的服务器静音", "新しく参加したサーバーを自動的にミュート", "새로 가입한 서버를 자동으로 음소거", "Neu beigetretene Server automatisch stummschalten", "Mettre automatiquement en sourdine les serveurs nouvellement rejoints", "Silenciar automáticamente los servidores recién unidos", "Silenciar automaticamente os servidores recém-entrados", "Автоматически отключать уведомления на новых серверах"]),
        ("newGuildSettings", "messages") => Some(&["Default message notifications (0=All, 1=Only @mentions, 2=Nothing, 3=Server Default)", "預設訊息通知（0=全部，1=僅 @提及，2=不通知，3=伺服器預設）", "默认消息通知（0=全部，1=仅 @提及，2=不通知，3=服务器默认）", "デフォルトのメッセージ通知（0=すべて、1=@メンションのみ、2=なし、3=サーバーのデフォルト）", "기본 메시지 알림 (0=모두, 1=@멘션만, 2=없음, 3=서버 기본값)", "Standard-Benachrichtigungen für Nachrichten (0=Alle, 1=Nur @Erwähnungen, 2=Nichts, 3=Serverstandard)", "Notifications de messages par défaut (0=Toutes, 1=Mentions @ uniquement, 2=Aucune, 3=Par défaut du serveur)", "Notificaciones de mensajes predeterminadas (0=Todos, 1=Solo @menciones, 2=Ninguna, 3=Predeterminado del servidor)", "Notificações de mensagens padrão (0=Tudo, 1=Somente @menções, 2=Nada, 3=Padrão do servidor)", "Уведомления о сообщениях по умолчанию (0=Все, 1=Только @упоминания, 2=Ничего, 3=По умолчанию сервера)"]),
        ("newGuildSettings", "everyone") => Some(&["Suppress @everyone and @here by default", "預設停用 @everyone 與 @here", "默认屏蔽 @everyone 和 @here", "デフォルトで @everyone と @here を抑制", "기본적으로 @everyone 및 @here 억제", "@everyone und @here standardmäßig unterdrücken", "Supprimer @everyone et @here par défaut", "Suprimir @everyone y @here de forma predeterminada", "Suprimir @everyone e @here por padrão", "По умолчанию подавлять @everyone и @here"]),
        ("newGuildSettings", "role") => Some(&["Suppress all role @mentions by default", "預設停用所有身分組 @提及", "默认屏蔽所有身份组 @提及", "デフォルトですべてのロール @メンションを抑制", "기본적으로 모든 역할 @멘션 억제", "Alle Rollen-@Erwähnungen standardmäßig unterdrücken", "Supprimer toutes les @mentions de rôle par défaut", "Suprimir todas las @menciones de roles de forma predeterminada", "Suprimir todas as @menções de cargos por padrão", "По умолчанию подавлять все @упоминания ролей"]),
        ("newGuildSettings", "highlights") => Some(&["Mute highlights automatically", "自動將重點提示靜音", "自动将高亮提示静音", "ハイライトを自動的にミュート", "하이라이트 자동 음소거", "Hervorhebungen automatisch stummschalten", "Mettre automatiquement les mises en surbrillance en sourdine", "Silenciar destacados automáticamente", "Silenciar destaques automaticamente", "Автоматически отключать уведомления о выделениях"]),
        ("newGuildSettings", "events") => Some(&["Mute new events automatically", "自動將新活動靜音", "自动将新活动静音", "新しいイベントを自動的にミュート", "새 이벤트 자동 음소거", "Neue Events automatisch stummschalten", "Mettre automatiquement les nouveaux événements en sourdine", "Silenciar nuevos eventos automáticamente", "Silenciar novos eventos automaticamente", "Автоматически отключать уведомления о новых событиях"]),
        ("newGuildSettings", "showAllChannels") => Some(&["Automatically enable Show All Channels when joining", "加入時自動啟用「顯示所有頻道」", "加入时自动启用“显示所有频道”", "参加時に「すべてのチャンネルを表示」を自動的に有効化", "가입 시 모든 채널 표시를 자동으로 활성화", "„Alle Kanäle anzeigen“ beim Beitritt automatisch aktivieren", "Activer automatiquement « Afficher tous les salons » lors de l'arrivée", "Activar automáticamente «Mostrar todos los canales» al unirse", "Ativar automaticamente \"Mostrar todos os canais\" ao entrar", "Автоматически включать «Показать все каналы» при присоединении"]),
        ("noBlockedMessages", "ignoreMessages") => Some(&["Completely ignore incoming messages from blocked and ignored users", "完全忽略來自封鎖與忽略使用者的訊息", "完全忽略来自屏蔽与忽略用户的消息", "ブロックおよび無視したユーザーからの受信メッセージを完全に無視", "차단 및 무시한 사용자의 수신 메시지를 완전히 무시", "Eingehende Nachrichten von blockierten und ignorierten Benutzern vollständig ignorieren", "Ignorer complètement les messages entrants des utilisateurs bloqués et ignorés", "Ignorar por completo los mensajes entrantes de usuarios bloqueados e ignorados", "Ignorar completamente as mensagens recebidas de usuários bloqueados e ignorados", "Полностью игнорировать входящие сообщения от заблокированных и игнорируемых пользователей"]),
        ("noBlockedMessages", "applyToIgnoredUsers") => Some(&["Additionally apply to 'ignored' users", "同時套用至「忽略」的使用者", "同时应用于“忽略”的用户", "「無視」したユーザーにも適用", "'무시'한 사용자에게도 적용", "Zusätzlich auf „ignorierte“ Benutzer anwenden", "Appliquer également aux utilisateurs « ignorés »", "Aplicar también a usuarios «ignorados»", "Aplicar também a usuários \"ignorados\"", "Дополнительно применять к «игнорируемым» пользователям"]),
        ("noPendingCount", "hideFriendRequestsCount") => Some(&["Hide the pending incoming friend requests count", "隱藏待處理的收到交友邀請數量", "隐藏待处理的收到好友请求数量", "保留中の受信フレンドリクエスト数を非表示", "대기 중인 수신 친구 요청 수 숨기기", "Anzahl ausstehender eingehender Freundschaftsanfragen ausblenden", "Masquer le nombre de demandes d'ami entrantes en attente", "Ocultar la cantidad de solicitudes de amistad entrantes pendientes", "Ocultar a contagem de pedidos de amizade recebidos pendentes", "Скрыть количество ожидающих входящих запросов в друзья"]),
        ("noReplyMention", "userList") => Some(&["List of user IDs to allow or exempt pings for (comma/space separated)", "允許或豁免提及通知的使用者 ID 清單（以逗號或空格分隔）", "允许或豁免提及通知的用户 ID 列表（以逗号或空格分隔）", "メンション通知を許可または除外するユーザー ID のリスト（カンマまたはスペース区切り）", "멘션 알림을 허용하거나 제외할 사용자 ID 목록 (쉼표 또는 공백으로 구분)", "Liste der Benutzer-IDs, für die Pings erlaubt oder ausgenommen sind (durch Komma/Leerzeichen getrennt)", "Liste d'IDs utilisateur pour lesquels autoriser ou exempter les pings (séparés par des virgules/espaces)", "Lista de ID de usuario a los que permitir o eximir de avisos (separados por comas/espacios)", "Lista de IDs de usuário para permitir ou isentar pings (separados por vírgula/espaço)", "Список ID пользователей, для которых разрешить или исключить уведомления (через запятую/пробел)"]),
        ("noReplyMention", "roleList") => Some(&["List of role IDs to allow or exempt pings for (comma/space separated)", "允許或豁免提及通知的身分組 ID 清單（以逗號或空格分隔）", "允许或豁免提及通知的身份组 ID 列表（以逗号或空格分隔）", "メンション通知を許可または除外するロール ID のリスト（カンマまたはスペース区切り）", "멘션 알림을 허용하거나 제외할 역할 ID 목록 (쉼표 또는 공백으로 구분)", "Liste der Rollen-IDs, für die Pings erlaubt oder ausgenommen sind (durch Komma/Leerzeichen getrennt)", "Liste d'IDs de rôle pour lesquels autoriser ou exempter les pings (séparés par des virgules/espaces)", "Lista de ID de rol a los que permitir o eximir de avisos (separados por comas/espacios)", "Lista de IDs de cargo para permitir ou isentar pings (separados por vírgula/espaço)", "Список ID ролей, для которых разрешить или исключить уведомления (через запятую/пробел)"]),
        ("noReplyMention", "shouldPingListed") => Some(&["When true, only ping listed users/roles; when false, never ping listed users/roles", "為 true 時，僅提及清單中的使用者/身分組；為 false 時，永不提及清單中的使用者/身分組", "为 true 时，仅提及列表中的用户/身份组；为 false 时，永不提及列表中的用户/身份组", "true の場合、リスト内のユーザー/ロールのみメンションします。false の場合、リスト内のユーザー/ロールをメンションしません", "true이면 목록에 있는 사용자/역할만 멘션하고, false이면 목록에 있는 사용자/역할을 절대 멘션하지 않습니다", "Wenn wahr, nur gelistete Benutzer/Rollen anpingen; wenn falsch, gelistete Benutzer/Rollen nie anpingen", "Si vrai, ping uniquement les utilisateurs/rôles listés ; si faux, ne jamais ping les utilisateurs/rôles listés", "Si es verdadero, avisa solo a usuarios/roles listados; si es falso, nunca avises a usuarios/roles listados", "Se verdadeiro, menciona apenas usuários/cargos listados; se falso, nunca menciona usuários/cargos listados", "Если true — уведомлять только перечисленных пользователей/роли; если false — никогда не уведомлять перечисленных пользователей/роли"]),
        ("noReplyMention", "inverseShiftReply") => Some(&["Invert Discord's shift replying behaviour (UI-side when available)", "反轉 Discord 的 Shift 回覆行為（若介面支援則於介面端處理）", "反转 Discord 的 Shift 回复行为（若界面支持则在界面端处理）", "Discord の Shift 返信動作を反転します（利用可能な場合は UI 側で処理）", "Discord의 Shift 답장 동작을 반전합니다 (가능한 경우 UI 측에서 처리)", "Kehrt Discords Shift-Antwortverhalten um (UI-seitig, wenn verfügbar)", "Inverse le comportement de réponse avec Shift de Discord (côté interface si disponible)", "Invierte el comportamiento de respuesta con Shift de Discord (en la interfaz si está disponible)", "Inverte o comportamento de resposta com Shift do Discord (no lado da interface, quando disponível)", "Инвертирует поведение ответа с Shift в Discord (на стороне интерфейса, если доступно)"]),
        ("noServerEmojis", "shownEmojis") => Some(&["The types of emojis to show in the autocomplete menu.", "要在自動完成選單中顯示的表情符號類型。", "要在自动补全菜单中显示的表情符号类型。", "オートコンプリートメニューに表示する絵文字の種類。", "자동 완성 메뉴에 표시할 이모지 유형입니다.", "Die Arten von Emojis, die im Autovervollständigungsmenü angezeigt werden.", "Les types d'émojis à afficher dans le menu d'autocomplétion.", "Los tipos de emojis que se mostrarán en el menú de autocompletado.", "Os tipos de emojis a exibir no menu de autocompletar.", "Типы эмодзи для отображения в меню автодополнения."]),
        ("noTrack", "disableAnalytics") => Some(&["Block Discord's tracking analytics", "封鎖 Discord 的追蹤分析", "阻止 Discord 的追踪分析", "Discord の追跡分析をブロックします", "Discord의 추적 분석을 차단합니다", "Blockiert Discords Tracking-Analysen", "Bloque les analyses de suivi de Discord", "Bloquea la analítica de rastreo de Discord", "Bloqueia as análises de rastreamento do Discord", "Блокирует аналитику отслеживания Discord"]),
        ("noTrack", "allowBadgeTracking") => Some(&["Still send events needed for badges (hours played / streamed)", "仍傳送徽章所需的事件（遊玩／串流時數）", "仍发送徽章所需的事件（游玩／直播时长）", "バッジに必要なイベントは引き続き送信します（プレイ／配信時間）", "배지에 필요한 이벤트는 계속 전송합니다 (플레이/스트리밍 시간)", "Sendet weiterhin Ereignisse, die für Badges benötigt werden (Spiel-/Stream-Stunden)", "Continue d'envoyer les événements nécessaires aux badges (heures de jeu / de stream)", "Sigue enviando los eventos necesarios para las insignias (horas jugadas / transmitidas)", "Continua enviando os eventos necessários para emblemas (horas jogadas / transmitidas)", "По-прежнему отправляет события, необходимые для значков (часы игры / трансляции)"]),
        ("onePingPerDM", "channelToAffect") => Some(&["DM types to affect: both_dms, user_dm, or group_dm", "要影響的私訊類型：both_dms、user_dm 或 group_dm", "要影响的私信类型：both_dms、user_dm 或 group_dm", "対象とする DM の種類: both_dms、user_dm、または group_dm", "적용할 DM 유형: both_dms, user_dm 또는 group_dm", "Zu beeinflussende DM-Typen: both_dms, user_dm oder group_dm", "Types de DM à affecter : both_dms, user_dm ou group_dm", "Tipos de MD a afectar: both_dms, user_dm o group_dm", "Tipos de DM a afetar: both_dms, user_dm ou group_dm", "Типы ЛС для применения: both_dms, user_dm или group_dm"]),
        ("onePingPerDM", "allowMentions") => Some(&["Receive audio pings for @mentions", "收到 @提及 時播放音效通知", "收到 @提及 时播放声音通知", "@メンション で音声通知を受け取ります", "@멘션 시 소리 알림을 받습니다", "Erhält akustische Pings bei @Erwähnungen", "Reçois des pings sonores pour les @mentions", "Recibe avisos sonoros por @menciones", "Recebe pings sonoros para @menções", "Получать звуковые уведомления при @упоминаниях"]),
        ("onePingPerDM", "allowEveryone") => Some(&["Receive audio pings for @everyone and @here in group DMs", "在群組私訊中收到 @everyone 與 @here 時播放音效通知", "在群组私信中收到 @everyone 与 @here 时播放声音通知", "グループ DM で @everyone と @here の音声通知を受け取ります", "그룹 DM에서 @everyone 및 @here 소리 알림을 받습니다", "Erhält akustische Pings bei @everyone und @here in Gruppen-DMs", "Reçois des pings sonores pour @everyone et @here dans les DM de groupe", "Recibe avisos sonoros por @everyone y @here en MD grupales", "Recebe pings sonoros para @everyone e @here em DMs em grupo", "Получать звуковые уведомления при @everyone и @here в групповых ЛС"]),
        ("pauseInvitesForever", "keepPaused") => Some(&["Keep server invites paused whenever server settings are updated", "在伺服器設定更新時維持暫停邀請狀態", "在服务器设置更新时维持暂停邀请状态", "サーバー設定の更新時も招待の一時停止を維持する", "서버 설정이 업데이트되어도 초대 일시 중지 상태를 유지", "Hält Servereinladungen auch bei Aktualisierungen der Servereinstellungen pausiert", "Maintient les invitations du serveur en pause lors des mises à jour des paramètres", "Mantiene las invitaciones del servidor en pausa cuando se actualizan los ajustes", "Mantém os convites do servidor pausados sempre que as configurações forem atualizadas", "Сохраняет приглашения на сервер на паузе при обновлении настроек сервера"]),
        ("relationshipNotifier", "notices") => Some(&["Also log high-visibility removal notices", "同時記錄醒目的移除通知", "同时记录醒目的移除通知", "目立つ削除通知もログに記録", "눈에 띄는 제거 알림도 기록", "Auch auffällige Entfernungsbenachrichtigungen protokollieren", "Journaliser aussi les avis de retrait très visibles", "Registrar también avisos de eliminación muy visibles", "Registrar também avisos de remoção de alta visibilidade", "Также записывать заметные уведомления об удалении"]),
        ("relationshipNotifier", "offlineRemovals") => Some(&["Notify when you log in if you were removed while offline", "若在離線期間被移除，於上線時通知你", "若在离线期间被移除，在上线时通知你", "オフライン中に削除されていた場合、ログイン時に通知", "오프라인 중에 제거된 경우 로그인 시 알림", "Benachrichtigt beim Anmelden, wenn du offline entfernt wurdest", "Notifier à la connexion si vous avez été retiré hors ligne", "Notificar al iniciar sesión si te eliminaron mientras estabas sin conexión", "Notificar ao entrar se você foi removido enquanto offline", "Уведомлять при входе, если вас удалили в офлайне"]),
        ("relationshipNotifier", "friends") => Some(&["Notify when a friend removes you", "當好友將你移除時通知", "当好友将你移除时通知", "フレンドに削除されたときに通知", "친구가 나를 제거하면 알림", "Benachrichtigt, wenn dich ein Freund entfernt", "Notifier lorsqu'un ami vous retire", "Notificar cuando un amigo te elimina", "Notificar quando um amigo remove você", "Уведомлять, когда друг удаляет вас"]),
        ("relationshipNotifier", "friendRequestCancels") => Some(&["Notify when a friend request is cancelled", "當交友邀請被取消時通知", "当好友请求被取消时通知", "フレンドリクエストが取り消されたときに通知", "친구 요청이 취소되면 알림", "Benachrichtigt, wenn eine Freundschaftsanfrage abgebrochen wird", "Notifier lorsqu'une demande d'ami est annulée", "Notificar cuando se cancela una solicitud de amistad", "Notificar quando um pedido de amizade é cancelado", "Уведомлять, когда запрос в друзья отменён"]),
        ("relationshipNotifier", "servers") => Some(&["Notify when removed from a server", "當被移出伺服器時通知", "当被移出服务器时通知", "サーバーから削除されたときに通知", "서버에서 제거되면 알림", "Benachrichtigt, wenn du von einem Server entfernt wirst", "Notifier lorsque vous êtes retiré d'un serveur", "Notificar cuando te eliminan de un servidor", "Notificar quando você é removido de um servidor", "Уведомлять, когда вас удаляют с сервера"]),
        ("relationshipNotifier", "groups") => Some(&["Notify when removed from a group chat", "當被移出群組聊天時通知", "当被移出群聊时通知", "グループチャットから削除されたときに通知", "그룹 채팅에서 제거되면 알림", "Benachrichtigt, wenn du aus einem Gruppenchat entfernt wirst", "Notifier lorsque vous êtes retiré d'un chat de groupe", "Notificar cuando te eliminan de un chat grupal", "Notificar quando você é removido de um chat em grupo", "Уведомлять, когда вас удаляют из группового чата"]),
        ("sendTimestamps", "replaceMessageContents") => Some(&["Replace backticked `HH:MM` timestamps in outgoing message contents", "取代傳出訊息內容中反引號的 `HH:MM` 時間戳", "替换发出消息内容中反引号包裹的 `HH:MM` 时间戳", "送信するメッセージ内容内のバッククォート付き `HH:MM` タイムスタンプを置換", "보내는 메시지 내용의 백틱으로 감싼 `HH:MM` 타임스탬프 바꾸기", "Ersetzt `HH:MM`-Zeitstempel in Backticks in ausgehenden Nachrichteninhalten", "Remplace les horodatages `HH:MM` entre accents graves dans le contenu des messages envoyés", "Reemplaza las marcas de tiempo `HH:MM` entre comillas invertidas en el contenido de los mensajes salientes", "Substitui os carimbos de data/hora `HH:MM` entre crases no conteúdo das mensagens enviadas", "Заменяет метки времени `HH:MM` в обратных кавычках в исходящих сообщениях"]),
        ("showHiddenChannels", "showInReady") => Some(&["Make hidden channels visible in your channel list", "讓隱藏的頻道顯示在頻道清單中", "让隐藏的频道显示在频道列表中", "非表示チャンネルをチャンネル一覧に表示する", "숨겨진 채널을 채널 목록에 표시", "Blendet verborgene Kanäle in deiner Kanalliste ein", "Affiche les salons masqués dans votre liste des salons", "Muestra los canales ocultos en tu lista de canales", "Mostra canais ocultos na sua lista de canais", "Отображает скрытые каналы в списке каналов"]),
        ("silentMessageToggle", "enabled") => Some(&["Send messages silently without notifying recipients", "傳送訊息時不通知收件人", "发送消息时不通知收件人", "受信者に通知せずサイレントでメッセージを送信", "수신자에게 알리지 않고 조용히 메시지 전송", "Ausgehende Nachrichten ohne Benachrichtigung senden", "Envoyer les messages sans notification", "Enviar mensajes sin notificación", "Enviar mensagens sem notificação", "Отправлять сообщения без уведомления"]),
        ("silentMessageToggle", "autoDisable") => Some(&["Automatically disable silent mode after sending one message", "傳送一則訊息後自動停用靜音模式", "发送一条消息后自动停用静音模式", "メッセージを1件送信した後にサイレントモードを自動で無効化", "메시지를 하나 보낸 후 조용한 모드를 자동으로 비활성화", "Deaktiviert den Stillmodus automatisch nach dem Senden einer Nachricht", "Désactive automatiquement le mode silencieux après l'envoi d'un message", "Desactiva automáticamente el modo silencioso después de enviar un mensaje", "Desativa automaticamente o modo silencioso após enviar uma mensagem", "Автоматически отключает тихий режим после отправки одного сообщения"]),
        ("silentTyping", "isEnabled") => Some(&["Hide your typing indicator from other users", "向其他使用者隱藏你正在輸入的提示", "向其他用户隐藏你正在输入的提示", "入力中インジケーターを他のユーザーから隠す", "다른 사용자에게 입력 중 표시 숨기기", "Verbirgt deine Tipp-Anzeige vor anderen Nutzern", "Masque votre indicateur de saisie aux autres utilisateurs", "Oculta tu indicador de escritura a otros usuarios", "Oculta seu indicador de digitação de outros usuários", "Скрывает ваш индикатор набора текста от других пользователей"]),
        ("silentTyping", "showTypingIn") => Some(&["Comma-separated list of channel IDs to always show typing in", "以逗號分隔的頻道 ID 清單，永遠在這些頻道顯示輸入中", "以逗号分隔的频道 ID 列表，始终在这些频道显示输入中", "常に入力中を表示するチャンネル ID のカンマ区切りリスト", "항상 입력 중을 표시할 채널 ID의 쉼표로 구분된 목록", "Kommagetrennte Liste von Kanal-IDs, in denen Tippen immer angezeigt wird", "Liste d'IDs de salons séparés par des virgules où la saisie est toujours affichée", "Lista de IDs de canales separados por comas donde siempre se muestra la escritura", "Lista de IDs de canais separados por vírgula onde sempre mostrar digitando", "Список ID каналов через запятую, где всегда показывать набор текста"]),
        ("spotifyCrack", "noSpotifyAutoPause") => Some(&["Treat Spotify connection as Premium to prevent auto-pause", "將 Spotify 連線視為 Premium 方案以防止自動暫停", "将 Spotify 连接视为 Premium 方案以防止自动暂停", "自動一時停止を防ぐため Spotify 接続を Premium として扱います", "자동 일시 정지를 방지하기 위해 Spotify 연결을 Premium으로 처리합니다", "Behandelt die Spotify-Verbindung als Premium, um automatisches Pausieren zu verhindern", "Traite la connexion Spotify comme Premium pour éviter la pause automatique", "Trata la conexión de Spotify como Premium para evitar la pausa automática", "Trata a conexão do Spotify como Premium para evitar pausa automática", "Считает подключение Spotify как Premium, чтобы избежать автопаузы"]),
        ("spotifyCrack", "keepSpotifyActivityOnIdle") => Some(&["Keep Spotify activity visible even when you go idle", "即使處於閒置狀態也保持 Spotify 活動可見", "即使处于空闲状态也保持 Spotify 活动可见", "退席中になっても Spotify アクティビティを表示し続けます", "자리 비움 상태가 되어도 Spotify 활동을 계속 표시합니다", "Hält die Spotify-Aktivität sichtbar, auch wenn du abwesend bist", "Garde l'activité Spotify visible même lorsque vous devenez inactif", "Mantiene visible la actividad de Spotify incluso cuando pasas a ausente", "Mantém a atividade do Spotify visível mesmo quando você fica ausente", "Сохраняет видимость активности Spotify, даже если вы отошли"]),
        ("superReactionTweaks", "disableSuperReactions") => Some(&["Disable animated burst effects on super reactions", "停用超級反應的動態爆發效果", "禁用超级反应的动态爆发效果", "スーパーリアクションのアニメーションバースト効果を無効にします", "슈퍼 반응의 애니메이션 버스트 효과를 비활성화합니다", "Deaktiviert animierte Burst-Effekte bei Super-Reaktionen", "Désactive les effets d'éclatement animés des super réactions", "Desactiva los efectos de ráfaga animados en las superreacciones", "Desativa efeitos de explosão animados nas super reações", "Отключает анимированные эффекты вспышки у суперреакций"]),
        ("superReactionTweaks", "superReactByDefault") => Some(&["Reaction picker defaults to Super Reactions", "反應選擇器預設選取超級反應", "反应选择器默认选中超级反应", "リアクション選択画面の初期設定をスーパーリアクションにします", "반응 선택기가 기본적으로 슈퍼 반응을 선택합니다", "Reaktionsauswahl verwendet standardmäßig Super-Reaktionen", "Le sélecteur de réactions utilise les super réactions par défaut", "El selector de reacciones usa superreacciones de forma predeterminada", "O seletor de reações usa Super Reações por padrão", "Выбор реакций по умолчанию использует суперреакции"]),
        ("superReactionTweaks", "unlimitedSuperReactionPlaying") => Some(&["Remove the limit on simultaneously playing super reactions", "移除同時播放超級反應的數量上限", "移除同时播放超级反应的数量上限", "同時に再生されるスーパーリアクション数の上限を解除します", "동시에 재생되는 슈퍼 반응 개수 제한을 제거합니다", "Hebt das Limit für gleichzeitig abgespielte Super-Reaktionen auf", "Supprime la limite de super réactions jouées simultanément", "Elimina el límite de superreacciones reproducidas simultáneamente", "Remove o limite de super reações reproduzidas simultaneamente", "Снимает ограничение на количество одновременно проигрываемых суперреакций"]),
        ("superReactionTweaks", "superReactionPlayingLimit") => Some(&["Max simultaneously playing super reactions (0..=20)", "同時播放超級反應的最大數量（0..=20）", "同时播放超级反应的最大数量（0..=20）", "同時に再生するスーパーリアクションの最大数（0..=20）", "동시에 재생되는 최대 슈퍼 반응 수 (0..=20)", "Maximale gleichzeitig abgespielte Super-Reaktionen (0..=20)", "Nombre maximal de super réactions simultanées (0..=20)", "Máximo de superreacciones simultáneas (0..=20)", "Máximo de super reações simultâneas (0..=20)", "Максимум одновременных суперреакций (0..=20)"]),
        ("textReplace", "stringRules") => Some(&["Semicolon/newline-separated `find=replace` (optional `@include` suffix: `find=replace@onlyIfIncludes`)", "以分號或換行分隔的 `find=replace`（可選 `@include` 後綴：`find=replace@onlyIfIncludes`）", "以分号或换行分隔的 `find=replace`（可选 `@include` 后缀：`find=replace@onlyIfIncludes`）", "セミコロン／改行区切りの `find=replace`（任意で `@include` 接尾辞：`find=replace@onlyIfIncludes`）", "세미콜론/줄바꿈으로 구분된 `find=replace` (선택적 `@include` 접미사: `find=replace@onlyIfIncludes`)", "Durch Semikolon/Zeilenumbruch getrennte `find=replace`-Regeln (optionaler `@include`-Zusatz: `find=replace@onlyIfIncludes`)", "Règles `find=replace` séparées par point-virgule ou retour à la ligne (suffixe `@include` optionnel : `find=replace@onlyIfIncludes`)", "Reglas `find=replace` separadas por punto y coma o salto de línea (sufijo `@include` opcional: `find=replace@onlyIfIncludes`)", "Regras `find=replace` separadas por ponto e vírgula ou quebra de linha (sufixo `@include` opcional: `find=replace@onlyIfIncludes`)", "Правила `find=replace`, разделённые точкой с запятой или переносом строки (необязательный суффикс `@include`: `find=replace@onlyIfIncludes`)"]),
        ("textReplace", "regexRules") => Some(&["Semicolon/newline-separated `/pattern/flags=replace` rules (supports /i and /g)", "以分號或換行分隔的 `/pattern/flags=replace` 規則（支援 /i 與 /g）", "以分号或换行分隔的 `/pattern/flags=replace` 规则（支持 /i 和 /g）", "セミコロン／改行区切りの `/pattern/flags=replace` ルール（/i と /g に対応）", "세미콜론/줄바꿈으로 구분된 `/pattern/flags=replace` 규칙 (/i 및 /g 지원)", "Durch Semikolon/Zeilenumbruch getrennte `/pattern/flags=replace`-Regeln (unterstützt /i und /g)", "Règles `/pattern/flags=replace` séparées par point-virgule ou retour à la ligne (prend en charge /i et /g)", "Reglas `/pattern/flags=replace` separadas por punto y coma o salto de línea (admite /i y /g)", "Regras `/pattern/flags=replace` separadas por ponto e vírgula ou quebra de linha (suporta /i e /g)", "Правила `/pattern/flags=replace`, разделённые точкой с запятой или переносом строки (поддерживает /i и /g)"]),
        ("unsuppressEmbeds", "autoUnsuppress") => Some(&["Automatically restore hidden link previews on incoming messages", "自動恢復傳入訊息中被隱藏的連結預覽", "自动恢复传入消息中被隐藏的链接预览", "受信メッセージの非表示になったリンクプレビューを自動的に復元します", "수신 메시지에서 숨겨진 링크 미리보기를 자동으로 복원합니다", "Stellt ausgeblendete Link-Vorschauen bei eingehenden Nachrichten automatisch wieder her", "Restaure automatiquement les aperçus de liens masqués sur les messages entrants", "Restaura automáticamente las vistas previas de enlaces ocultas en mensajes entrantes", "Restaura automaticamente prévias de links ocultas em mensagens recebidas", "Автоматически восстанавливает скрытые предпросмотры ссылок во входящих сообщениях"]),
        ("viewIcons", "format") => Some(&["Preferred image format (webp, png, jpg)", "偏好的圖片格式（webp、png、jpg）", "偏好的图片格式（webp、png、jpg）", "優先する画像形式（webp、png、jpg）", "선호하는 이미지 형식 (webp, png, jpg)", "Bevorzugtes Bildformat (webp, png, jpg)", "Format d'image préféré (webp, png, jpg)", "Formato de imagen preferido (webp, png, jpg)", "Formato de imagem preferido (webp, png, jpg)", "Предпочитаемый формат изображения (webp, png, jpg)"]),
        ("viewIcons", "imgSize") => Some(&["Preferred image size: 128, 256, 512, 1024, 2048, 4096", "偏好的圖片尺寸：128、256、512、1024、2048、4096", "首选的图片尺寸：128、256、512、1024、2048、4096", "優先する画像サイズ：128、256、512、1024、2048、4096", "선호하는 이미지 크기: 128, 256, 512, 1024, 2048, 4096", "Bevorzugte Bildgröße: 128, 256, 512, 1024, 2048, 4096", "Taille d'image préférée : 128, 256, 512, 1024, 2048, 4096", "Tamaño de imagen preferido: 128, 256, 512, 1024, 2048, 4096", "Tamanho de imagem preferido: 128, 256, 512, 1024, 2048, 4096", "Предпочитаемый размер изображения: 128, 256, 512, 1024, 2048, 4096"]),
        ("viewRaw", "messageContextMenu") => Some(&["Show 'View Raw' in message context menu", "在訊息右鍵選單中顯示「檢視原始資料」", "在消息右键菜单中显示“查看原始数据”", "メッセージのコンテキストメニューに「生データを表示」を表示する", "메시지 컨텍스트 메뉴에 '원본 보기' 표시", "„Rohdaten anzeigen“ im Nachrichten-Kontextmenü anzeigen", "Afficher « Voir les données brutes » dans le menu contextuel des messages", "Mostrar «Ver datos sin procesar» en el menú contextual de mensajes", "Mostrar \"Ver dados brutos\" no menu de contexto de mensagens", "Показывать «Просмотр исходных данных» в контекстном меню сообщений"]),
        ("viewRaw", "sortKeys") => Some(&["Alphabetically sort the keys of the raw data", "依字母順序排序原始資料的鍵值", "按字母顺序对原始数据的键进行排序", "生データのキーをアルファベット順に並べ替えます", "원본 데이터의 키를 알파벳순으로 정렬합니다", "Sortiert die Schlüssel der Rohdaten alphabetisch", "Trie les clés des données brutes par ordre alphabétique", "Ordena alfabéticamente las claves de los datos sin procesar", "Ordena alfabeticamente as chaves dos dados brutos", "Сортирует ключи исходных данных по алфавиту"]),
        ("viewRaw", "stripSensitiveData") => Some(&["Remove sensitive fields (email, phone) from the raw view", "從原始檢視中移除敏感欄位（電子郵件、電話）", "从原始视图中移除敏感字段（邮箱、电话）", "生データ表示から機密フィールド（メール、電話）を削除します", "원본 보기에서 민감한 필드(이메일, 전화번호)를 제거합니다", "Entfernt sensible Felder (E-Mail, Telefon) aus der Rohansicht", "Supprime les champs sensibles (e-mail, téléphone) de la vue brute", "Elimina los campos sensibles (correo electrónico, teléfono) de la vista sin procesar", "Remove campos sensíveis (e-mail, telefone) da visualização bruta", "Удаляет конфиденциальные поля (эл. почта, телефон) из исходного представления"]),
        ("reverseImageSearch", "engine") => Some(&["Reverse image search engine", "以圖搜圖引擎", "以图搜图引擎", "画像検索エンジン", "이미지 검색 엔진", "Bildersuchmaschine", "Moteur de recherche d'image", "Motor de búsqueda de imágenes", "Mecanismo de pesquisa de imagem", "Поисковик по изображениям"]),
        ("replaceGoogleSearch", "engine") => Some(&["Search engine to open", "要開啟的搜尋引擎", "要打开的搜索引擎", "開く検索エンジン", "열 검색 엔진", "Zu öffnende Suchmaschine", "Moteur de recherche à ouvrir", "Motor de búsqueda a abrir", "Mecanismo de pesquisa a abrir", "Открываемый поисковик"]),
        ("replaceGoogleSearch", "customEngineUrl") => Some(&["Custom search engine URL prefix (optional)", "自訂搜尋引擎 URL 前綴（選填）", "自定义搜索引擎 URL 前缀（可选）", "カスタム検索エンジンの URL プレフィックス（任意）", "사용자 지정 검색 엔진 URL 접두사(선택)", "Benutzerdefiniertes Suchmaschinen-URL-Präfix (optional)", "Préfixe d'URL du moteur personnalisé (optionnel)", "Prefijo de URL del motor personalizado (opcional)", "Prefixo de URL do mecanismo personalizado (opcional)", "Префикс URL своего поисковика (необязательно)"]),
        ("validUser", "autoFix") => Some(&["Automatically fetch unknown mentioned users in messages (hovering always fetches with priority)", "自動取得訊息中未知提及使用者的資料（滑鼠懸停時一律優先更新）", "自动获取消息中未知提及用户的资料（悬停时始终优先更新）", "メッセージ内の不明なメンションユーザーを自動取得（ホバー時は常に優先更新）", "메시지의 알 수 없는 멘션 사용자를 자동으로 불러옴(마우스를 올리면 항상 우선 업데이트)", "Unbekannte erwähnte Nutzer in Nachrichten automatisch abrufen (Hover lädt immer priorisiert)", "Récupérer automatiquement les utilisateurs mentionnés inconnus (le survol est toujours prioritaire)", "Obtener automáticamente usuarios mencionados desconocidos (pasar el cursor siempre tiene prioridad)", "Buscar automaticamente usuários mencionados desconhecidos (passar o mouse sempre tem prioridade)", "Автоматически загружать неизвестных упомянутых пользователей (наведение всегда в приоритете)"]),
        _ => None,
    };
    row.map_or(fallback, pick)
}

pub fn setting_choice_label(plugin_id: &str, setting_key: &str, idx: usize, fallback: &'static str) -> &'static str {
    let row: Option<&LocaleRow> = match (plugin_id, setting_key, idx) {
        ("anonymiseFileNames", "method", 0) => Some(&["Random", "隨機", "随机", "ランダム", "무작위", "Zufällig", "Aléatoire", "Aleatorio", "Aleatório", "Случайный"]),
        ("anonymiseFileNames", "method", 1) => Some(&["Consistent", "固定", "固定", "固定", "일관", "Konsistent", "Cohérent", "Consistente", "Consistente", "Постоянный"]),
        ("anonymiseFileNames", "method", 2) => Some(&["Timestamp", "時間戳記", "时间戳", "タイムスタンプ", "타임스탬프", "Zeitstempel", "Horodatage", "Marca de tiempo", "Carimbo de data/hora", "Временная метка"]),
        ("autoDndWhilePlaying", "statusToSet", 0) => Some(&["Do Not Disturb", "請勿打擾", "请勿打扰", "取り込み中", "방해 금지", "Nicht stören", "Ne pas déranger", "No molestar", "Não perturbe", "Не беспокоить"]),
        ("autoDndWhilePlaying", "statusToSet", 1) => Some(&["Idle", "閒置", "闲置", "退席中", "자리 비움", "Abwesend", "Inactif", "Inactivo", "Ausente", "Неактивен"]),
        ("autoDndWhilePlaying", "statusToSet", 2) => Some(&["Invisible", "隱形", "隐身", "オフライン表示", "오프라인 표시", "Unsichtbar", "Invisible", "Invisible", "Invisível", "Невидимка"]),
        ("autoDndWhilePlaying", "statusToSet", 3) => Some(&["Online", "線上", "在线", "オンライン", "온라인", "Online", "En ligne", "En línea", "Online", "В сети"]),
        ("customRPC", "timestampMode", 0) => Some(&["None", "無", "无", "なし", "없음", "Keine", "Aucun", "Ninguno", "Nenhum", "Нет"]),
        ("customRPC", "timestampMode", 1) => Some(&["Now", "現在", "现在", "現在", "지금", "Jetzt", "Maintenant", "Ahora", "Agora", "Сейчас"]),
        ("customRPC", "timestampMode", 2) => Some(&["Start time", "開始時間", "开始时间", "開始時刻", "시작 시간", "Startzeit", "Heure de début", "Hora de inicio", "Hora de início", "Время начала"]),
        ("customRPC", "timestampMode", 3) => Some(&["Custom", "自訂", "自定义", "カスタム", "사용자 지정", "Benutzerdefiniert", "Personnalisé", "Personalizado", "Personalizado", "Настраиваемый"]),
        ("ignoreActivities", "listMode", 0) => Some(&["Whitelist", "白名單", "白名单", "ホワイトリスト", "화이트리스트", "Whitelist", "Liste blanche", "Lista blanca", "Lista branca", "Белый список"]),
        ("ignoreActivities", "listMode", 1) => Some(&["Blacklist", "黑名單", "黑名单", "ブラックリスト", "블랙리스트", "Blacklist", "Liste noire", "Lista negra", "Lista negra", "Чёрный список"]),
        ("messageLogger", "deleteStyle", 0) => Some(&["Red text", "紅色文字", "红色文字", "赤いテキスト", "빨간색 텍스트", "Roter Text", "Texte rouge", "Texto rojo", "Texto vermelho", "Красный текст"]),
        ("messageLogger", "deleteStyle", 1) => Some(&["Red overlay", "紅色覆蓋層", "红色覆盖层", "赤いオーバーレイ", "빨간색 오버레이", "Rote Überlagerung", "Superposition rouge", "Superposición roja", "Sobreposição vermelha", "Красное наложение"]),
        ("noServerEmojis", "shownEmojis", 0) => Some(&["Only unicode emojis", "僅顯示 Unicode 表情符號", "仅显示 Unicode 表情符号", "Unicode 絵文字のみ", "유니코드 이모지만", "Nur Unicode-Emojis", "Uniquement les émojis Unicode", "Solo emojis Unicode", "Apenas emojis Unicode", "Только эмодзи Unicode"]),
        ("noServerEmojis", "shownEmojis", 1) => Some(&["Unicode emojis and server emojis from current server", "Unicode 表情符號與目前伺服器的伺服器表情符號", "Unicode 表情符号与当前服务器的服务器表情符号", "Unicode 絵文字と現在のサーバーの絵文字", "유니코드 이모지 및 현재 서버의 서버 이모지", "Unicode-Emojis und Server-Emojis des aktuellen Servers", "Émojis Unicode et émojis du serveur actuel", "Emojis Unicode y emojis del servidor actual", "Emojis Unicode e emojis do servidor atual", "Эмодзи Unicode и эмодзи текущего сервера"]),
        ("noServerEmojis", "shownEmojis", 2) => Some(&["Unicode emojis and all server emojis (Discord default)", "Unicode 表情符號與所有伺服器表情符號（Discord 預設）", "Unicode 表情符号与所有服务器表情符号（Discord 默认）", "Unicode 絵文字とすべてのサーバー絵文字（Discord 既定）", "유니코드 이모지 및 모든 서버 이모지 (Discord 기본값)", "Unicode-Emojis und alle Server-Emojis (Discord-Standard)", "Émojis Unicode et tous les émojis de serveur (par défaut)", "Emojis Unicode y todos los emojis de servidor (predeterminado de Discord)", "Emojis Unicode e todos os emojis de servidor (padrão do Discord)", "Эмодзи Unicode и все эмодзи серверов (по умолчанию в Discord)"]),
        ("onePingPerDM", "channelToAffect", 0) => Some(&["Direct and group DMs", "直接私訊與群組私訊", "直接私信与群组私信", "ダイレクト DM とグループ DM", "개인 DM 및 그룹 DM", "Direkte und Gruppen-DMs", "DM directs et de groupe", "MD directos y grupales", "DMs diretas e em grupo", "Личные и групповые ЛС"]),
        ("onePingPerDM", "channelToAffect", 1) => Some(&["Direct messages only", "僅直接私訊", "仅直接私信", "ダイレクト DM のみ", "개인 DM만", "Nur direkte DMs", "DM directs uniquement", "Solo MD directos", "Apenas DMs diretas", "Только личные ЛС"]),
        ("onePingPerDM", "channelToAffect", 2) => Some(&["Group DMs only", "僅群組私訊", "仅群组私信", "グループ DM のみ", "그룹 DM만", "Nur Gruppen-DMs", "DM de groupe uniquement", "Solo MD grupales", "Apenas DMs em grupo", "Только групповые ЛС"]),
        ("reverseImageSearch", "engine", 0) => Some(&["Google Lens", "Google 智慧鏡頭", "Google 镜头", "Google レンズ", "Google 렌즈", "Google Lens", "Google Lens", "Google Lens", "Google Lens", "Google Объектив"]),
        ("reverseImageSearch", "engine", 1) => Some(&["SauceNAO", "SauceNAO", "SauceNAO", "SauceNAO", "SauceNAO", "SauceNAO", "SauceNAO", "SauceNAO", "SauceNAO", "SauceNAO"]),
        ("reverseImageSearch", "engine", 2) => Some(&["Yandex", "Yandex", "Yandex", "Yandex", "Yandex", "Yandex", "Yandex", "Yandex", "Yandex", "Яндекс"]),
        ("reverseImageSearch", "engine", 3) => Some(&["TinEye", "TinEye", "TinEye", "TinEye", "TinEye", "TinEye", "TinEye", "TinEye", "TinEye", "TinEye"]),
        ("reverseImageSearch", "engine", 4) => Some(&["Bing", "Bing", "Bing", "Bing", "Bing", "Bing", "Bing", "Bing", "Bing", "Bing"]),
        ("reverseImageSearch", "engine", 5) => Some(&["IQDB", "IQDB", "IQDB", "IQDB", "IQDB", "IQDB", "IQDB", "IQDB", "IQDB", "IQDB"]),
        ("reverseImageSearch", "engine", 6) => Some(&["ImgOps", "ImgOps", "ImgOps", "ImgOps", "ImgOps", "ImgOps", "ImgOps", "ImgOps", "ImgOps", "ImgOps"]),
        ("replaceGoogleSearch", "engine", 0) => Some(&["DuckDuckGo", "DuckDuckGo", "DuckDuckGo", "DuckDuckGo", "DuckDuckGo", "DuckDuckGo", "DuckDuckGo", "DuckDuckGo", "DuckDuckGo", "DuckDuckGo"]),
        ("replaceGoogleSearch", "engine", 1) => Some(&["Google", "Google", "Google", "Google", "Google", "Google", "Google", "Google", "Google", "Google"]),
        ("replaceGoogleSearch", "engine", 2) => Some(&["Brave", "Brave", "Brave", "Brave", "Brave", "Brave", "Brave", "Brave", "Brave", "Brave"]),
        ("replaceGoogleSearch", "engine", 3) => Some(&["Bing", "Bing", "Bing", "Bing", "Bing", "Bing", "Bing", "Bing", "Bing", "Bing"]),
        ("replaceGoogleSearch", "engine", 4) => Some(&["Yahoo", "Yahoo", "Yahoo", "Yahoo", "Yahoo", "Yahoo", "Yahoo", "Yahoo", "Yahoo", "Yahoo"]),
        ("replaceGoogleSearch", "engine", 5) => Some(&["Yandex", "Yandex", "Yandex", "Yandex", "Yandex", "Yandex", "Yandex", "Yandex", "Yandex", "Яндекс"]),
        ("replaceGoogleSearch", "engine", 6) => Some(&["GitHub", "GitHub", "GitHub", "GitHub", "GitHub", "GitHub", "GitHub", "GitHub", "GitHub", "GitHub"]),
        ("replaceGoogleSearch", "engine", 7) => Some(&["Reddit", "Reddit", "Reddit", "Reddit", "Reddit", "Reddit", "Reddit", "Reddit", "Reddit", "Reddit"]),
        ("replaceGoogleSearch", "engine", 8) => Some(&["Wikipedia", "維基百科", "维基百科", "Wikipedia", "위키백과", "Wikipedia", "Wikipédia", "Wikipedia", "Wikipédia", "Википедия"]),
        ("replaceGoogleSearch", "engine", 9) => Some(&["Startpage", "Startpage", "Startpage", "Startpage", "Startpage", "Startpage", "Startpage", "Startpage", "Startpage", "Startpage"]),
        ("replaceGoogleSearch", "engine", 10) => Some(&["Kagi", "Kagi", "Kagi", "Kagi", "Kagi", "Kagi", "Kagi", "Kagi", "Kagi", "Kagi"]),
        _ => None,
    };
    row.map_or(fallback, pick)
}

pub fn action_label(plugin_id: &str, action_id: &str, fallback: &'static str) -> &'static str {
    let row: Option<&LocaleRow> = match (plugin_id, action_id) {
        ("messageLogger", "view_log") => Some(&["View Message Log", "檢視訊息記錄", "查看消息日志", "メッセージログを表示", "메시지 로그 보기", "Nachrichtenprotokoll anzeigen", "Voir le journal des messages", "Ver registro de mensajes", "Ver registro de mensagens", "Просмотреть журнал сообщений"]),
        ("messageLogger", "view_latest_history") => Some(&["View Edit History", "檢視編輯記錄", "查看编辑历史", "編集履歴を表示", "편집 기록 보기", "Bearbeitungsverlauf anzeigen", "Voir l'historique des modifications", "Ver historial de ediciones", "Ver histórico de edições", "Просмотреть историю изменений"]),
        ("messageLogger", "clear_all") => Some(&["Clear All Logs", "清除所有記錄", "清除所有日志", "すべてのログをクリア", "모든 로그 지우기", "Alle Protokolle löschen", "Effacer tous les journaux", "Borrar todos los registros", "Limpar todos os registros", "Очистить все журналы"]),
        _ => None,
    };
    row.map_or(fallback, pick)
}

pub fn tr_common_close() -> &'static str {
    const ROW: LocaleRow = ["Close", "關閉", "关闭", "閉じる", "닫기", "Schließen", "Fermer", "Cerrar", "Fechar", "Закрыть"];
    pick(&ROW)
}

pub fn tr_common_cancel() -> &'static str {
    const ROW: LocaleRow = ["Cancel", "取消", "取消", "キャンセル", "취소", "Abbrechen", "Annuler", "Cancelar", "Cancelar", "Отмена"];
    pick(&ROW)
}

pub fn tr_common_ok() -> &'static str {
    const ROW: LocaleRow = ["OK", "確定", "确定", "OK", "확인", "OK", "OK", "Aceptar", "OK", "ОК"];
    pick(&ROW)
}

pub fn tr_common_copy_link() -> &'static str {
    const ROW: LocaleRow = ["Copy Link", "複製連結", "复制链接", "リンクをコピー", "링크 복사", "Link kopieren", "Copier le lien", "Copiar enlace", "Copiar link", "Копировать ссылку"];
    pick(&ROW)
}

pub fn tr_common_copy_raw_data() -> &'static str {
    const ROW: LocaleRow = ["Copy Raw Data", "複製原始資料", "复制原始数据", "生データをコピー", "원본 데이터 복사", "Rohdaten kopieren", "Copier les données brutes", "Copiar datos sin procesar", "Copiar dados brutos", "Копировать исходные данные"];
    pick(&ROW)
}

pub fn tr_common_clear_log() -> &'static str {
    const ROW: LocaleRow = ["Clear Log", "清除日誌", "清除日志", "ログをクリア", "로그 지우기", "Protokoll leeren", "Effacer le journal", "Borrar registro", "Limpar registro", "Очистить журнал"];
    pick(&ROW)
}

pub fn tr_ctx_copy_user_url() -> &'static str {
    const ROW: LocaleRow = ["Copy User URL", "複製使用者 URL", "复制用户 URL", "ユーザーの URL をコピー", "사용자 URL 복사", "Benutzer-URL kopieren", "Copier l'URL de l'utilisateur", "Copiar URL del usuario", "Copiar URL do usuário", "Копировать URL пользователя"];
    pick(&ROW)
}

pub fn tr_ctx_hide_media() -> &'static str {
    const ROW: LocaleRow = ["Hide Media", "隱藏媒體", "隐藏媒体", "メディアを非表示", "미디어 숨기기", "Medien ausblenden", "Masquer les médias", "Ocultar multimedia", "Ocultar mídia", "Скрыть медиа"];
    pick(&ROW)
}

pub fn tr_ctx_show_media() -> &'static str {
    const ROW: LocaleRow = ["Show Media", "顯示媒體", "显示媒体", "メディアを表示", "미디어 표시", "Medien einblenden", "Afficher les médias", "Mostrar multimedia", "Mostrar mídia", "Показать медиа"];
    pick(&ROW)
}

pub fn tr_ctx_unsuppress_embeds() -> &'static str {
    const ROW: LocaleRow = ["Unsuppress Embeds", "取消隱藏嵌入內容", "取消隐藏嵌入内容", "埋め込みの非表示を解除", "임베드 숨김 해제", "Einbettungen wieder einblenden", "Réafficher les intégrations", "Mostrar de nuevo las incrustaciones", "Reexibir incorporações", "Показать скрытые вложения"];
    pick(&ROW)
}

pub fn tr_ctx_suppress_embeds() -> &'static str {
    const ROW: LocaleRow = ["Suppress Embeds", "隱藏嵌入內容", "隐藏嵌入内容", "埋め込みを非表示", "임베드 숨기기", "Einbettungen ausblenden", "Masquer les intégrations", "Ocultar incrustaciones", "Ocultar incorporações", "Скрыть вложения"];
    pick(&ROW)
}

pub fn tr_ctx_apply_new_guild_settings() -> &'static str {
    const ROW: LocaleRow = ["Apply New Server Settings", "套用新伺服器預設設定", "应用新服务器默认设置", "新規サーバー設定を適用", "새 서버 설정 적용", "Neue Server-Einstellungen anwenden", "Appliquer les paramètres des nouveaux serveurs", "Aplicar ajustes de nuevos servidores", "Aplicar configurações de novos servidores", "Применить настройки новых серверов"];
    pick(&ROW)
}

pub fn tr_ctx_ml_toggle_deleted_highlight() -> &'static str {
    const ROW: LocaleRow = ["Toggle Deleted Highlight", "切換已刪除訊息醒目顯示", "切换已删除消息高亮", "削除済みのハイライトを切り替え", "삭제된 메시지 강조 전환", "Hervorhebung gelöschter Nachrichten umschalten", "Basculer la surbrillance des messages supprimés", "Alternar resaltado de mensajes eliminados", "Alternar destaque de mensagens excluídas", "Переключить подсветку удалённых сообщений"];
    pick(&ROW)
}

pub fn tr_ctx_ml_view_history() -> &'static str {
    const ROW: LocaleRow = ["View Edit History", "檢視編輯紀錄", "查看编辑历史", "編集履歴を表示", "편집 기록 보기", "Bearbeitungsverlauf anzeigen", "Voir l'historique des modifications", "Ver historial de ediciones", "Ver histórico de edições", "Просмотреть историю изменений"];
    pick(&ROW)
}

pub fn tr_ctx_ml_clear_message_history() -> &'static str {
    const ROW: LocaleRow = ["Clear Message History", "清除訊息紀錄", "清除消息历史", "メッセージ履歴をクリア", "메시지 기록 지우기", "Nachrichtenverlauf leeren", "Effacer l'historique des messages", "Borrar historial de mensajes", "Limpar histórico de mensagens", "Очистить историю сообщений"];
    pick(&ROW)
}

pub fn tr_ctx_ml_clear_message_log() -> &'static str {
    const ROW: LocaleRow = ["Clear Message Log", "清除訊息日誌", "清除消息日志", "メッセージログをクリア", "메시지 로그 지우기", "Nachrichtenprotokoll leeren", "Effacer le journal des messages", "Borrar registro de mensajes", "Limpar registro de mensagens", "Очистить журнал сообщений"];
    pick(&ROW)
}

pub fn tr_ctx_view_avatar() -> &'static str {
    const ROW: LocaleRow = ["View Avatar", "檢視頭像", "查看头像", "アバターを表示", "아바타 보기", "Avatar anzeigen", "Voir l'avatar", "Ver avatar", "Ver avatar", "Просмотреть аватар"];
    pick(&ROW)
}

pub fn tr_ctx_view_server_avatar() -> &'static str {
    const ROW: LocaleRow = ["View Server Avatar", "檢視伺服器頭像", "查看服务器头像", "サーバーアバターを表示", "서버 아바타 보기", "Server-Avatar anzeigen", "Voir l'avatar du serveur", "Ver avatar del servidor", "Ver avatar do servidor", "Просмотреть аватар на сервере"];
    pick(&ROW)
}

pub fn tr_ctx_view_banner() -> &'static str {
    const ROW: LocaleRow = ["View Banner", "檢視橫幅", "查看横幅", "バナーを表示", "배너 보기", "Banner anzeigen", "Voir la bannière", "Ver banner", "Ver banner", "Просмотреть баннер"];
    pick(&ROW)
}

pub fn tr_ctx_view_server_icon() -> &'static str {
    const ROW: LocaleRow = ["View Server Icon", "檢視伺服器圖示", "查看服务器图标", "サーバーアイコンを表示", "서버 아이콘 보기", "Server-Symbol anzeigen", "Voir l'icône du serveur", "Ver icono del servidor", "Ver ícone do servidor", "Просмотреть значок сервера"];
    pick(&ROW)
}

pub fn tr_ctx_view_server_banner() -> &'static str {
    const ROW: LocaleRow = ["View Server Banner", "檢視伺服器橫幅", "查看服务器横幅", "サーバーバナーを表示", "서버 배너 보기", "Server-Banner anzeigen", "Voir la bannière du serveur", "Ver banner del servidor", "Ver banner do servidor", "Просмотреть баннер сервера"];
    pick(&ROW)
}

pub fn tr_ctx_view_channel_icon() -> &'static str {
    const ROW: LocaleRow = ["View Icon", "檢視圖示", "查看图标", "アイコンを表示", "아이콘 보기", "Symbol anzeigen", "Voir l'icône", "Ver icono", "Ver ícone", "Просмотреть значок"];
    pick(&ROW)
}

pub fn tr_ctx_view_raw(kind: impl Display) -> String {
    const ROW: LocaleRow = ["View Raw {type}", "檢視原始 {type}", "查看原始 {type}", "{type}の生データを表示", "원본 {type} 보기", "{type} als Rohdaten anzeigen", "Voir {type} brut", "Ver {type} sin procesar", "Ver {type} bruto", "Просмотр исходных данных: {type}"];
    let mut s = pick(&ROW).to_string();
    s = s.replace("{type}", &kind.to_string());
    s
}

pub fn tr_ctx_search_image() -> &'static str {
    const ROW: LocaleRow = ["Search Image", "以圖搜圖", "以图搜图", "画像を検索", "이미지 검색", "Bild suchen", "Rechercher l'image", "Buscar imagen", "Pesquisar imagem", "Найти изображение"];
    pick(&ROW)
}

pub fn tr_ctx_search_text() -> &'static str {
    const ROW: LocaleRow = ["Search Message", "搜尋訊息文字", "搜索消息文本", "メッセージを検索", "메시지 검색", "Nachricht suchen", "Rechercher le message", "Buscar mensaje", "Pesquisar mensagem", "Искать текст сообщения"];
    pick(&ROW)
}

pub fn tr_reverse_img_opened(engine: impl Display) -> String {
    const ROW: LocaleRow = ["Opened image search in {engine}", "已在 {engine} 開啟以圖搜圖", "已在 {engine} 打开以图搜图", "{engine} で画像検索を開きました", "{engine}에서 이미지 검색을 열었습니다", "Bildersuche in {engine} geöffnet", "Recherche d'image ouverte dans {engine}", "Búsqueda de imagen abierta en {engine}", "Pesquisa de imagem aberta no {engine}", "Открыт поиск изображения в {engine}"];
    let mut s = pick(&ROW).to_string();
    s = s.replace("{engine}", &engine.to_string());
    s
}

pub fn tr_search_text_opened(engine: impl Display) -> String {
    const ROW: LocaleRow = ["Opened search in {engine}", "已在 {engine} 開啟搜尋", "已在 {engine} 打开搜索", "{engine} で検索を開きました", "{engine}에서 검색을 열었습니다", "Suche in {engine} geöffnet", "Recherche ouverte dans {engine}", "Búsqueda abierta en {engine}", "Pesquisa aberta no {engine}", "Открыт поиск в {engine}"];
    let mut s = pick(&ROW).to_string();
    s = s.replace("{engine}", &engine.to_string());
    s
}

pub fn tr_search_open_failed(engine: impl Display) -> String {
    const ROW: LocaleRow = [
        "Could not open {engine}. Check that a default browser is installed.",
        "無法開啟 {engine}，請確認已安裝預設瀏覽器或搜尋網址正確。",
        "无法打开 {engine}，请确认已安装默认浏览器或搜索网址正确。",
        "{engine} を開けませんでした。既定のブラウザーがインストールされているか確認してください。",
        "{engine}을(를) 열 수 없습니다. 기본 브라우저가 설치되어 있는지 확인하세요.",
        "{engine} konnte nicht geöffnet werden. Prüfe, ob ein Standardbrowser installiert ist.",
        "Impossible d'ouvrir {engine}. Vérifiez qu'un navigateur par défaut est installé.",
        "No se pudo abrir {engine}. Comprueba que haya un navegador predeterminado instalado.",
        "Não foi possível abrir {engine}. Verifique se há um navegador padrão instalado.",
        "Не удалось открыть {engine}. Проверьте, установлен ли браузер по умолчанию.",
    ];
    let mut s = pick(&ROW).to_string();
    s = s.replace("{engine}", &engine.to_string());
    s
}

pub fn tr_raw_type_message() -> &'static str {
    const ROW: LocaleRow = ["Message", "訊息", "消息", "メッセージ", "메시지", "Nachricht", "Message", "Mensaje", "Mensagem", "Сообщение"];
    pick(&ROW)
}

pub fn tr_raw_type_user() -> &'static str {
    const ROW: LocaleRow = ["User", "使用者", "用户", "ユーザー", "사용자", "Benutzer", "Utilisateur", "Usuario", "Usuário", "Пользователь"];
    pick(&ROW)
}

pub fn tr_raw_type_channel() -> &'static str {
    const ROW: LocaleRow = ["Channel", "頻道", "频道", "チャンネル", "채널", "Kanal", "Salon", "Canal", "Canal", "Канал"];
    pick(&ROW)
}

pub fn tr_raw_type_guild() -> &'static str {
    const ROW: LocaleRow = ["Server", "伺服器", "服务器", "サーバー", "서버", "Server", "Serveur", "Servidor", "Servidor", "Сервер"];
    pick(&ROW)
}

pub fn tr_raw_type_attachment() -> &'static str {
    const ROW: LocaleRow = ["Attachment", "附件", "附件", "添付ファイル", "첨부 파일", "Anhang", "Pièce jointe", "Adjunto", "Anexo", "Вложение"];
    pick(&ROW)
}

pub fn tr_raw_type_object() -> &'static str {
    const ROW: LocaleRow = ["Object", "物件", "对象", "オブジェクト", "객체", "Objekt", "Objet", "Objeto", "Objeto", "Объект"];
    pick(&ROW)
}

pub fn tr_raw_title(kind: impl Display) -> String {
    const ROW: LocaleRow = ["Raw {type} Data", "原始 {type} 資料", "原始 {type} 数据", "生の {type} データ", "원시 {type} 데이터", "Rohdaten ({type})", "Données brutes {type}", "Datos sin procesar de {type}", "Dados brutos de {type}", "Исходные данные {type}"];
    let mut s = pick(&ROW).to_string();
    s = s.replace("{type}", &kind.to_string());
    s
}

pub fn tr_raw_note_not_cached() -> &'static str {
    const ROW: LocaleRow = ["Entity not yet seen in Gateway/REST cache", "實體尚未出現在 Gateway/REST 快取中", "该实体尚未出现在 Gateway/REST 缓存中", "エンティティはまだ Gateway/REST キャッシュに存在しません", "엔티티가 아직 Gateway/REST 캐시에 없습니다", "Entität wurde noch nicht im Gateway/REST-Cache gesehen", "Entité pas encore vue dans le cache Gateway/REST", "Entidad aún no vista en la caché de Gateway/REST", "Entidade ainda não vista no cache Gateway/REST", "Сущность ещё не встречалась в кэше Gateway/REST"];
    pick(&ROW)
}

pub fn tr_view_icons_image_unavailable() -> &'static str {
    const ROW: LocaleRow = ["Image Not Available", "圖片無法使用", "图片不可用", "画像は利用できません", "이미지를 사용할 수 없음", "Bild nicht verfügbar", "Image indisponible", "Imagen no disponible", "Imagem não disponível", "Изображение недоступно"];
    pick(&ROW)
}

pub fn tr_view_icons_no_cached_hash() -> &'static str {
    const ROW: LocaleRow = ["No cached icon/banner hash found for this entity yet.", "尚未找到此實體的快取圖示/橫幅雜湊。", "尚未找到此实体的缓存图标/横幅哈希。", "このエンティティのキャッシュされたアイコン/バナーハッシュはまだ見つかりません。", "이 엔티티의 캐시된 아이콘/배너 해시를 아직 찾을 수 없습니다.", "Für diese Entität wurde noch kein zwischengespeicherter Icon-/Banner-Hash gefunden.", "Aucun hash d'icône/bannière en cache trouvé pour cette entité pour l'instant.", "Aún no se ha encontrado ningún hash de icono/banner en caché para esta entidad.", "Nenhum hash de ícone/banner em cache encontrado para esta entidade ainda.", "Для этой сущности пока не найден кэшированный хэш значка/баннера."];
    pick(&ROW)
}

pub fn tr_view_icons_url_copied(title: impl Display, url: impl Display) -> String {
    const ROW: LocaleRow = ["{title} URL (copied to clipboard):\n{url}", "{title} URL（已複製到剪貼簿）：\n{url}", "{title} URL（已复制到剪贴板）：\n{url}", "{title} URL（クリップボードにコピー済み）:\n{url}", "{title} URL(클립보드에 복사됨):\n{url}", "{title} URL (in die Zwischenablage kopiert):\n{url}", "URL de {title} (copiée dans le presse-papiers) :\n{url}", "URL de {title} (copiada al portapapeles):\n{url}", "URL de {title} (copiada para a área de transferência):\n{url}", "URL {title} (скопировано в буфер обмена):\n{url}"];
    let mut s = pick(&ROW).to_string();
    s = s.replace("{title}", &title.to_string());
    s = s.replace("{url}", &url.to_string());
    s
}

pub fn tr_view_icons_title_user_avatar() -> &'static str {
    const ROW: LocaleRow = ["User Avatar", "使用者頭像", "用户头像", "ユーザーアバター", "사용자 아바타", "Benutzeravatar", "Avatar de l'utilisateur", "Avatar de usuario", "Avatar do usuário", "Аватар пользователя"];
    pick(&ROW)
}

pub fn tr_view_icons_title_server_avatar() -> &'static str {
    const ROW: LocaleRow = ["Server Avatar", "伺服器頭像", "服务器头像", "サーバーアバター", "서버 아바타", "Serveravatar", "Avatar du serveur", "Avatar del servidor", "Avatar do servidor", "Аватар сервера"];
    pick(&ROW)
}

pub fn tr_view_icons_title_user_banner() -> &'static str {
    const ROW: LocaleRow = ["User Banner", "使用者橫幅", "用户横幅", "ユーザーバナー", "사용자 배너", "Benutzerbanner", "Bannière de l'utilisateur", "Banner de usuario", "Banner do usuário", "Баннер пользователя"];
    pick(&ROW)
}

pub fn tr_view_icons_title_server_icon() -> &'static str {
    const ROW: LocaleRow = ["Server Icon", "伺服器圖示", "服务器图标", "サーバーアイコン", "서버 아이콘", "Servericon", "Icône du serveur", "Icono del servidor", "Ícone do servidor", "Значок сервера"];
    pick(&ROW)
}

pub fn tr_view_icons_title_server_banner() -> &'static str {
    const ROW: LocaleRow = ["Server Banner", "伺服器橫幅", "服务器横幅", "サーバーバナー", "서버 배너", "Serverbanner", "Bannière du serveur", "Banner del servidor", "Banner do servidor", "Баннер сервера"];
    pick(&ROW)
}

pub fn tr_view_icons_title_channel_icon() -> &'static str {
    const ROW: LocaleRow = ["Channel Icon", "頻道圖示", "频道图标", "チャンネルアイコン", "채널 아이콘", "Kanalicon", "Icône du salon", "Icono del canal", "Ícone do canal", "Значок канала"];
    pick(&ROW)
}

pub fn tr_ml_action_view_log() -> &'static str {
    const ROW: LocaleRow = ["View Message Log", "檢視訊息記錄", "查看消息日志", "メッセージログを表示", "메시지 로그 보기", "Nachrichtenprotokoll anzeigen", "Voir le journal des messages", "Ver registro de mensajes", "Ver registro de mensagens", "Просмотреть журнал сообщений"];
    pick(&ROW)
}

pub fn tr_ml_action_view_latest_history() -> &'static str {
    const ROW: LocaleRow = ["View Edit History", "檢視編輯歷史", "查看编辑历史", "編集履歴を表示", "편집 기록 보기", "Bearbeitungsverlauf anzeigen", "Voir l'historique des modifications", "Ver historial de ediciones", "Ver histórico de edições", "Просмотреть историю изменений"];
    pick(&ROW)
}

pub fn tr_ml_action_clear_all() -> &'static str {
    const ROW: LocaleRow = ["Clear All Logs", "清除所有記錄", "清除所有日志", "すべてのログをクリア", "모든 로그 지우기", "Alle Protokolle löschen", "Effacer tous les journaux", "Borrar todos los registros", "Limpar todos os registros", "Очистить все журналы"];
    pick(&ROW)
}

pub fn tr_ml_choice_red_text() -> &'static str {
    const ROW: LocaleRow = ["Red text", "紅色文字", "红色文字", "赤いテキスト", "빨간색 텍스트", "Roter Text", "Texte rouge", "Texto rojo", "Texto vermelho", "Красный текст"];
    pick(&ROW)
}

pub fn tr_ml_choice_red_overlay() -> &'static str {
    const ROW: LocaleRow = ["Red overlay", "紅色覆蓋", "红色覆盖", "赤いオーバーレイ", "빨간색 오버레이", "Rote Überlagerung", "Superposition rouge", "Superposición roja", "Sobreposição vermelha", "Красное наложение"];
    pick(&ROW)
}

pub fn tr_ml_session_log_title() -> &'static str {
    const ROW: LocaleRow = ["MessageLogger — Session Log", "MessageLogger — 工作階段記錄", "MessageLogger — 会话日志", "MessageLogger — セッションログ", "MessageLogger — 세션 로그", "MessageLogger — Sitzungsprotokoll", "MessageLogger — Journal de session", "MessageLogger — Registro de sesión", "MessageLogger — Registro da sessão", "MessageLogger — Журнал сеанса"];
    pick(&ROW)
}

pub fn tr_ml_no_logged_messages() -> &'static str {
    const ROW: LocaleRow = ["No deleted or edited messages have been logged in this session yet.", "此工作階段中尚未記錄任何已刪除或已編輯的訊息。", "此会话中尚未记录任何已删除或已编辑的消息。", "このセッションでは、削除または編集されたメッセージはまだ記録されていません。", "이 세션에서 삭제되거나 편집된 메시지가 아직 기록되지 않았습니다.", "In dieser Sitzung wurden noch keine gelöschten oder bearbeiteten Nachrichten protokolliert.", "Aucun message supprimé ou modifié n'a encore été enregistré dans cette session.", "Aún no se han registrado mensajes eliminados o editados en esta sesión.", "Nenhuma mensagem excluída ou editada foi registrada nesta sessão ainda.", "В этом сеансе ещё не было записано ни одного удалённого или изменённого сообщения."];
    pick(&ROW)
}

pub fn tr_ml_log_tag_deleted() -> &'static str {
    const ROW: LocaleRow = ["[DELETED]", "[已刪除]", "[已删除]", "[削除済み]", "[삭제됨]", "[GELÖSCHT]", "[SUPPRIMÉ]", "[ELIMINADO]", "[EXCLUÍDO]", "[УДАЛЕНО]"];
    pick(&ROW)
}

pub fn tr_ml_log_tag_edited() -> &'static str {
    const ROW: LocaleRow = ["[EDITED]", "[已編輯]", "[已编辑]", "[編集済み]", "[편집됨]", "[BEARBEITET]", "[MODIFIÉ]", "[EDITADO]", "[EDITADO]", "[ИЗМЕНЕНО]"];
    pick(&ROW)
}

pub fn tr_ml_unknown_author() -> &'static str {
    const ROW: LocaleRow = ["unknown", "未知", "未知", "不明", "알 수 없음", "unbekannt", "inconnu", "desconocido", "desconhecido", "неизвестно"];
    pick(&ROW)
}

pub fn tr_ml_log_entry(tag: impl Display, edits: impl Display, author: impl Display, ch: impl Display, preview: impl Display) -> String {
    const ROW: LocaleRow = ["{tag} (edits: {edits}) @{author} in #{ch}: {preview}", "{tag}（編輯：{edits}）@{author} 於 #{ch}：{preview}", "{tag}（编辑：{edits}）@{author} 在 #{ch}：{preview}", "{tag}（編集: {edits}）@{author} の #{ch}: {preview}", "{tag} (편집: {edits}) @{author} - #{ch}: {preview}", "{tag} (Bearbeitungen: {edits}) @{author} in #{ch}: {preview}", "{tag} (modifications : {edits}) @{author} dans #{ch} : {preview}", "{tag} (ediciones: {edits}) @{author} en #{ch}: {preview}", "{tag} (edições: {edits}) @{author} em #{ch}: {preview}", "{tag} (изменений: {edits}) @{author} в #{ch}: {preview}"];
    let mut s = pick(&ROW).to_string();
    s = s.replace("{tag}", &tag.to_string());
    s = s.replace("{edits}", &edits.to_string());
    s = s.replace("{author}", &author.to_string());
    s = s.replace("{ch}", &ch.to_string());
    s = s.replace("{preview}", &preview.to_string());
    s
}

pub fn tr_ml_more_logged(count: impl Display) -> String {
    const ROW: LocaleRow = ["...and {count} more logged messages.", "……以及另外 {count} 則已記錄的訊息。", "……以及另外 {count} 条已记录的消息。", "…他に {count} 件の記録されたメッセージがあります。", "…외 {count}개의 기록된 메시지가 더 있습니다.", "…und {count} weitere protokollierte Nachrichten.", "…et {count} autres messages enregistrés.", "…y {count} mensajes registrados más.", "…e mais {count} mensagens registradas.", "…и ещё {count} записанных сообщений."];
    let mut s = pick(&ROW).to_string();
    s = s.replace("{count}", &count.to_string());
    s
}

pub fn tr_ml_edit_history_title() -> &'static str {
    const ROW: LocaleRow = ["Message Edit History", "訊息編輯歷史", "消息编辑历史", "メッセージ編集履歴", "메시지 편집 기록", "Nachrichten-Bearbeitungsverlauf", "Historique des modifications du message", "Historial de ediciones del mensaje", "Histórico de edições da mensagem", "История изменений сообщения"];
    pick(&ROW)
}

pub fn tr_ml_no_edited_history() -> &'static str {
    const ROW: LocaleRow = ["No edited messages with edit history have been logged yet.", "尚未記錄任何具有編輯歷史的已編輯訊息。", "尚未记录任何具有编辑历史的已编辑消息。", "編集履歴を持つ編集済みメッセージはまだ記録されていません。", "편집 기록이 있는 편집된 메시지가 아직 기록되지 않았습니다.", "Es wurden noch keine bearbeiteten Nachrichten mit Bearbeitungsverlauf protokolliert.", "Aucun message modifié avec historique de modifications n'a encore été enregistré.", "Aún no se ha registrado ningún mensaje editado con historial de ediciones.", "Nenhuma mensagem editada com histórico de edições foi registrada ainda.", "Пока не записано ни одного изменённого сообщения с историей изменений."];
    pick(&ROW)
}

pub fn tr_ml_edit_state_not_logged() -> &'static str {
    const ROW: LocaleRow = ["This edit state was not logged so it can't be displayed.", "此編輯狀態未被記錄，因此無法顯示。", "此编辑状态未被记录，因此无法显示。", "この編集状態は記録されていないため表示できません。", "이 편집 상태는 기록되지 않아 표시할 수 없습니다.", "Dieser Bearbeitungszustand wurde nicht protokolliert und kann daher nicht angezeigt werden.", "Cet état de modification n'a pas été enregistré et ne peut donc pas être affiché.", "Este estado de edición no se registró, por lo que no se puede mostrar.", "Este estado de edição não foi registrado, portanto não pode ser exibido.", "Это состояние изменения не было записано, поэтому его нельзя отобразить."];
    pick(&ROW)
}

pub fn tr_ml_current() -> &'static str {
    const ROW: LocaleRow = ["Current", "目前", "当前", "現在", "현재", "Aktuell", "Actuel", "Actual", "Atual", "Текущее"];
    pick(&ROW)
}

pub fn tr_ml_edit_number(n: impl Display) -> String {
    const ROW: LocaleRow = ["Edit #{n}", "編輯 #{n}", "编辑 #{n}", "編集 #{n}", "편집 #{n}", "Bearbeitung #{n}", "Modification #{n}", "Edición #{n}", "Edição #{n}", "Изменение #{n}"];
    let mut s = pick(&ROW).to_string();
    s = s.replace("{n}", &n.to_string());
    s
}

pub fn tr_ml_latest() -> &'static str {
    const ROW: LocaleRow = ["Latest", "最新", "最新", "最新", "최신", "Neueste", "Dernier", "Último", "Mais recente", "Последнее"];
    pick(&ROW)
}

pub fn tr_ml_latest_suffix(label: impl Display) -> String {
    const ROW: LocaleRow = ["{label} (Latest)", "{label}（最新）", "{label}（最新）", "{label}（最新）", "{label} (최신)", "{label} (Neueste)", "{label} (Dernier)", "{label} (Último)", "{label} (Mais recente)", "{label} (Последнее)"];
    let mut s = pick(&ROW).to_string();
    s = s.replace("{label}", &label.to_string());
    s
}

pub fn tr_ml_toggled_highlight(msg_id: impl Display) -> String {
    const ROW: LocaleRow = ["Toggled deleted highlight for message {msg_id}.", "已切換訊息 {msg_id} 的刪除醒目提示。", "已切换消息 {msg_id} 的删除高亮显示。", "メッセージ {msg_id} の削除ハイライトを切り替えました。", "메시지 {msg_id}의 삭제 강조 표시를 전환했습니다.", "Hervorhebung gelöschter Nachrichten für Nachricht {msg_id} umgeschaltet.", "Surlignage des messages supprimés basculé pour le message {msg_id}.", "Se alternó el resaltado de eliminados para el mensaje {msg_id}.", "Destaque de mensagens excluídas alternado para a mensagem {msg_id}.", "Подсветка удалённых сообщений для сообщения {msg_id} переключена."];
    let mut s = pick(&ROW).to_string();
    s = s.replace("{msg_id}", &msg_id.to_string());
    s
}

pub fn tr_ml_history_summary_modal(msg_id: impl Display) -> String {
    const ROW: LocaleRow = ["Edit history for message {msg_id} (open Plugin Settings -> MessageLogger -> View Edit History for full session tabs).", "訊息 {msg_id} 的編輯歷史（開啟 插件設定 -> MessageLogger -> 檢視編輯歷史 以取得完整工作階段分頁）。", "消息 {msg_id} 的编辑历史（打开 插件设置 -> MessageLogger -> 查看编辑历史 以获取完整会话标签页）。", "メッセージ {msg_id} の編集履歴（完全なセッションタブを表示するには プラグイン設定 -> MessageLogger -> 編集履歴を表示 を開いてください）。", "메시지 {msg_id}의 편집 기록(전체 세션 탭을 보려면 플러그인 설정 -> MessageLogger -> 편집 기록 보기 열기).", "Bearbeitungsverlauf für Nachricht {msg_id} (für vollständige Sitzungsregisterkarten Plugin-Einstellungen -> MessageLogger -> Bearbeitungsverlauf anzeigen öffnen).", "Historique des modifications du message {msg_id} (ouvrez Paramètres de l'extension -> MessageLogger -> Voir l'historique des modifications pour tous les onglets de session).", "Historial de ediciones del mensaje {msg_id} (abre Ajustes del complemento -> MessageLogger -> Ver historial de ediciones para ver todas las pestañas de sesión).", "Histórico de edições da mensagem {msg_id} (abra Configurações do plugin -> MessageLogger -> Ver histórico de edições para abas completas da sessão).", "История изменений сообщения {msg_id} (откройте Настройки плагина -> MessageLogger -> Просмотреть историю изменений для полных вкладок сеанса)."];
    let mut s = pick(&ROW).to_string();
    s = s.replace("{msg_id}", &msg_id.to_string());
    s
}

pub fn tr_ml_cleared_history(msg_id: impl Display) -> String {
    const ROW: LocaleRow = ["Cleared history for message {msg_id}.", "已清除訊息 {msg_id} 的歷史記錄。", "已清除消息 {msg_id} 的历史记录。", "メッセージ {msg_id} の履歴をクリアしました。", "메시지 {msg_id}의 기록을 지웠습니다.", "Verlauf für Nachricht {msg_id} gelöscht.", "Historique effacé pour le message {msg_id}.", "Se borró el historial del mensaje {msg_id}.", "Histórico da mensagem {msg_id} limpo.", "История сообщения {msg_id} очищена."];
    let mut s = pick(&ROW).to_string();
    s = s.replace("{msg_id}", &msg_id.to_string());
    s
}

pub fn tr_ml_confirm_clear_channel(ch_id: impl Display) -> String {
    const ROW: LocaleRow = ["Are you sure you want to clear all logged messages in channel {ch_id}?", "您確定要清除頻道 {ch_id} 中所有已記錄的訊息嗎？", "您确定要清除频道 {ch_id} 中所有已记录的消息吗？", "チャンネル {ch_id} の記録されたすべてのメッセージをクリアしてもよろしいですか？", "채널 {ch_id}에 기록된 모든 메시지를 지우시겠습니까?", "Sind Sie sicher, dass Sie alle protokollierten Nachrichten in Kanal {ch_id} löschen möchten?", "Voulez-vous vraiment effacer tous les messages enregistrés dans le salon {ch_id} ?", "¿Está seguro de que desea borrar todos los mensajes registrados en el canal {ch_id}?", "Tem certeza de que deseja limpar todas as mensagens registradas no canal {ch_id}?", "Вы уверены, что хотите очистить все записанные сообщения в канале {ch_id}?"];
    let mut s = pick(&ROW).to_string();
    s = s.replace("{ch_id}", &ch_id.to_string());
    s
}

pub fn tr_ml_cleared_channel_log(ch_id: impl Display) -> String {
    const ROW: LocaleRow = ["Cleared message log for channel {ch_id}.", "已清除頻道 {ch_id} 的訊息記錄。", "已清除频道 {ch_id} 的消息记录。", "チャンネル {ch_id} のメッセージログをクリアしました。", "채널 {ch_id}의 메시지 로그를 지웠습니다.", "Nachrichtenprotokoll für Kanal {ch_id} gelöscht.", "Journal des messages du salon {ch_id} effacé.", "Se borró el registro de mensajes del canal {ch_id}.", "Registro de mensagens do canal {ch_id} limpo.", "Журнал сообщений канала {ch_id} очищен."];
    let mut s = pick(&ROW).to_string();
    s = s.replace("{ch_id}", &ch_id.to_string());
    s
}

pub fn tr_ml_no_history() -> &'static str {
    const ROW: LocaleRow = ["No edited or deleted messages have been logged in this session yet.", "此工作階段尚未記錄任何已編輯或已刪除的訊息。", "此会话尚未记录任何已编辑或已删除的消息。", "このセッションではまだ編集済みまたは削除済みのメッセージは記録されていません。", "이 세션에서 아직 수정되거나 삭제된 메시지가 기록되지 않았습니다.", "In dieser Sitzung wurden noch keine bearbeiteten oder gelöschten Nachrichten protokolliert.", "Aucun message modifié ou supprimé n'a encore été enregistré dans cette session.", "Todavía no se ha registrado ningún mensaje editado o eliminado en esta sesión.", "Nenhuma mensagem editada ou excluída foi registrada nesta sessão ainda.", "В этом сеансе ещё не зарегистрировано отредактированных или удалённых сообщений."];
    pick(&ROW)
}

pub fn tr_ml_edited_suffix() -> &'static str {
    const ROW: LocaleRow = ["*(edited)*", "*（已編輯）*", "*（已编辑）*", "*（編集済み）*", "*(수정됨)*", "*(bearbeitet)*", "*(modifié)*", "*(editado)*", "*(editado)*", "*(изменено)*"];
    pick(&ROW)
}

pub fn tr_ml_deleted_placeholder() -> &'static str {
    const ROW: LocaleRow = ["*(deleted message)*", "*（已刪除的訊息）*", "*（已删除的消息）*", "*（削除されたメッセージ）*", "*(삭제된 메시지)*", "*(gelöschte Nachricht)*", "*(message supprimé)*", "*(mensaje eliminado)*", "*(mensagem excluída)*", "*(удалённое сообщение)*"];
    pick(&ROW)
}

pub fn tr_ml_deleted_collapsed_placeholder() -> &'static str {
    const ROW: LocaleRow = ["||*(deleted message)*||", "||*（已刪除的訊息）*||", "||*（已删除的消息）*||", "||*（削除されたメッセージ）*||", "||*(삭제된 메시지)*||", "||*(gelöschte Nachricht)*||", "||*(message supprimé)*||", "||*(mensaje eliminado)*||", "||*(mensagem excluída)*||", "||*(удалённое сообщение)*||"];
    pick(&ROW)
}

pub fn tr_ml_deleted_suffix() -> &'static str {
    const ROW: LocaleRow = ["*(deleted)*", "*（已刪除）*", "*（已删除）*", "*（削除済み）*", "*(삭제됨)*", "*(gelöscht)*", "*(supprimé)*", "*(eliminado)*", "*(excluído)*", "*(удалено)*"];
    pick(&ROW)
}

pub fn tr_ml_deleted_collapsed_suffix(preview: impl Display) -> String {
    const ROW: LocaleRow = ["||~~{preview}~~|| *(deleted)*", "||~~{preview}~~|| *（已刪除）*", "||~~{preview}~~|| *（已删除）*", "||~~{preview}~~|| *（削除済み）*", "||~~{preview}~~|| *(삭제됨)*", "||~~{preview}~~|| *(gelöscht)*", "||~~{preview}~~|| *(supprimé)*", "||~~{preview}~~|| *(eliminado)*", "||~~{preview}~~|| *(excluído)*", "||~~{preview}~~|| *(удалено)*"];
    let mut s = pick(&ROW).to_string();
    s = s.replace("{preview}", &preview.to_string());
    s
}

pub fn tr_ml_deleted_overlay(content: impl Display) -> String {
    const ROW: LocaleRow = ["> ~~{content}~~ *(deleted)*", "> ~~{content}~~ *（已刪除）*", "> ~~{content}~~ *（已删除）*", "> ~~{content}~~ *（削除済み）*", "> ~~{content}~~ *(삭제됨)*", "> ~~{content}~~ *(gelöscht)*", "> ~~{content}~~ *(supprimé)*", "> ~~{content}~~ *(eliminado)*", "> ~~{content}~~ *(excluído)*", "> ~~{content}~~ *(удалено)*"];
    let mut s = pick(&ROW).to_string();
    s = s.replace("{content}", &content.to_string());
    s
}

pub fn tr_ml_deleted_strike(content: impl Display) -> String {
    const ROW: LocaleRow = ["~~{content}~~ *(deleted)*", "~~{content}~~ *（已刪除）*", "~~{content}~~ *（已删除）*", "~~{content}~~ *（削除済み）*", "~~{content}~~ *(삭제됨)*", "~~{content}~~ *(gelöscht)*", "~~{content}~~ *(supprimé)*", "~~{content}~~ *(eliminado)*", "~~{content}~~ *(excluído)*", "~~{content}~~ *(удалено)*"];
    let mut s = pick(&ROW).to_string();
    s = s.replace("{content}", &content.to_string());
    s
}

pub fn tr_ml_empty_message() -> &'static str {
    const ROW: LocaleRow = ["*(empty message)*", "*（空白訊息）*", "*（空消息）*", "*（空のメッセージ）*", "*(빈 메시지)*", "*(leere Nachricht)*", "*(message vide)*", "*(mensaje vacío)*", "*(mensagem vazia)*", "*(пустое сообщение)*"];
    pick(&ROW)
}

pub fn tr_ml_deleted_embed_collapsed() -> &'static str {
    const ROW: LocaleRow = ["🗑️ **Deleted message (collapsed)**", "🗑️ **已刪除的訊息（已摺疊）**", "🗑️ **已删除的消息（已折叠）**", "🗑️ **削除されたメッセージ（折りたたみ）**", "🗑️ **삭제된 메시지 (접힘)**", "🗑️ **Gelöschte Nachricht (eingeklappt)**", "🗑️ **Message supprimé (réduit)**", "🗑️ **Mensaje eliminado (contraído)**", "🗑️ **Mensagem excluída (recolhida)**", "🗑️ **Удалённое сообщение (свёрнуто)**"];
    pick(&ROW)
}

pub fn tr_ml_deleted_embed() -> &'static str {
    const ROW: LocaleRow = ["🗑️ **Deleted message**", "🗑️ **已刪除的訊息**", "🗑️ **已删除的消息**", "🗑️ **削除されたメッセージ**", "🗑️ **삭제된 메시지**", "🗑️ **Gelöschte Nachricht**", "🗑️ **Message supprimé**", "🗑️ **Mensaje eliminado**", "🗑️ **Mensagem excluída**", "🗑️ **Удалённое сообщение**"];
    pick(&ROW)
}

pub fn tr_ml_deleted_embed_footer() -> &'static str {
    const ROW: LocaleRow = ["🗑️ Deleted message • MessageLogger", "🗑️ 已刪除的訊息 • MessageLogger", "🗑️ 已删除的消息 • MessageLogger", "🗑️ 削除されたメッセージ • MessageLogger", "🗑️ 삭제된 메시지 • MessageLogger", "🗑️ Gelöschte Nachricht • MessageLogger", "🗑️ Message supprimé • MessageLogger", "🗑️ Mensaje eliminado • MessageLogger", "🗑️ Mensagem excluída • MessageLogger", "🗑️ Удалённое сообщение • MessageLogger"];
    pick(&ROW)
}

pub fn tr_ml_deleted_content_placeholder() -> &'static str {
    const ROW: LocaleRow = ["[deleted message]", "[已刪除的訊息]", "[已删除的消息]", "[削除されたメッセージ]", "[삭제된 메시지]", "[gelöschte Nachricht]", "[message supprimé]", "[mensaje eliminado]", "[mensagem excluída]", "[удалённое сообщение]"];
    pick(&ROW)
}

pub fn tr_copy_user_urls_copied(url: impl Display) -> String {
    const ROW: LocaleRow = ["Copied {url}", "已複製 {url}", "已复制 {url}", "{url} をコピーしました", "{url} 복사됨", "{url} kopiert", "{url} copié", "Se copió {url}", "{url} copiado", "Скопировано: {url}"];
    let mut s = pick(&ROW).to_string();
    s = s.replace("{url}", &url.to_string());
    s
}

pub fn tr_new_guild_settings_applied() -> &'static str {
    const ROW: LocaleRow = ["Applied default notification settings to server.", "已將預設通知設定套用至伺服器。", "已将默认通知设置应用到服务器。", "サーバーにデフォルトの通知設定を適用しました。", "서버에 기본 알림 설정을 적용했습니다.", "Standard-Benachrichtigungseinstellungen auf Server angewendet.", "Paramètres de notification par défaut appliqués au serveur.", "Se aplicó la configuración de notificaciones predeterminada al servidor.", "Configurações padrão de notificação aplicadas ao servidor.", "На сервер применены настройки уведомлений по умолчанию."];
    pick(&ROW)
}

pub fn tr_unsuppress_embeds_no_channel() -> &'static str {
    const ROW: LocaleRow = ["Channel ID unavailable for this message.", "此訊息無法取得頻道 ID。", "此消息无法获取频道 ID。", "このメッセージのチャンネル ID を取得できません。", "이 메시지의 채널 ID를 사용할 수 없습니다.", "Kanal-ID für diese Nachricht nicht verfügbar.", "ID du salon indisponible pour ce message.", "ID del canal no disponible para este mensaje.", "ID do canal indisponível para esta mensagem.", "ID канала недоступен для этого сообщения."];
    pick(&ROW)
}

pub fn tr_unsuppress_embeds_requested_unsuppress() -> &'static str {
    const ROW: LocaleRow = ["Requested embed unsuppress.", "已要求取消隱藏嵌入內容。", "已请求取消隐藏嵌入内容。", "埋め込みの非表示解除をリクエストしました。", "임베드 숨김 해제를 요청했습니다.", "Aufheben der Embed-Unterdrückung angefordert.", "Demande de réaffichage de l'intégration.", "Se solicitó desocultar el embed.", "Solicitação de reexibição do embed enviada.", "Запрошено снятие скрытия встраиваемого содержимого."];
    pick(&ROW)
}

pub fn tr_unsuppress_embeds_requested_suppress() -> &'static str {
    const ROW: LocaleRow = ["Requested embed suppress.", "已要求隱藏嵌入內容。", "已请求隐藏嵌入内容。", "埋め込みの非表示をリクエストしました。", "임베드 숨김을 요청했습니다.", "Unterdrückung von Embeds angefordert.", "Demande de masquage de l'intégration.", "Se solicitó ocultar el embed.", "Solicitação de ocultação do embed enviada.", "Запрошено скрытие встраиваемого содержимого."];
    pick(&ROW)
}

pub fn tr_streamer_mode_title() -> &'static str {
    const ROW: LocaleRow = ["Streamer Mode", "實況模式", "直播模式", "ストリーマーモード", "스트리머 모드", "Streamer-Modus", "Mode streamer", "Modo streamer", "Modo streamer", "Режим стримера"];
    pick(&ROW)
}

pub fn tr_streamer_mode_started() -> &'static str {
    const ROW: LocaleRow = ["Stream started — streamer mode enabled", "實況已開始 — 已啟用實況模式", "直播已开始 — 已启用直播模式", "配信が開始されました — ストリーマーモードを有効にしました", "스트림이 시작됨 — 스트리머 모드 활성화됨", "Stream gestartet — Streamer-Modus aktiviert", "Stream démarré — mode streamer activé", "Transmisión iniciada — modo streamer activado", "Transmissão iniciada — modo streamer ativado", "Трансляция началась — режим стримера включён"];
    pick(&ROW)
}

pub fn tr_streamer_mode_ended() -> &'static str {
    const ROW: LocaleRow = ["Stream ended — streamer mode disabled", "實況已結束 — 已停用實況模式", "直播已结束 — 已禁用直播模式", "配信が終了しました — ストリーマーモードを無効にしました", "스트림이 종료됨 — 스트리머 모드 비활성화됨", "Stream beendet — Streamer-Modus deaktiviert", "Stream terminé — mode streamer désactivé", "Transmisión finalizada — modo streamer desactivado", "Transmissão encerrada — modo streamer desativado", "Трансляция завершилась — режим стримера отключён"];
    pick(&ROW)
}

pub fn tr_relationship_title_removed_server() -> &'static str {
    const ROW: LocaleRow = ["Removed from Server", "已從伺服器移除", "已从服务器移除", "サーバーから削除されました", "서버에서 제거됨", "Vom Server entfernt", "Retiré du serveur", "Eliminado del servidor", "Removido do servidor", "Удалён с сервера"];
    pick(&ROW)
}

pub fn tr_relationship_title_friend_removed() -> &'static str {
    const ROW: LocaleRow = ["Friend Removed", "已移除好友", "已移除好友", "フレンドを削除しました", "친구 삭제됨", "Freund entfernt", "Ami retiré", "Amigo eliminado", "Amigo removido", "Друг удалён"];
    pick(&ROW)
}

pub fn tr_relationship_title_request_cancelled() -> &'static str {
    const ROW: LocaleRow = ["Friend Request Cancelled", "交友邀請已取消", "好友请求已取消", "フレンドリクエストが取り消されました", "친구 요청 취소됨", "Freundschaftsanfrage abgebrochen", "Demande d'ami annulée", "Solicitud de amistad cancelada", "Pedido de amizade cancelado", "Запрос в друзья отменён"];
    pick(&ROW)
}

pub fn tr_relationship_title_removed_group() -> &'static str {
    const ROW: LocaleRow = ["Removed from Group DM", "已從群組私訊移除", "已从群组私信移除", "グループDMから削除されました", "그룹 DM에서 제거됨", "Aus Gruppen-DM entfernt", "Retiré du DM de groupe", "Eliminado del MD grupal", "Removido do DM em grupo", "Удалён из группового ЛС"];
    pick(&ROW)
}

pub fn tr_relationship_body_removed_server_offline(name: impl Display, id: impl Display) -> String {
    const ROW: LocaleRow = ["You were removed from guild '{name}' ({id}) while offline", "您在離線時被移出伺服器「{name}」（{id}）", "您在离线时被移出服务器“{name}”（{id}）", "オフライン中にサーバー「{name}」（{id}）から削除されました", "오프라인 상태에서 서버 '{name}'({id})에서 제거되었습니다", "Sie wurden offline von Server „{name}“ ({id}) entfernt", "Vous avez été retiré du serveur « {name} » ({id}) hors ligne", "Se te eliminó del servidor «{name}» ({id}) mientras estabas desconectado", "Você foi removido do servidor '{name}' ({id}) enquanto estava offline", "Вы были удалены с сервера «{name}» ({id}), пока были офлайн"];
    let mut s = pick(&ROW).to_string();
    s = s.replace("{name}", &name.to_string());
    s = s.replace("{id}", &id.to_string());
    s
}

pub fn tr_relationship_body_friend_removed_offline(name: impl Display, id: impl Display) -> String {
    const ROW: LocaleRow = ["Unfriended by '{name}' ({id}) while offline", "您在離線時被「{name}」（{id}）移除好友", "您在离线时被“{name}”（{id}）删除好友", "オフライン中に「{name}」（{id}）からフレンドを解除されました", "오프라인 상태에서 '{name}'({id})이(가) 친구를 삭제했습니다", "Offline von „{name}“ ({id}) entfreundet", "Vous avez été retiré des amis par « {name} » ({id}) hors ligne", "«{name}» ({id}) te eliminó de sus amigos mientras estabas desconectado", "Você foi removido dos amigos de '{name}' ({id}) enquanto estava offline", "«{name}» ({id}) удалил(а) вас из друзей, пока вы были офлайн"];
    let mut s = pick(&ROW).to_string();
    s = s.replace("{name}", &name.to_string());
    s = s.replace("{id}", &id.to_string());
    s
}

pub fn tr_relationship_body_removed_server(name: impl Display, id: impl Display) -> String {
    const ROW: LocaleRow = ["Removed from guild '{name}' ({id})", "已從伺服器「{name}」（{id}）移除", "已从服务器“{name}”（{id}）移除", "サーバー「{name}」（{id}）から削除されました", "서버 '{name}'({id})에서 제거되었습니다", "Von Server „{name}“ ({id}) entfernt", "Retiré du serveur « {name} » ({id})", "Eliminado del servidor «{name}» ({id})", "Removido do servidor '{name}' ({id})", "Удалён с сервера «{name}» ({id})"];
    let mut s = pick(&ROW).to_string();
    s = s.replace("{name}", &name.to_string());
    s = s.replace("{id}", &id.to_string());
    s
}

pub fn tr_relationship_body_removed_group(name: impl Display, id: impl Display) -> String {
    const ROW: LocaleRow = ["Removed from group '{name}' ({id})", "已從群組「{name}」（{id}）移除", "已从群组“{name}”（{id}）移除", "グループ「{name}」（{id}）から削除されました", "그룹 '{name}'({id})에서 제거되었습니다", "Aus Gruppe „{name}“ ({id}) entfernt", "Retiré du groupe « {name} » ({id})", "Eliminado del grupo «{name}» ({id})", "Removido do grupo '{name}' ({id})", "Удалён из группы «{name}» ({id})"];
    let mut s = pick(&ROW).to_string();
    s = s.replace("{name}", &name.to_string());
    s = s.replace("{id}", &id.to_string());
    s
}

pub fn tr_relationship_body_friend_removed(name: impl Display, id: impl Display) -> String {
    const ROW: LocaleRow = ["Unfriended by '{name}' ({id})", "已被「{name}」（{id}）移除好友", "已被“{name}”（{id}）删除好友", "「{name}」（{id}）からフレンドを解除されました", "'{name}'({id})이(가) 친구를 삭제했습니다", "Von „{name}“ ({id}) entfreundet", "Retiré des amis par « {name} » ({id})", "«{name}» ({id}) te eliminó de sus amigos", "Removido dos amigos por '{name}' ({id})", "«{name}» ({id}) удалил(а) вас из друзей"];
    let mut s = pick(&ROW).to_string();
    s = s.replace("{name}", &name.to_string());
    s = s.replace("{id}", &id.to_string());
    s
}

pub fn tr_relationship_body_request_cancelled(name: impl Display, id: impl Display) -> String {
    const ROW: LocaleRow = ["Friend request from '{name}' ({id}) cancelled", "來自「{name}」（{id}）的交友邀請已取消", "来自“{name}”（{id}）的好友请求已取消", "「{name}」（{id}）からのフレンドリクエストが取り消されました", "'{name}'({id})의 친구 요청이 취소되었습니다", "Freundschaftsanfrage von „{name}“ ({id}) abgebrochen", "Demande d'ami de « {name} » ({id}) annulée", "Solicitud de amistad de «{name}» ({id}) cancelada", "Pedido de amizade de '{name}' ({id}) cancelado", "Запрос в друзья от «{name}» ({id}) отменён"];
    let mut s = pick(&ROW).to_string();
    s = s.replace("{name}", &name.to_string());
    s = s.replace("{id}", &id.to_string());
    s
}

pub fn tr_relationship_group_dm_fallback() -> &'static str {
    const ROW: LocaleRow = ["Group DM", "群組私訊", "群组私信", "グループDM", "그룹 DM", "Gruppen-DM", "DM de groupe", "MD grupal", "DM em grupo", "Групповой ЛС"];
    pick(&ROW)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_plugins_settings_choices_actions_have_ten_language_entries() {
        let langs = ["en", "zh-TW", "zh-CN", "ja", "ko", "de", "fr", "es", "pt-BR", "ru"];
        let plugins = crate::builtin_plugins();
        assert_eq!(plugins.len(), 47);
        let mut missing = Vec::new();
        pv_core::i18n::set_manual_language(Some("en"));
        for p in &plugins {
            let m = p.meta();
            if plugin_name(m.id, "").is_empty() {
                missing.push(format!("name:{}", m.id));
            }
            if plugin_desc(m.id, "").is_empty() {
                missing.push(format!("desc:{}", m.id));
            }
            for s in m.settings {
                if setting_label(m.id, s.key, "").is_empty() {
                    missing.push(format!("setting_label:{}.{}", m.id, s.key));
                }
                if setting_desc(m.id, s.key, "").is_empty() {
                    missing.push(format!("setting_desc:{}.{}", m.id, s.key));
                }
                let choices = p.setting_choices(s.key);
                let choice_labels = p.setting_choice_labels(s.key);
                if !choice_labels.is_empty() {
                    for idx in 0..choices.len() {
                        if setting_choice_label(m.id, s.key, idx, "").is_empty() {
                            missing.push(format!("choice:{}.{}.{idx}", m.id, s.key));
                        }
                    }
                }
            }
            for act in p.plugin_actions() {
                if action_label(m.id, act.id, "").is_empty() {
                    missing.push(format!("action:{}.{}", m.id, act.id));
                }
            }
        }
        assert!(missing.is_empty(), "missing i18n entries: {missing:?}");
        for code in langs {
            pv_core::i18n::set_manual_language(Some(code));
            for p in &plugins {
                let m = p.meta();
                assert!(!plugin_name(m.id, "").is_empty(), "empty name {} in {code}", m.id);
                assert!(!plugin_desc(m.id, "").is_empty(), "empty desc {} in {code}", m.id);
            }
        }
        pv_core::i18n::set_manual_language(None);
    }
}
