// Multi-language localization for PhoenixVencord Installer.
// Automatically detects Windows UI language via GetUserDefaultUILanguage().

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    ZhTw,
    ZhCn,
    Ja,
    Ko,
    De,
    Fr,
    Es,
    PtBr,
    Ru,
}

impl Lang {
    pub fn detect() -> Self {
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
                // zh-CN (0x02), zh-SG (0x04)
                0x02 | 0x04 => Self::ZhCn,
                // zh-TW (0x01), zh-HK (0x03), zh-MO (0x05)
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

    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&l| l == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::En => "EN",
            Self::ZhTw => "繁中",
            Self::ZhCn => "简中",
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
            Self::ZhTw => "繁體中文",
            Self::ZhCn => "简体中文",
            Self::Ja => "日本語",
            Self::Ko => "한국어",
            Self::De => "Deutsch",
            Self::Fr => "Français",
            Self::Es => "Español",
            Self::PtBr => "Português (BR)",
            Self::Ru => "Русский",
        }
    }

    pub fn window_title(self) -> &'static str {
        match self {
            Self::ZhTw => "PhoenixVencord 安裝器",
            Self::ZhCn => "PhoenixVencord 安装器",
            Self::Ja => "PhoenixVencord インストーラー",
            Self::Ko => "PhoenixVencord 설치 관리자",
            Self::De => "PhoenixVencord-Installer",
            Self::Fr => "Installateur PhoenixVencord",
            Self::Es => "Instalador de PhoenixVencord",
            Self::PtBr => "Instalador do PhoenixVencord",
            Self::Ru => "Установщик PhoenixVencord",
            Self::En => "PhoenixVencord Installer",
        }
    }

    pub fn unofficial_badge(self) -> &'static str {
        match self {
            Self::ZhTw => "非官方版本",
            Self::ZhCn => "非官方版本",
            Self::Ja => "非公式版",
            Self::Ko => "비공식 버전",
            Self::De => "INOFFIZIELL",
            Self::Fr => "NON OFFICIEL",
            Self::Es => "NO OFICIAL",
            Self::PtBr => "NÃO OFICIAL",
            Self::Ru => "НЕОФИЦ.",
            Self::En => "UNOFFICIAL",
        }
    }

    pub fn header_meta(self, version: &str, target: &str) -> String {
        match self {
            Self::ZhTw => format!("非官方 Phoenix 移植版 v{version}  |  目標：{target}"),
            Self::ZhCn => format!("非官方 Phoenix 移植版 v{version}  |  目标：{target}"),
            Self::Ja => format!("非公式 Phoenix 移植版 v{version}  |  対象: {target}"),
            Self::Ko => format!("비공식 Phoenix 포트 v{version}  |  대상: {target}"),
            Self::De => format!("Inoffizieller Phoenix-Port v{version}  |  Ziel: {target}"),
            Self::Fr => format!("Portage Phoenix non officiel v{version}  |  Cible : {target}"),
            Self::Es => format!("Port no oficial de Phoenix v{version}  |  Destino: {target}"),
            Self::PtBr => format!("Port não oficial do Phoenix v{version}  |  Destino: {target}"),
            Self::Ru => format!("Неофициальный порт Phoenix v{version}  |  Путь: {target}"),
            Self::En => format!("Unofficial Phoenix port v{version}  |  Target: {target}"),
        }
    }

    pub fn notice_title(self) -> &'static str {
        match self {
            Self::ZhTw => "非官方 PhoenixVencord 版本 — 這不是 Vencord 官方發行版。",
            Self::ZhCn => "非官方 PhoenixVencord 版本 — 这不是 Vencord 官方发行版。",
            Self::Ja => "非公式 PhoenixVencord ビルド — Vencord 公式リリースではありません。",
            Self::Ko => "비공식 PhoenixVencord 빌드 — 공식 Vencord 릴리스가 아닙니다.",
            Self::De => "Inoffizieller PhoenixVencord-Build — KEINE offizielle Vencord-Version.",
            Self::Fr => "Version non officielle de PhoenixVencord — PAS une version officielle de Vencord.",
            Self::Es => "Compilación no oficial de PhoenixVencord — NO es una versión oficial de Vencord.",
            Self::PtBr => "Compilação não oficial do PhoenixVencord — NÃO é uma versão oficial do Vencord.",
            Self::Ru => "Неофициальная сборка PhoenixVencord — НЕ официальный релиз Vencord.",
            Self::En => "Unofficial PhoenixVencord build — NOT an official Vencord release.",
        }
    }

    pub fn notice_body(self) -> &'static str {
        match self {
            Self::ZhTw => "Discord Phoenix 社群移植版（與 Vencord 官方無關）。絕不會上傳任何憑證或帳號資訊。",
            Self::ZhCn => "Discord Phoenix 社区移植版（与 Vencord 官方无关）。绝不会上传任何凭据或账号信息。",
            Self::Ja => "Discord Phoenix 向けコミュニティ移植版（Vencord 公式とは無関係）。認証情報は一切送信されません。",
            Self::Ko => "Discord Phoenix 커뮤니티 포트(Vencord 공식과 무관). 자격 증명은 절대 업로드되지 않습니다.",
            Self::De => "Community-Port für Discord Phoenix (nicht mit Vencord verbunden). Zugangsdaten werden nie hochgeladen.",
            Self::Fr => "Portage communautaire pour Discord Phoenix (non affilié à Vencord). Aucun identifiant n'est envoyé.",
            Self::Es => "Port comunitario para Discord Phoenix (sin afiliación con Vencord). Nunca se suben credenciales.",
            Self::PtBr => "Port comunitário para Discord Phoenix (sem vínculo com o Vencord). Credenciais nunca são enviadas.",
            Self::Ru => "Порт сообщества для Discord Phoenix (не связан с Vencord). Учетные данные не передаются.",
            Self::En => "Community port for Discord Phoenix (not affiliated with Vencord). Credentials are never uploaded.",
        }
    }

    pub fn select_install_heading(self) -> &'static str {
        match self {
            Self::ZhTw => "選擇 Discord 安裝路徑",
            Self::ZhCn => "选择 Discord 安装路径",
            Self::Ja => "Discord インストールを選択",
            Self::Ko => "Discord 설치 선택",
            Self::De => "Discord-Installation auswählen",
            Self::Fr => "Sélectionner une installation Discord",
            Self::Es => "Seleccionar instalación de Discord",
            Self::PtBr => "Selecionar instalação do Discord",
            Self::Ru => "Выберите установку Discord",
            Self::En => "Select a Discord Install",
        }
    }

    pub fn add_custom_install(self) -> &'static str {
        match self {
            Self::ZhTw => "新增自訂路徑",
            Self::ZhCn => "添加自定义路径",
            Self::Ja => "カスタムパスを追加",
            Self::Ko => "사용자 지정 추가",
            Self::De => "Benutzerdefiniert hinzufügen",
            Self::Fr => "Ajouter un chemin",
            Self::Es => "Añadir ruta personalizada",
            Self::PtBr => "Adicionar caminho",
            Self::Ru => "Добавить путь",
            Self::En => "Add custom install",
        }
    }

    pub fn refresh(self) -> &'static str {
        match self {
            Self::ZhTw => "重新整理",
            Self::ZhCn => "刷新",
            Self::Ja => "更新",
            Self::Ko => "새로고침",
            Self::De => "Aktualisieren",
            Self::Fr => "Actualiser",
            Self::Es => "Actualizar",
            Self::PtBr => "Atualizar",
            Self::Ru => "Обновить",
            Self::En => "Refresh",
        }
    }

    pub fn no_installs_found(self) -> &'static str {
        match self {
            Self::ZhTw => "找不到 Discord Phoenix 安裝。請點擊「新增自訂路徑」或將資料夾拖曳至此。",
            Self::ZhCn => "未找到 Discord Phoenix 安装。请点击“添加自定义路径”或将文件夹拖放至此。",
            Self::Ja => "Discord Phoenix が見つかりません。「カスタムパスを追加」をクリックするかフォルダをドロップしてください。",
            Self::Ko => "Discord Phoenix 설치를 찾을 수 없습니다. \"사용자 지정 추가\"를 클릭하거나 폴더를 드롭하세요.",
            Self::De => "Keine Discord Phoenix-Installation gefunden. Klicken Sie auf „Benutzerdefiniert hinzufügen“ oder ziehen Sie einen Ordner hierher.",
            Self::Fr => "Aucune installation Discord Phoenix trouvée. Cliquez sur « Ajouter un chemin » ou déposez un dossier ici.",
            Self::Es => "No se encontraron instalaciones de Discord Phoenix. Haz clic en «Añadir ruta personalizada» o suelta una carpeta aquí.",
            Self::PtBr => "Nenhuma instalação do Discord Phoenix encontrada. Clique em \"Adicionar caminho\" ou solte uma pasta aqui.",
            Self::Ru => "Установки Discord Phoenix не найдены. Нажмите «Добавить путь» или перетащите папку сюда.",
            Self::En => "No Discord Phoenix installs found. Click \"Add custom install\" or drop a folder here.",
        }
    }

    pub fn running(self) -> &'static str {
        match self {
            Self::ZhTw => "執行中",
            Self::ZhCn => "运行中",
            Self::Ja => "実行中",
            Self::Ko => "실행 중",
            Self::De => "Läuft",
            Self::Fr => "En cours",
            Self::Es => "En ejecución",
            Self::PtBr => "Em execução",
            Self::Ru => "Запущен",
            Self::En => "Running",
        }
    }

    pub fn status_installed(self) -> &'static str {
        match self {
            Self::ZhTw => "已安裝 PhoenixVencord",
            Self::ZhCn => "已安装 PhoenixVencord",
            Self::Ja => "PhoenixVencord 導入済み",
            Self::Ko => "PhoenixVencord 설치됨",
            Self::De => "PhoenixVencord installiert",
            Self::Fr => "PhoenixVencord installé",
            Self::Es => "PhoenixVencord instalado",
            Self::PtBr => "PhoenixVencord instalado",
            Self::Ru => "PhoenixVencord установлен",
            Self::En => "PhoenixVencord installed",
        }
    }

    pub fn status_isolated(self) -> &'static str {
        match self {
            Self::ZhTw => "隔離測試複本",
            Self::ZhCn => "隔离测试副本",
            Self::Ja => "分離テスト用コピー",
            Self::Ko => "격리 테스트 사본",
            Self::De => "Isolierte Testkopie",
            Self::Fr => "Copie de test isolée",
            Self::Es => "Copia de prueba aislada",
            Self::PtBr => "Cópia de teste isolada",
            Self::Ru => "Изолированная копия",
            Self::En => "Isolated test copy",
        }
    }

    pub fn status_not_installed(self) -> &'static str {
        match self {
            Self::ZhTw => "尚未安裝",
            Self::ZhCn => "未安装",
            Self::Ja => "未インストール",
            Self::Ko => "설치되지 않음",
            Self::De => "Nicht installiert",
            Self::Fr => "Non installé",
            Self::Es => "No instalado",
            Self::PtBr => "Não instalado",
            Self::Ru => "Не установлено",
            Self::En => "Not installed",
        }
    }

    pub fn install_btn(self) -> &'static str {
        match self {
            Self::ZhTw => "安裝 PhoenixVencord",
            Self::ZhCn => "安装 PhoenixVencord",
            Self::Ja => "PhoenixVencord をインストール",
            Self::Ko => "PhoenixVencord 설치",
            Self::De => "PhoenixVencord installieren",
            Self::Fr => "Installer PhoenixVencord",
            Self::Es => "Instalar PhoenixVencord",
            Self::PtBr => "Instalar PhoenixVencord",
            Self::Ru => "Установить PhoenixVencord",
            Self::En => "Install PhoenixVencord",
        }
    }

    pub fn repair_btn(self) -> &'static str {
        match self {
            Self::ZhTw => "修復 PhoenixVencord",
            Self::ZhCn => "修复 PhoenixVencord",
            Self::Ja => "PhoenixVencord を修復",
            Self::Ko => "PhoenixVencord 복구",
            Self::De => "PhoenixVencord reparieren",
            Self::Fr => "Réparer PhoenixVencord",
            Self::Es => "Reparar PhoenixVencord",
            Self::PtBr => "Reparar PhoenixVencord",
            Self::Ru => "Восстановить PhoenixVencord",
            Self::En => "Repair PhoenixVencord",
        }
    }

    pub fn uninstall_btn(self) -> &'static str {
        match self {
            Self::ZhTw => "解除安裝",
            Self::ZhCn => "卸载",
            Self::Ja => "アンインストール",
            Self::Ko => "제거",
            Self::De => "Deinstallieren",
            Self::Fr => "Désinstaller",
            Self::Es => "Desinstalar",
            Self::PtBr => "Desinstalar",
            Self::Ru => "Удалить",
            Self::En => "Uninstall",
        }
    }

    pub fn launch_btn(self) -> &'static str {
        match self {
            Self::ZhTw => "啟動",
            Self::ZhCn => "启动",
            Self::Ja => "起動",
            Self::Ko => "실행",
            Self::De => "Starten",
            Self::Fr => "Lancer",
            Self::Es => "Iniciar",
            Self::PtBr => "Iniciar",
            Self::Ru => "Запустить",
            Self::En => "Launch",
        }
    }

    pub fn create_isolated_btn(self) -> &'static str {
        match self {
            Self::ZhTw => "建立隔離版",
            Self::ZhCn => "创建隔离版",
            Self::Ja => "隔離版を作成",
            Self::Ko => "격리 버전 만들기",
            Self::De => "Isolierte Kopie",
            Self::Fr => "Copie isolée",
            Self::Es => "Copia aislada",
            Self::PtBr => "Cópia isolada",
            Self::Ru => "Изолир. копия",
            Self::En => "Create Isolated",
        }
    }

    pub fn stage_isolating(self) -> &'static str {
        match self {
            Self::ZhTw => "正在建立隔離版 Phoenix...",
            Self::ZhCn => "正在创建隔离版 Phoenix...",
            Self::Ja => "隔離版 Phoenix を作成中...",
            Self::Ko => "격리된 Phoenix 생성 중...",
            Self::De => "Isolierte Kopie wird erstellt...",
            Self::Fr => "Création de la copie isolée...",
            Self::Es => "Creando copia aislada...",
            Self::PtBr => "Criando cópia isolada...",
            Self::Ru => "Создание изолированной копии...",
            Self::En => "Creating isolated Phoenix copy...",
        }
    }

    pub fn delete_isolated_btn(self) -> &'static str {
        match self {
            Self::ZhTw => "刪除隔離版",
            Self::ZhCn => "删除隔离版",
            Self::Ja => "隔離版を削除",
            Self::Ko => "격리 버전 삭제",
            Self::De => "Isolierte löschen",
            Self::Fr => "Suppr. isolée",
            Self::Es => "Eliminar aislada",
            Self::PtBr => "Excluir isolada",
            Self::Ru => "Удалить копию",
            Self::En => "Delete Isolated",
        }
    }

    pub fn stage_deleting_isolated(self) -> &'static str {
        match self {
            Self::ZhTw => "正在刪除隔離版...",
            Self::ZhCn => "正在删除隔离版...",
            Self::Ja => "隔離版を削除中...",
            Self::Ko => "격리 버전 삭제 중...",
            Self::De => "Isolierte Kopie wird gelöscht...",
            Self::Fr => "Suppression de la copie isolée...",
            Self::Es => "Eliminando copia aislada...",
            Self::PtBr => "Excluindo cópia isolada...",
            Self::Ru => "Удаление изолированной копии...",
            Self::En => "Deleting isolated copy...",
        }
    }

    pub fn browse_isolated_folder_title(self) -> &'static str {
        match self {
            Self::ZhTw => "請選擇一個空的資料夾來建立隔離版 Phoenix",
            Self::ZhCn => "请选择一个空文件夹来创建隔离版 Phoenix",
            Self::Ja => "隔離版 Phoenix を作成する空のフォルダを選択してください",
            Self::Ko => "격리된 Phoenix를 만들 빈 폴더를 선택하세요",
            Self::De => "Leeren Ordner für isolierte Phoenix-Kopie wählen",
            Self::Fr => "Sélectionnez un dossier vide pour la copie isolée",
            Self::Es => "Seleccione una carpeta vacía para la copia aislada",
            Self::PtBr => "Selecione uma pasta vazia para a cópia isolada",
            Self::Ru => "Выберите пустую папку для изолированной копии",
            Self::En => "Select an empty folder to create the isolated Phoenix copy",
        }
    }

    pub fn err_dir_not_empty_title(self) -> &'static str {
        match self {
            Self::ZhTw => "目標資料夾不是空的",
            Self::ZhCn => "目标文件夹不是空的",
            Self::Ja => "対象フォルダが空ではありません",
            Self::Ko => "대상 폴더가 비어 있지 않습니다",
            Self::De => "Zielordner ist nicht leer",
            Self::Fr => "Le dossier cible n'est pas vide",
            Self::Es => "La carpeta de destino no está vacía",
            Self::PtBr => "A pasta de destino não está vazia",
            Self::Ru => "Целевая папка не пуста",
            Self::En => "Target folder is not empty",
        }
    }

    pub fn err_dir_not_empty_msg(self) -> &'static str {
        match self {
            Self::ZhTw => "建立隔離版必須使用空的資料夾，以免覆蓋或混雜現有檔案。\n請選擇一個空資料夾或新建資料夾後再試。",
            Self::ZhCn => "创建隔离版必须使用空文件夹，以免覆盖或混杂现有文件。\n请选择一个空文件夹或新建文件夹后再试。",
            Self::Ja => "既存ファイルの上書きを防ぐため、隔離版の作成には空のフォルダが必要です。\n空のフォルダまたは新規フォルダを選択してください。",
            Self::Ko => "기존 파일 덮어쓰기를 방지하려면 빈 폴더가 필요합니다.\n빈 폴더를 선택하거나 새 폴더를 만들어 주세요.",
            Self::De => "Für eine isolierte Kopie ist ein leerer Ordner erforderlich.\nBitte wählen Sie einen leeren oder neuen Ordner.",
            Self::Fr => "Un dossier vide est requis pour créer une copie isolée.\nVeuillez sélectionner un dossier vide ou en créer un nouveau.",
            Self::Es => "Se requiere una carpeta vacía para crear una copia aislada.\nSeleccione una carpeta vacía o cree una nueva.",
            Self::PtBr => "É necessária uma pasta vazia para criar uma cópia isolada.\nSelecione uma pasta vazia ou crie uma nova.",
            Self::Ru => "Для создания изолированной копии требуется пустая папка.\nВыберите пустую папку или создайте новую.",
            Self::En => "An empty folder is required to create an isolated copy so existing files are not overwritten.\nPlease select an empty folder or create a new one.",
        }
    }

    pub fn dlg_create_isolated_title(self) -> &'static str {
        match self {
            Self::ZhTw => "建立隔離版 Phoenix",
            Self::ZhCn => "创建隔离版 Phoenix",
            Self::Ja => "隔離版 Phoenix を作成",
            Self::Ko => "격리된 Phoenix 만들기",
            Self::De => "Isolierte Phoenix-Kopie erstellen",
            Self::Fr => "Créer une copie isolée",
            Self::Es => "Crear copia aislada",
            Self::PtBr => "Criar cópia isolada",
            Self::Ru => "Создать изолированную копию",
            Self::En => "Create Isolated Phoenix",
        }
    }

    pub fn dlg_create_isolated_msg(self) -> &'static str {
        match self {
            Self::ZhTw => "將複製一份獨立的 Discord Phoenix 執行環境（不會影響官方 Discord）。\n\n可直接建立在預設隔離資料夾，或自行指定一個空的資料夾。",
            Self::ZhCn => "将复制一份独立的 Discord Phoenix 运行环境（不会影响官方 Discord）。\n\n可直接创建在默认隔离文件夹，或自行指定一个空文件夹。",
            Self::Ja => "公式 Discord に影響しない独立した Phoenix 実行環境を作成します。\n\n既定の隔離フォルダに作成するか、空のフォルダを指定してください。",
            Self::Ko => "공식 Discord에 영향을 주지 않는 독립된 Phoenix 환경을 만듭니다.\n\n기본 격리 폴더에 만들거나 빈 폴더를 직접 선택할 수 있습니다.",
            Self::De => "Erstellt eine unabhängige Phoenix-Kopie (ohne die offizielle Installation zu ändern).\n\nStandardordner verwenden oder einen leeren Ordner wählen.",
            Self::Fr => "Crée une copie indépendante de Phoenix (sans modifier Discord officiel).\n\nUtilisez le dossier par défaut ou choisissez un dossier vide.",
            Self::Es => "Crea una copia independiente de Phoenix (sin modificar Discord oficial).\n\nUse la carpeta predeterminada o elija una carpeta vacía.",
            Self::PtBr => "Cria uma cópia independente do Phoenix (sem alterar o Discord oficial).\n\nUse a pasta padrão ou escolha uma pasta vazia.",
            Self::Ru => "Создаст независимую копию Phoenix (официальный Discord не изменится).\n\nИспользуйте папку по умолчанию или выберите пустую папку.",
            Self::En => "Creates a standalone Phoenix copy without modifying official Discord.\n\nUse the default isolated folder or choose a custom empty folder.",
        }
    }

    pub fn use_default_folder_btn(self) -> &'static str {
        match self {
            Self::ZhTw => "預設位置建立",
            Self::ZhCn => "默认位置创建",
            Self::Ja => "既定の場所に作成",
            Self::Ko => "기본 위치에 만들기",
            Self::De => "Standardordner",
            Self::Fr => "Dossier par défaut",
            Self::Es => "Carpeta predeterminada",
            Self::PtBr => "Pasta padrão",
            Self::Ru => "По умолчанию",
            Self::En => "Use Default Folder",
        }
    }

    pub fn choose_folder_btn(self) -> &'static str {
        match self {
            Self::ZhTw => "選擇資料夾...",
            Self::ZhCn => "选择文件夹...",
            Self::Ja => "フォルダを選択...",
            Self::Ko => "폴더 선택...",
            Self::De => "Ordner wählen...",
            Self::Fr => "Choisir un dossier...",
            Self::Es => "Elegir carpeta...",
            Self::PtBr => "Escolher pasta...",
            Self::Ru => "Выбрать папку...",
            Self::En => "Choose Folder...",
        }
    }

    pub fn dlg_delete_isolated_title(self) -> &'static str {
        match self {
            Self::ZhTw => "確認刪除隔離版？",
            Self::ZhCn => "确认删除隔离版？",
            Self::Ja => "隔離版を削除しますか？",
            Self::Ko => "격리 버전을 삭제할까요?",
            Self::De => "Isolierte Kopie löschen?",
            Self::Fr => "Supprimer la copie isolée ?",
            Self::Es => "¿Eliminar la copia aislada?",
            Self::PtBr => "Excluir cópia isolada?",
            Self::Ru => "Удалить изолированную копию?",
            Self::En => "Delete isolated copy?",
        }
    }

    pub fn dlg_delete_isolated_msg(self) -> &'static str {
        match self {
            Self::ZhTw => "確定要永久刪除此隔離版資料夾嗎？\n官方 Discord 安裝不會受到任何影響。",
            Self::ZhCn => "确定要永久删除此隔离版文件夹吗？\n官方 Discord 安装不会受到任何影响。",
            Self::Ja => "この隔離版フォルダを完全に削除しますか？\n公式の Discord には影響しません。",
            Self::Ko => "이 격리 버전 폴더를 영구적으로 삭제할까요?\n공식 Discord 설치에는 영향을 주지 않습니다.",
            Self::De => "Diesen isolierten Ordner dauerhaft löschen?\nIhre offizielle Discord-Installation bleibt unberührt.",
            Self::Fr => "Supprimer définitivement ce dossier isolé ?\nVotre installation Discord officielle ne sera pas affectée.",
            Self::Es => "¿Eliminar permanentemente esta carpeta aislada?\nSu instalación oficial de Discord no se verá afectada.",
            Self::PtBr => "Excluir permanentemente esta pasta isolada?\nSua instalação oficial do Discord não será afetada.",
            Self::Ru => "Удалить эту изолированную папку безвозвратно?\nОфициальный Discord не пострадает.",
            Self::En => "Permanently delete this isolated copy folder?\nYour official Discord installation will not be affected.",
        }
    }

    pub fn delete_btn(self) -> &'static str {
        match self {
            Self::ZhTw => "確認刪除",
            Self::ZhCn => "确认删除",
            Self::Ja => "削除する",
            Self::Ko => "삭제",
            Self::De => "Löschen",
            Self::Fr => "Supprimer",
            Self::Es => "Eliminar",
            Self::PtBr => "Excluir",
            Self::Ru => "Удалить",
            Self::En => "Delete",
        }
    }

    pub fn tab_installs(self) -> &'static str {
        match self {
            Self::ZhTw => "安裝",
            Self::ZhCn => "安装",
            Self::Ja => "インストール",
            Self::Ko => "설치",
            Self::De => "Installationen",
            Self::Fr => "Installations",
            Self::Es => "Instalaciones",
            Self::PtBr => "Instalações",
            Self::Ru => "Установки",
            Self::En => "Installs",
        }
    }

    pub fn tab_logs(self) -> &'static str {
        match self {
            Self::ZhTw => "日誌",
            Self::ZhCn => "日志",
            Self::Ja => "ログ",
            Self::Ko => "로그",
            Self::De => "Protokolle",
            Self::Fr => "Journaux",
            Self::Es => "Registros",
            Self::PtBr => "Logs",
            Self::Ru => "Журнал",
            Self::En => "Logs",
        }
    }

    pub fn install_folder(self) -> &'static str {
        match self {
            Self::ZhTw => "安裝資料夾",
            Self::ZhCn => "安装文件夹",
            Self::Ja => "インストール先",
            Self::Ko => "설치 폴더",
            Self::De => "Installationsordner",
            Self::Fr => "Dossier d'install.",
            Self::Es => "Carpeta de instal.",
            Self::PtBr => "Pasta de instal.",
            Self::Ru => "Папка установки",
            Self::En => "Install folder",
        }
    }

    pub fn session_logs(self) -> &'static str {
        match self {
            Self::ZhTw => "工作階段日誌",
            Self::ZhCn => "会话日志",
            Self::Ja => "セッションログ",
            Self::Ko => "세션 로그",
            Self::De => "Sitzungsprotokolle",
            Self::Fr => "Journaux de session",
            Self::Es => "Registros de sesión",
            Self::PtBr => "Logs da sessão",
            Self::Ru => "Журнал сеанса",
            Self::En => "Session logs",
        }
    }

    pub fn copy_logs(self) -> &'static str {
        match self {
            Self::ZhTw => "複製日誌",
            Self::ZhCn => "复制日志",
            Self::Ja => "ログをコピー",
            Self::Ko => "로그 복사",
            Self::De => "Protokolle kopieren",
            Self::Fr => "Copier les journaux",
            Self::Es => "Copiar registros",
            Self::PtBr => "Copiar logs",
            Self::Ru => "Копировать журнал",
            Self::En => "Copy logs",
        }
    }

    pub fn show_details(self) -> &'static str {
        match self {
            Self::ZhTw => "顯示詳細資訊",
            Self::ZhCn => "显示详细信息",
            Self::Ja => "詳細を表示",
            Self::Ko => "세부 정보 표시",
            Self::De => "Details anzeigen",
            Self::Fr => "Afficher les détails",
            Self::Es => "Mostrar detalles",
            Self::PtBr => "Mostrar detalhes",
            Self::Ru => "Показать подробности",
            Self::En => "Show details",
        }
    }

    pub fn hide_details(self) -> &'static str {
        match self {
            Self::ZhTw => "隱藏詳細資訊",
            Self::ZhCn => "隐藏详细信息",
            Self::Ja => "詳細を隠す",
            Self::Ko => "세부 정보 숨기기",
            Self::De => "Details ausblenden",
            Self::Fr => "Masquer les détails",
            Self::Es => "Ocultar detalles",
            Self::PtBr => "Ocultar detalhes",
            Self::Ru => "Скрыть подробности",
            Self::En => "Hide details",
        }
    }

    pub fn ok(self) -> &'static str {
        match self {
            Self::ZhTw => "確定",
            Self::ZhCn => "确定",
            Self::Ja => "OK",
            Self::Ko => "확인",
            Self::De => "OK",
            Self::Fr => "OK",
            Self::Es => "Aceptar",
            Self::PtBr => "OK",
            Self::Ru => "ОК",
            Self::En => "OK",
        }
    }

    pub fn cancel(self) -> &'static str {
        match self {
            Self::ZhTw => "取消",
            Self::ZhCn => "取消",
            Self::Ja => "キャンセル",
            Self::Ko => "취소",
            Self::De => "Abbrechen",
            Self::Fr => "Annuler",
            Self::Es => "Cancelar",
            Self::PtBr => "Cancelar",
            Self::Ru => "Отмена",
            Self::En => "Cancel",
        }
    }

    pub fn copy_details(self) -> &'static str {
        match self {
            Self::ZhTw => "複製詳細資訊",
            Self::ZhCn => "复制详细信息",
            Self::Ja => "詳細をコピー",
            Self::Ko => "세부 정보 복사",
            Self::De => "Details kopieren",
            Self::Fr => "Copier les détails",
            Self::Es => "Copiar detalles",
            Self::PtBr => "Copiar detalhes",
            Self::Ru => "Копировать детали",
            Self::En => "Copy details",
        }
    }

    pub fn dlg_close_discord_title(self) -> &'static str {
        match self {
            Self::ZhTw => "Discord 正在執行中",
            Self::ZhCn => "Discord 正在运行",
            Self::Ja => "Discord が実行中です",
            Self::Ko => "Discord가 실행 중입니다",
            Self::De => "Discord wird gerade ausgeführt",
            Self::Fr => "Discord est en cours d'exécution",
            Self::Es => "Discord está en ejecución",
            Self::PtBr => "O Discord está em execução",
            Self::Ru => "Discord сейчас запущен",
            Self::En => "Discord is currently running",
        }
    }

    pub fn dlg_close_discord_install_msg(self) -> &'static str {
        match self {
            Self::ZhTw => "安裝或修復 PhoenixVencord 前必須先關閉 Discord，才能安全更新檔案。\n\n是否立即關閉 Discord 並繼續？",
            Self::ZhCn => "安装或修复 PhoenixVencord 前必须先关闭 Discord，才能安全更新文件。\n\n是否立即关闭 Discord 并继续？",
            Self::Ja => "ファイルを安全に更新するため、PhoenixVencord のインストールまたは修復前に Discord を終了する必要があります。\n\n今すぐ Discord を終了して続行しますか？",
            Self::Ko => "파일을 안전하게 업데이트하려면 PhoenixVencord를 설치하거나 복구하기 전에 Discord를 종료해야 합니다.\n\n지금 Discord를 종료하고 계속할까요?",
            Self::De => "Discord muss vor der Installation oder Reparatur von PhoenixVencord geschlossen werden.\n\nDiscord jetzt schließen und fortfahren?",
            Self::Fr => "Discord doit être fermé avant d'installer ou de réparer PhoenixVencord.\n\nFermer Discord maintenant et continuer ?",
            Self::Es => "Discord debe cerrarse antes de instalar o reparar PhoenixVencord.\n\n¿Cerrar Discord ahora y continuar?",
            Self::PtBr => "O Discord precisa ser fechado antes de instalar ou reparar o PhoenixVencord.\n\nFechar o Discord agora e continuar?",
            Self::Ru => "Перед установкой или восстановлением PhoenixVencord необходимо закрыть Discord.\n\nЗакрыть Discord сейчас и продолжить?",
            Self::En => "Discord must be closed before installing or repairing PhoenixVencord so files can be updated safely.\n\nClose Discord now and continue?",
        }
    }

    pub fn dlg_close_discord_uninstall_msg(self) -> &'static str {
        match self {
            Self::ZhTw => "解除安裝 PhoenixVencord 前必須先關閉 Discord，才能安全還原官方啟動器。\n\n是否立即關閉 Discord 並繼續？",
            Self::ZhCn => "卸载 PhoenixVencord 前必须先关闭 Discord，才能安全还原官方启动器。\n\n是否立即关闭 Discord 并继续？",
            Self::Ja => "公式ランチャーを安全に復元するため、PhoenixVencord のアンインストール前に Discord を終了する必要があります。\n\n今すぐ Discord を終了して続行しますか？",
            Self::Ko => "공식 런처를 안전하게 복원하려면 PhoenixVencord 제거 전에 Discord를 종료해야 합니다.\n\n지금 Discord를 종료하고 계속할까요?",
            Self::De => "Discord muss vor der Deinstallation von PhoenixVencord geschlossen werden.\n\nDiscord jetzt schließen und fortfahren?",
            Self::Fr => "Discord doit être fermé avant de désinstaller PhoenixVencord.\n\nFermer Discord maintenant et continuer ?",
            Self::Es => "Discord debe cerrarse antes de desinstalar PhoenixVencord.\n\n¿Cerrar Discord ahora y continuar?",
            Self::PtBr => "O Discord precisa ser fechado antes de desinstalar o PhoenixVencord.\n\nFechar o Discord agora e continuar?",
            Self::Ru => "Перед удалением PhoenixVencord необходимо закрыть Discord.\n\nЗакрыть Discord сейчас и продолжить?",
            Self::En => "Discord must be closed before uninstalling PhoenixVencord so the official launcher can be restored safely.\n\nClose Discord now and continue?",
        }
    }

    pub fn close_discord_continue_btn(self) -> &'static str {
        match self {
            Self::ZhTw => "關閉 Discord 並繼續",
            Self::ZhCn => "关闭 Discord 并继续",
            Self::Ja => "Discord を閉じて続行",
            Self::Ko => "Discord 닫고 계속",
            Self::De => "Discord schließen & weiter",
            Self::Fr => "Fermer Discord & continuer",
            Self::Es => "Cerrar Discord y continuar",
            Self::PtBr => "Fechar Discord e continuar",
            Self::Ru => "Закрыть Discord и продолжить",
            Self::En => "Close Discord & Continue",
        }
    }

    pub fn dlg_restore_title(self) -> &'static str {
        match self {
            Self::ZhTw => "是否恢復為原版 Discord（非鳳凰版）？",
            Self::ZhCn => "是否恢复为原版 Discord（非凤凰版）？",
            Self::Ja => "通常の Discord（非 Phoenix 版）に戻しますか？",
            Self::Ko => "일반 Discord(비 Phoenix 버전)로 복원할까요?",
            Self::De => "Originales Discord (Nicht-Phoenix) wiederherstellen?",
            Self::Fr => "Restaurer Discord standard (non-Phoenix) ?",
            Self::Es => "¿Restaurar Discord original (no Phoenix)?",
            Self::PtBr => "Restaurar o Discord original (não-Phoenix)?",
            Self::Ru => "Восстановить обычный Discord (не Phoenix)?",
            Self::En => "Restore original Discord (non-Phoenix)?",
        }
    }

    pub fn dlg_restore_msg(self) -> &'static str {
        match self {
            Self::ZhTw => "是否同時將 Discord 切換回標準非鳳凰版（launcher_settings.toml），還是保留 Discord Phoenix 版？",
            Self::ZhCn => "是否同时将 Discord 切换回标准非凤凰版（launcher_settings.toml），还是保留 Discord Phoenix 版？",
            Self::Ja => "Discord を標準の非 Phoenix 版（launcher_settings.toml）に戻しますか、それとも Phoenix 版のままにしますか？",
            Self::Ko => "Discord를 일반 비 Phoenix 버전(launcher_settings.toml)으로 되돌릴까요, 아니면 Phoenix 버전을 유지할까요?",
            Self::De => "Möchten Sie Discord wieder auf die Standardversion (launcher_settings.toml) umstellen oder Discord Phoenix behalten?",
            Self::Fr => "Voulez-vous revenir à Discord standard (launcher_settings.toml) ou conserver Discord Phoenix ?",
            Self::Es => "¿Deseas volver a Discord estándar (launcher_settings.toml) o mantener Discord Phoenix?",
            Self::PtBr => "Deseja voltar ao Discord padrão (launcher_settings.toml) ou manter o Discord Phoenix?",
            Self::Ru => "Переключить Discord обратно на стандартную версию (launcher_settings.toml) или оставить Discord Phoenix?",
            Self::En => "Do you also want to switch Discord back to the standard non-Phoenix version (launcher_settings.toml), or keep Discord Phoenix?",
        }
    }

    pub fn restore_non_phoenix_btn(self) -> &'static str {
        match self {
            Self::ZhTw => "恢復非鳳凰版",
            Self::ZhCn => "恢复非凤凰版",
            Self::Ja => "通常版に戻す",
            Self::Ko => "일반판으로 복원",
            Self::De => "Nicht-Phoenix wiederherstellen",
            Self::Fr => "Restaurer standard",
            Self::Es => "Restaurar no-Phoenix",
            Self::PtBr => "Restaurar padrão",
            Self::Ru => "Вернуть обычный",
            Self::En => "Restore Non-Phoenix",
        }
    }

    pub fn keep_phoenix_btn(self) -> &'static str {
        match self {
            Self::ZhTw => "保留鳳凰版",
            Self::ZhCn => "保留凤凰版",
            Self::Ja => "Phoenix 版を維持",
            Self::Ko => "Phoenix 유지",
            Self::De => "Phoenix behalten",
            Self::Fr => "Garder Phoenix",
            Self::Es => "Mantener Phoenix",
            Self::PtBr => "Manter Phoenix",
            Self::Ru => "Оставить Phoenix",
            Self::En => "Keep Phoenix",
        }
    }

    pub fn stage_repairing(self) -> &'static str {
        match self {
            Self::ZhTw => "正在修復 PhoenixVencord",
            Self::ZhCn => "正在修复 PhoenixVencord",
            Self::Ja => "PhoenixVencord を修復中",
            Self::Ko => "PhoenixVencord 복구 중",
            Self::De => "PhoenixVencord wird repariert",
            Self::Fr => "Réparation de PhoenixVencord",
            Self::Es => "Reparando PhoenixVencord",
            Self::PtBr => "Reparando PhoenixVencord",
            Self::Ru => "Восстановление PhoenixVencord",
            Self::En => "Repairing PhoenixVencord",
        }
    }

    pub fn stage_installing(self) -> &'static str {
        match self {
            Self::ZhTw => "正在安裝 PhoenixVencord",
            Self::ZhCn => "正在安装 PhoenixVencord",
            Self::Ja => "PhoenixVencord をインストール中",
            Self::Ko => "PhoenixVencord 설치 중",
            Self::De => "PhoenixVencord wird installiert",
            Self::Fr => "Installation de PhoenixVencord",
            Self::Es => "Instalando PhoenixVencord",
            Self::PtBr => "Instalando PhoenixVencord",
            Self::Ru => "Установка PhoenixVencord",
            Self::En => "Installing PhoenixVencord",
        }
    }

    pub fn stage_uninstalling(self) -> &'static str {
        match self {
            Self::ZhTw => "正在解除安裝 PhoenixVencord",
            Self::ZhCn => "正在卸载 PhoenixVencord",
            Self::Ja => "PhoenixVencord をアンインストール中",
            Self::Ko => "PhoenixVencord 제거 중",
            Self::De => "PhoenixVencord wird deinstalliert",
            Self::Fr => "Désinstallation de PhoenixVencord",
            Self::Es => "Desinstalando PhoenixVencord",
            Self::PtBr => "Desinstalando PhoenixVencord",
            Self::Ru => "Удаление PhoenixVencord",
            Self::En => "Uninstalling PhoenixVencord",
        }
    }

    pub fn success_title(self) -> &'static str {
        match self {
            Self::ZhTw => "完成",
            Self::ZhCn => "完成",
            Self::Ja => "完了",
            Self::Ko => "완료",
            Self::De => "Erfolgreich",
            Self::Fr => "Succès",
            Self::Es => "Completado",
            Self::PtBr => "Concluído",
            Self::Ru => "Готово",
            Self::En => "Success",
        }
    }

    pub fn failed_suffix(self, stage: &str) -> String {
        match self {
            Self::ZhTw => format!("{stage} 失敗"),
            Self::ZhCn => format!("{stage} 失败"),
            Self::Ja => format!("{stage} に失敗しました"),
            Self::Ko => format!("{stage} 실패"),
            Self::De => format!("{stage} fehlgeschlagen"),
            Self::Fr => format!("Échec : {stage}"),
            Self::Es => format!("Error en: {stage}"),
            Self::PtBr => format!("Falha: {stage}"),
            Self::Ru => format!("Ошибка: {stage}"),
            Self::En => format!("{stage} failed"),
        }
    }

    pub fn check_error_details(self) -> &'static str {
        match self {
            Self::ZhTw => "請查看下方的錯誤詳細資訊。",
            Self::ZhCn => "请查看下方的错误详细信息。",
            Self::Ja => "下のエラー詳細を確認してください。",
            Self::Ko => "아래의 오류 세부 정보를 확인하세요.",
            Self::De => "Prüfen Sie die Fehlerdetails unten.",
            Self::Fr => "Vérifiez les détails de l'erreur ci-dessous.",
            Self::Es => "Revisa los detalles del error abajo.",
            Self::PtBr => "Verifique os detalhes do erro abaixo.",
            Self::Ru => "Проверьте подробности ошибки ниже.",
            Self::En => "Check the error information below.",
        }
    }

    pub fn toast_refreshed(self) -> &'static str {
        match self {
            Self::ZhTw => "已重新整理 Discord 安裝列表",
            Self::ZhCn => "已刷新 Discord 安装列表",
            Self::Ja => "Discord インストール一覧を更新しました",
            Self::Ko => "Discord 설치 목록을 새로고침했습니다",
            Self::De => "Discord-Installationen aktualisiert",
            Self::Fr => "Installations Discord actualisées",
            Self::Es => "Instalaciones de Discord actualizadas",
            Self::PtBr => "Instalações do Discord atualizadas",
            Self::Ru => "Список установок Discord обновлён",
            Self::En => "Refreshed Discord installs",
        }
    }

    pub fn toast_logs_copied(self) -> &'static str {
        match self {
            Self::ZhTw => "已複製日誌至剪貼簿",
            Self::ZhCn => "已复制日志到剪贴板",
            Self::Ja => "ログをクリップボードにコピーしました",
            Self::Ko => "로그를 클립보드에 복사했습니다",
            Self::De => "Protokolle in die Zwischenablage kopiert",
            Self::Fr => "Journaux copiés dans le presse-papiers",
            Self::Es => "Registros copiados al portapapeles",
            Self::PtBr => "Logs copiados para a área de transferência",
            Self::Ru => "Журнал скопирован в буфер обмена",
            Self::En => "Logs copied to clipboard",
        }
    }

    pub fn toast_copied_clipboard(self) -> &'static str {
        match self {
            Self::ZhTw => "已複製至剪貼簿",
            Self::ZhCn => "已复制到剪贴板",
            Self::Ja => "クリップボードにコピーしました",
            Self::Ko => "클립보드에 복사했습니다",
            Self::De => "In die Zwischenablage kopiert",
            Self::Fr => "Copié dans le presse-papiers",
            Self::Es => "Copiado al portapapeles",
            Self::PtBr => "Copiado para a área de transferência",
            Self::Ru => "Скопировано в буфер обмена",
            Self::En => "Copied to clipboard",
        }
    }

    pub fn toast_no_install_folder(self) -> &'static str {
        match self {
            Self::ZhTw => "尚未建立安裝資料夾",
            Self::ZhCn => "尚未创建安装文件夹",
            Self::Ja => "インストールフォルダがまだありません",
            Self::Ko => "설치 폴더가 아직 없습니다",
            Self::De => "Installationsordner existiert noch nicht",
            Self::Fr => "Le dossier d'installation n'existe pas encore",
            Self::Es => "La carpeta de instalación aún no existe",
            Self::PtBr => "A pasta de instalação ainda não existe",
            Self::Ru => "Папка установки ещё не создана",
            Self::En => "Install folder does not exist yet",
        }
    }

    pub fn toast_added_custom(self) -> &'static str {
        match self {
            Self::ZhTw => "已新增自訂 Discord Phoenix 路徑",
            Self::ZhCn => "已添加自定义 Discord Phoenix 路径",
            Self::Ja => "カスタム Discord Phoenix パスを追加しました",
            Self::Ko => "사용자 지정 Discord Phoenix 설치를 추가했습니다",
            Self::De => "Benutzerdefinierte Discord Phoenix-Installation hinzugefügt",
            Self::Fr => "Installation Discord Phoenix personnalisée ajoutée",
            Self::Es => "Instalación personalizada de Discord Phoenix añadida",
            Self::PtBr => "Instalação personalizada do Discord Phoenix adicionada",
            Self::Ru => "Добавлена пользовательская установка Discord Phoenix",
            Self::En => "Added custom Discord Phoenix install",
        }
    }

    pub fn err_no_install_title(self) -> &'static str {
        match self {
            Self::ZhTw => "未選擇 Discord 安裝",
            Self::ZhCn => "未选择 Discord 安装",
            Self::Ja => "Discord が選択されていません",
            Self::Ko => "선택된 Discord 설치 없음",
            Self::De => "Keine Discord-Installation ausgewählt",
            Self::Fr => "Aucune installation Discord sélectionnée",
            Self::Es => "Ninguna instalación de Discord seleccionada",
            Self::PtBr => "Nenhuma instalação do Discord selecionada",
            Self::Ru => "Установка Discord не выбрана",
            Self::En => "No Discord install selected",
        }
    }

    pub fn err_no_install_msg(self) -> &'static str {
        match self {
            Self::ZhTw => "請先選擇或新增一個 Discord Phoenix 安裝路徑。",
            Self::ZhCn => "请先选择或添加一个 Discord Phoenix 安装路径。",
            Self::Ja => "先に Discord Phoenix のインストールを選択または追加してください。",
            Self::Ko => "먼저 Discord Phoenix 설치를 선택하거나 추가하세요.",
            Self::De => "Wählen Sie zuerst eine Discord Phoenix-Installation aus oder fügen Sie eine hinzu.",
            Self::Fr => "Sélectionnez ou ajoutez d'abord une installation Discord Phoenix.",
            Self::Es => "Selecciona o añade primero una instalación de Discord Phoenix.",
            Self::PtBr => "Selecione ou adicione uma instalação do Discord Phoenix primeiro.",
            Self::Ru => "Сначала выберите или добавьте установку Discord Phoenix.",
            Self::En => "Select or add a Discord Phoenix installation first.",
        }
    }

    pub fn err_invalid_loc_title(self) -> &'static str {
        match self {
            Self::ZhTw => "無效的 Discord 路徑",
            Self::ZhCn => "无效的 Discord 路径",
            Self::Ja => "無効な Discord パス",
            Self::Ko => "잘못된 Discord 위치",
            Self::De => "Ungültiger Discord-Pfad",
            Self::Fr => "Emplacement Discord invalide",
            Self::Es => "Ubicación de Discord no válida",
            Self::PtBr => "Local do Discord inválido",
            Self::Ru => "Неверный путь к Discord",
            Self::En => "Invalid Discord location",
        }
    }

    pub fn err_launch_title(self) -> &'static str {
        match self {
            Self::ZhTw => "無法啟動 PhoenixVencord",
            Self::ZhCn => "无法启动 PhoenixVencord",
            Self::Ja => "PhoenixVencord を起動できませんでした",
            Self::Ko => "PhoenixVencord를 실행할 수 없습니다",
            Self::De => "PhoenixVencord konnte nicht gestartet werden",
            Self::Fr => "Impossible de lancer PhoenixVencord",
            Self::Es => "No se pudo iniciar PhoenixVencord",
            Self::PtBr => "Falha ao iniciar o PhoenixVencord",
            Self::Ru => "Не удалось запустить PhoenixVencord",
            Self::En => "Failed to launch PhoenixVencord",
        }
    }

    pub fn err_launch_msg(self) -> &'static str {
        match self {
            Self::ZhTw => "請手動啟動 Discord。",
            Self::ZhCn => "请手动启动 Discord。",
            Self::Ja => "手動で Discord を起動してください。",
            Self::Ko => "Discord를 수동으로 실행해 주세요.",
            Self::De => "Bitte starten Sie Discord manuell.",
            Self::Fr => "Veuillez démarrer Discord manuellement.",
            Self::Es => "Por favor, inicia Discord manualmente.",
            Self::PtBr => "Inicie o Discord manualmente.",
            Self::Ru => "Пожалуйста, запустите Discord вручную.",
            Self::En => "Please start Discord manually.",
        }
    }

    pub fn err_close_discord_title(self) -> &'static str {
        match self {
            Self::ZhTw => "無法關閉 Discord",
            Self::ZhCn => "无法关闭 Discord",
            Self::Ja => "Discord を終了できませんでした",
            Self::Ko => "Discord를 종료할 수 없습니다",
            Self::De => "Discord konnte nicht geschlossen werden",
            Self::Fr => "Impossible de fermer Discord",
            Self::Es => "No se pudo cerrar Discord",
            Self::PtBr => "Não foi possível fechar o Discord",
            Self::Ru => "Не удалось закрыть Discord",
            Self::En => "Failed to close Discord",
        }
    }

    pub fn err_close_discord_msg(self) -> &'static str {
        match self {
            Self::ZhTw => "請手動關閉 Discord 後再試一次。",
            Self::ZhCn => "请手动关闭 Discord 后再试一次。",
            Self::Ja => "手動で Discord を終了してからやり直してください。",
            Self::Ko => "Discord를 수동으로 종료한 뒤 다시 시도하세요.",
            Self::De => "Bitte schließen Sie Discord manuell und versuchen Sie es erneut.",
            Self::Fr => "Veuillez fermer Discord manuellement et réessayer.",
            Self::Es => "Cierra Discord manualmente e inténtalo de nuevo.",
            Self::PtBr => "Feche o Discord manualmente e tente novamente.",
            Self::Ru => "Закройте Discord вручную и повторите попытку.",
            Self::En => "Please close Discord manually and try again.",
        }
    }
}
