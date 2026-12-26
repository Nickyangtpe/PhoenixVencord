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

    #[allow(dead_code)]
    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&l| l == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }

    #[allow(dead_code)]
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

    #[allow(dead_code)]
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

    pub fn status_update_available(self) -> &'static str {
        match self {
            Self::ZhTw => "有可用更新",
            Self::ZhCn => "有可用更新",
            Self::Ja => "更新あり",
            Self::Ko => "업데이트 가능",
            Self::De => "Update verfügbar",
            Self::Fr => "Mise à jour dispo",
            Self::Es => "Actualización disponible",
            Self::PtBr => "Atualização disponível",
            Self::Ru => "Доступно обновление",
            Self::En => "Update available",
        }
    }

    pub fn status_downgrade_available(self) -> &'static str {
        match self {
            Self::ZhTw => "版本較舊（降級）",
            Self::ZhCn => "版本较旧（降级）",
            Self::Ja => "古いバージョン（ダウングレード）",
            Self::Ko => "이전 버전(다운그레이드)",
            Self::De => "Ältere Version (Downgrade)",
            Self::Fr => "Version antérieure (rétrograder)",
            Self::Es => "Versión anterior (degradar)",
            Self::PtBr => "Versão anterior (downgrade)",
            Self::Ru => "Старая версия (откат)",
            Self::En => "Older version (Downgrade)",
        }
    }

    pub fn status_needs_repair(self) -> &'static str {
        match self {
            Self::ZhTw => "需要修復",
            Self::ZhCn => "需要修复",
            Self::Ja => "修復が必要",
            Self::Ko => "복구 필요",
            Self::De => "Reparatur erforderlich",
            Self::Fr => "Réparation requise",
            Self::Es => "Requiere reparación",
            Self::PtBr => "Requer reparo",
            Self::Ru => "Требуется восстановление",
            Self::En => "Needs repair",
        }
    }

    pub fn status_up_to_date(self) -> &'static str {
        match self {
            Self::ZhTw => "已安裝 (最新版)",
            Self::ZhCn => "已安装 (最新版)",
            Self::Ja => "導入済み (最新)",
            Self::Ko => "설치됨 (최신)",
            Self::De => "Installiert (Aktuell)",
            Self::Fr => "Installé (À jour)",
            Self::Es => "Instalado (Al día)",
            Self::PtBr => "Instalado (Atualizado)",
            Self::Ru => "Установлено (Актуально)",
            Self::En => "Installed (Up to date)",
        }
    }

    pub fn update_btn(self) -> &'static str {
        match self {
            Self::ZhTw => "更新",
            Self::ZhCn => "更新",
            Self::Ja => "更新",
            Self::Ko => "업데이트",
            Self::De => "Aktualisieren",
            Self::Fr => "Mettre à jour",
            Self::Es => "Actualizar",
            Self::PtBr => "Atualizar",
            Self::Ru => "Обновить",
            Self::En => "Update",
        }
    }

    pub fn downgrade_btn(self) -> &'static str {
        match self {
            Self::ZhTw => "降級",
            Self::ZhCn => "降级",
            Self::Ja => "ダウングレード",
            Self::Ko => "다운그레이드",
            Self::De => "Downgrade",
            Self::Fr => "Rétrograder",
            Self::Es => "Degradar",
            Self::PtBr => "Downgrade",
            Self::Ru => "Откатить",
            Self::En => "Downgrade",
        }
    }

    pub fn repair_short_btn(self) -> &'static str {
        match self {
            Self::ZhTw => "修復",
            Self::ZhCn => "修复",
            Self::Ja => "修復",
            Self::Ko => "복구",
            Self::De => "Reparieren",
            Self::Fr => "Réparer",
            Self::Es => "Reparar",
            Self::PtBr => "Reparar",
            Self::Ru => "Восстановить",
            Self::En => "Repair",
        }
    }

    pub fn stage_updating(self) -> &'static str {
        match self {
            Self::ZhTw => "正在更新 PhoenixVencord...",
            Self::ZhCn => "正在更新 PhoenixVencord...",
            Self::Ja => "PhoenixVencord を更新中...",
            Self::Ko => "PhoenixVencord 업데이트 중...",
            Self::De => "PhoenixVencord wird aktualisiert...",
            Self::Fr => "Mise à jour de PhoenixVencord...",
            Self::Es => "Actualizando PhoenixVencord...",
            Self::PtBr => "Atualizando PhoenixVencord...",
            Self::Ru => "Обновление PhoenixVencord...",
            Self::En => "Updating PhoenixVencord...",
        }
    }

    pub fn stage_downgrading(self) -> &'static str {
        match self {
            Self::ZhTw => "正在降級 PhoenixVencord...",
            Self::ZhCn => "正在降级 PhoenixVencord...",
            Self::Ja => "PhoenixVencord をダウングレード中...",
            Self::Ko => "PhoenixVencord 다운그레이드 중...",
            Self::De => "PhoenixVencord wird zurückgestuft...",
            Self::Fr => "Rétrogradation de PhoenixVencord...",
            Self::Es => "Degradando PhoenixVencord...",
            Self::PtBr => "Fazendo downgrade do PhoenixVencord...",
            Self::Ru => "Откат PhoenixVencord...",
            Self::En => "Downgrading PhoenixVencord...",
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

    #[allow(dead_code)]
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


    // --- Toasts, errors, status/completion messages, logs, and picker strings ---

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

    pub fn err_env_title(self) -> &'static str {
        match self {
            Self::ZhTw => "環境錯誤",
            Self::ZhCn => "环境错误",
            Self::Ja => "環境エラー",
            Self::Ko => "환경 오류",
            Self::De => "Umgebungsfehler",
            Self::Fr => "Erreur d'environnement",
            Self::Es => "Error de entorno",
            Self::PtBr => "Erro de ambiente",
            Self::Ru => "Ошибка среды",
            Self::En => "Environment error",
        }
    }

    pub fn err_localappdata_missing(self) -> &'static str {
        match self {
            Self::ZhTw => "未設定 LOCALAPPDATA 環境變數。",
            Self::ZhCn => "未设置 LOCALAPPDATA 环境变量。",
            Self::Ja => "LOCALAPPDATA 環境変数が設定されていません。",
            Self::Ko => "LOCALAPPDATA 환경 변수가 설정되어 있지 않습니다.",
            Self::De => "LOCALAPPDATA ist nicht gesetzt.",
            Self::Fr => "LOCALAPPDATA n'est pas défini.",
            Self::Es => "LOCALAPPDATA no está definido.",
            Self::PtBr => "LOCALAPPDATA não está definido.",
            Self::Ru => "Переменная LOCALAPPDATA не задана.",
            Self::En => "LOCALAPPDATA is not set.",
        }
    }

    pub fn err_invalid_loc_msg(self) -> &'static str {
        match self {
            Self::ZhTw => "請選擇 %LOCALAPPDATA%\\Discord\\phoenix-*\\Discord.exe 或 PhoenixVencord\\local\\ 隔離複本。",
            Self::ZhCn => "请选择 %LOCALAPPDATA%\\Discord\\phoenix-*\\Discord.exe 或 PhoenixVencord\\local\\ 隔离副本。",
            Self::Ja => "%LOCALAPPDATA%\\Discord\\phoenix-*\\Discord.exe または PhoenixVencord\\local\\ の分離コピーを選択してください。",
            Self::Ko => "%LOCALAPPDATA%\\Discord\\phoenix-*\\Discord.exe 또는 PhoenixVencord\\local\\ 격리 사본을 선택하세요.",
            Self::De => "Wählen Sie %LOCALAPPDATA%\\Discord\\phoenix-*\\Discord.exe oder eine isolierte Kopie.",
            Self::Fr => "Sélectionnez %LOCALAPPDATA%\\Discord\\phoenix-*\\Discord.exe ou une copie isolée.",
            Self::Es => "Selecciona %LOCALAPPDATA%\\Discord\\phoenix-*\\Discord.exe o una copia aislada.",
            Self::PtBr => "Selecione %LOCALAPPDATA%\\Discord\\phoenix-*\\Discord.exe ou uma cópia isolada.",
            Self::Ru => "Выберите %LOCALAPPDATA%\\Discord\\phoenix-*\\Discord.exe или изолированную копию.",
            Self::En => "Select %LOCALAPPDATA%\\Discord\\phoenix-*\\Discord.exe or a PhoenixVencord\\local\\ copy.",
        }
    }

    pub fn status_msg_installing(self) -> &'static str {
        match self {
            Self::ZhTw => "正在安裝 PhoenixVencord 檔案...",
            Self::ZhCn => "正在安装 PhoenixVencord 文件...",
            Self::Ja => "PhoenixVencord ファイルをインストール中...",
            Self::Ko => "PhoenixVencord 파일 설치 중...",
            Self::De => "PhoenixVencord-Dateien werden installiert...",
            Self::Fr => "Installation des fichiers PhoenixVencord...",
            Self::Es => "Instalando archivos de PhoenixVencord...",
            Self::PtBr => "Instalando arquivos do PhoenixVencord...",
            Self::Ru => "Установка файлов PhoenixVencord...",
            Self::En => "Installing PhoenixVencord files...",
        }
    }

    pub fn status_msg_updating(self) -> &'static str {
        match self {
            Self::ZhTw => "正在更新 PhoenixVencord 檔案（保留 config.toml）...",
            Self::ZhCn => "正在更新 PhoenixVencord 文件（保留 config.toml）...",
            Self::Ja => "PhoenixVencord ファイルを更新中（config.toml は保持）...",
            Self::Ko => "PhoenixVencord 파일 업데이트 중(config.toml 유지)...",
            Self::De => "PhoenixVencord-Dateien werden aktualisiert (config.toml bleibt erhalten)...",
            Self::Fr => "Mise à jour des fichiers PhoenixVencord (config.toml conservé)...",
            Self::Es => "Actualizando archivos de PhoenixVencord (config.toml conservado)...",
            Self::PtBr => "Atualizando arquivos do PhoenixVencord (config.toml preservado)...",
            Self::Ru => "Обновление файлов PhoenixVencord (config.toml сохранён)...",
            Self::En => "Updating PhoenixVencord files (preserving config.toml)...",
        }
    }

    pub fn status_msg_downgrading(self) -> &'static str {
        match self {
            Self::ZhTw => "正在降級 PhoenixVencord 檔案（保留 config.toml）...",
            Self::ZhCn => "正在降级 PhoenixVencord 文件（保留 config.toml）...",
            Self::Ja => "PhoenixVencord ファイルをダウングレード中（config.toml は保持）...",
            Self::Ko => "PhoenixVencord 파일 다운그레이드 중(config.toml 유지)...",
            Self::De => "PhoenixVencord-Dateien werden zurückgestuft (config.toml bleibt erhalten)...",
            Self::Fr => "Rétrogradation des fichiers PhoenixVencord (config.toml conservé)...",
            Self::Es => "Degradando archivos de PhoenixVencord (config.toml conservado)...",
            Self::PtBr => "Fazendo downgrade dos arquivos do PhoenixVencord (config.toml preservado)...",
            Self::Ru => "Откат файлов PhoenixVencord (config.toml сохранён)...",
            Self::En => "Downgrading PhoenixVencord files (preserving config.toml)...",
        }
    }

    pub fn status_msg_repairing(self) -> &'static str {
        match self {
            Self::ZhTw => "正在修復 PhoenixVencord 檔案與自動注入模組...",
            Self::ZhCn => "正在修复 PhoenixVencord 文件与自动注入模块...",
            Self::Ja => "PhoenixVencord ファイルと自動注入モジュールを修復中...",
            Self::Ko => "PhoenixVencord 파일 및 자동 주입 모듈 복구 중...",
            Self::De => "PhoenixVencord-Dateien und Auto-Inject-Shim werden repariert...",
            Self::Fr => "Réparation des fichiers PhoenixVencord et du shim d'injection...",
            Self::Es => "Reparando archivos de PhoenixVencord y el shim de auto-inyección...",
            Self::PtBr => "Reparando arquivos do PhoenixVencord e o shim de auto-injeção...",
            Self::Ru => "Восстановление файлов PhoenixVencord и модуля авто-инъекции...",
            Self::En => "Repairing PhoenixVencord files & auto-inject shim...",
        }
    }

    pub fn status_msg_updating_iso(self) -> &'static str {
        match self {
            Self::ZhTw => "正在更新隔離版 PhoenixVencord 套件...",
            Self::ZhCn => "正在更新隔离版 PhoenixVencord 套件...",
            Self::Ja => "隔離版 PhoenixVencord バンドルを更新中...",
            Self::Ko => "격리된 PhoenixVencord 번들 업데이트 중...",
            Self::De => "Isoliertes PhoenixVencord-Paket wird aktualisiert...",
            Self::Fr => "Mise à jour du pack PhoenixVencord isolé...",
            Self::Es => "Actualizando paquete PhoenixVencord aislado...",
            Self::PtBr => "Atualizando pacote PhoenixVencord isolado...",
            Self::Ru => "Обновление изолированного пакета PhoenixVencord...",
            Self::En => "Updating isolated PhoenixVencord bundle...",
        }
    }

    pub fn status_msg_repairing_iso(self) -> &'static str {
        match self {
            Self::ZhTw => "正在修復隔離版 PhoenixVencord 套件...",
            Self::ZhCn => "正在修复隔离版 PhoenixVencord 套件...",
            Self::Ja => "隔離版 PhoenixVencord バンドルを修復中...",
            Self::Ko => "격리된 PhoenixVencord 번들 복구 중...",
            Self::De => "Isoliertes PhoenixVencord-Paket wird repariert...",
            Self::Fr => "Réparation du pack PhoenixVencord isolé...",
            Self::Es => "Reparando paquete PhoenixVencord aislado...",
            Self::PtBr => "Reparando pacote PhoenixVencord isolado...",
            Self::Ru => "Восстановление изолированного пакета PhoenixVencord...",
            Self::En => "Repairing isolated PhoenixVencord bundle...",
        }
    }

    pub fn done_bundle_msg(
        self,
        action: &str,
        count: usize,
        dest: &str,
        version_suffix: &str,
        auto_note: &str,
    ) -> String {
        match self {
            Self::ZhTw => format!(
                "已{action} {count} 個檔案至 {dest}{version_suffix}。{auto_note}\n在 Discord 中按 Ctrl+Shift+V 可開啟 PhoenixVencord 設定。"
            ),
            Self::ZhCn => format!(
                "已{action} {count} 个文件至 {dest}{version_suffix}。{auto_note}\n在 Discord 中按 Ctrl+Shift+V 可打开 PhoenixVencord 设置。"
            ),
            Self::Ja => format!(
                "{dest}{version_suffix} に {count} 個のファイルを{action}しました。{auto_note}\nDiscord 内で Ctrl+Shift+V を押すと PhoenixVencord 設定が開きます。"
            ),
            Self::Ko => format!(
                "{dest}{version_suffix}에 {count}개 파일을 {action}했습니다.{auto_note}\nDiscord에서 Ctrl+Shift+V를 눌러 PhoenixVencord 설정을 여세요."
            ),
            Self::De => format!(
                "{count} Dateien in {dest}{version_suffix} {action}.{auto_note}\nDrücken Sie in Discord Strg+Umschalt+V für PhoenixVencord-Einstellungen."
            ),
            Self::Fr => format!(
                "{count} fichiers {action} dans {dest}{version_suffix}.{auto_note}\nDans Discord, appuyez sur Ctrl+Maj+V pour ouvrir les paramètres PhoenixVencord."
            ),
            Self::Es => format!(
                "{count} archivos {action} en {dest}{version_suffix}.{auto_note}\nEn Discord, pulsa Ctrl+Mayús+V para abrir la configuración de PhoenixVencord."
            ),
            Self::PtBr => format!(
                "{count} arquivos {action} em {dest}{version_suffix}.{auto_note}\nNo Discord, pressione Ctrl+Shift+V para abrir as configurações do PhoenixVencord."
            ),
            Self::Ru => format!(
                "{action} {count} файлов в {dest}{version_suffix}.{auto_note}\nВ Discord нажмите Ctrl+Shift+V для открытия настроек PhoenixVencord."
            ),
            Self::En => format!(
                "{action} {count} files in {dest}{version_suffix}.{auto_note}\nIn Discord, press Ctrl+Shift+V for PhoenixVencord settings."
            ),
        }
    }

    pub fn action_verb_installed(self) -> &'static str {
        match self {
            Self::ZhTw => "安裝",
            Self::ZhCn => "安装",
            Self::Ja => "インストール",
            Self::Ko => "설치",
            Self::De => "installiert",
            Self::Fr => "installés",
            Self::Es => "instalados",
            Self::PtBr => "instalados",
            Self::Ru => "Установлено",
            Self::En => "Installed",
        }
    }

    pub fn action_verb_updated(self) -> &'static str {
        match self {
            Self::ZhTw => "更新",
            Self::ZhCn => "更新",
            Self::Ja => "更新",
            Self::Ko => "업데이트",
            Self::De => "aktualisiert",
            Self::Fr => "mis à jour",
            Self::Es => "actualizados",
            Self::PtBr => "atualizados",
            Self::Ru => "Обновлено",
            Self::En => "Updated",
        }
    }

    pub fn action_verb_downgraded(self) -> &'static str {
        match self {
            Self::ZhTw => "降級",
            Self::ZhCn => "降级",
            Self::Ja => "ダウングレード",
            Self::Ko => "다운그레이드",
            Self::De => "zurückgestuft",
            Self::Fr => "rétrogradé",
            Self::Es => "degradados",
            Self::PtBr => "rebaixados",
            Self::Ru => "Откат",
            Self::En => "Downgraded",
        }
    }

    pub fn action_verb_repaired(self) -> &'static str {
        match self {
            Self::ZhTw => "修復",
            Self::ZhCn => "修复",
            Self::Ja => "修復",
            Self::Ko => "복구",
            Self::De => "repariert",
            Self::Fr => "réparés",
            Self::Es => "reparados",
            Self::PtBr => "reparados",
            Self::Ru => "Восстановлено",
            Self::En => "Repaired",
        }
    }

    pub fn done_uninstall_msg(self, count: usize, restored_note: &str) -> String {
        match self {
            Self::ZhTw => format!(
                "已移除 {count} 個 PhoenixVencord 檔案。\n已保留或還原官方 Discord.exe 與 config.toml。{restored_note}"
            ),
            Self::ZhCn => format!(
                "已移除 {count} 个 PhoenixVencord 文件。\n已保留或还原官方 Discord.exe 与 config.toml。{restored_note}"
            ),
            Self::Ja => format!(
                "{count} 個の PhoenixVencord ファイルを削除しました。\n公式 Discord.exe と config.toml は保持・復元されました。{restored_note}"
            ),
            Self::Ko => format!(
                "PhoenixVencord 파일 {count}개를 제거했습니다.\n공식 Discord.exe와 config.toml은 유지/복원되었습니다.{restored_note}"
            ),
            Self::De => format!(
                "{count} PhoenixVencord-Dateien entfernt.\nOffizielle Discord.exe und config.toml wurden beibehalten/wiederhergestellt.{restored_note}"
            ),
            Self::Fr => format!(
                "{count} fichiers PhoenixVencord supprimés.\nDiscord.exe officiel et config.toml ont été conservés/restaurés.{restored_note}"
            ),
            Self::Es => format!(
                "Se eliminaron {count} archivos de PhoenixVencord.\nDiscord.exe oficial y config.toml se conservaron/restauraron.{restored_note}"
            ),
            Self::PtBr => format!(
                "{count} arquivos do PhoenixVencord removidos.\nDiscord.exe oficial e config.toml foram preservados/restaurados.{restored_note}"
            ),
            Self::Ru => format!(
                "Удалено {count} файлов PhoenixVencord.\nОфициальный Discord.exe и config.toml сохранены/восстановлены.{restored_note}"
            ),
            Self::En => format!(
                "Removed {count} PhoenixVencord files.\nOfficial Discord.exe and config.toml were preserved/restored.{restored_note}"
            ),
        }
    }

    pub fn uninstall_note_restored(self) -> &'static str {
        match self {
            Self::ZhTw => "\n已將 Discord launcher_settings.toml 還原為非 Phoenix 標準版。",
            Self::ZhCn => "\n已将 Discord launcher_settings.toml 还原为非 Phoenix 标准版。",
            Self::Ja => "\nDiscord の launcher_settings.toml を標準版に戻しました。",
            Self::Ko => "\nDiscord launcher_settings.toml을 일반 버전으로 복원했습니다.",
            Self::De => "\nDiscord launcher_settings.toml auf Standardversion zurückgesetzt.",
            Self::Fr => "\nlauncher_settings.toml restauré vers l'édition standard de Discord.",
            Self::Es => "\nSe restauró launcher_settings.toml a la edición estándar de Discord.",
            Self::PtBr => "\nlauncher_settings.toml restaurado para a edição padrão do Discord.",
            Self::Ru => "\nlauncher_settings.toml возвращён к стандартной версии Discord.",
            Self::En => "\nRestored Discord launcher_settings.toml to the non-Phoenix standard edition.",
        }
    }

    pub fn uninstall_note_already_std(self) -> &'static str {
        match self {
            Self::ZhTw => "\nDiscord launcher_settings.toml 原本即為標準版。",
            Self::ZhCn => "\nDiscord launcher_settings.toml 原本即为标准版。",
            Self::Ja => "\nDiscord launcher_settings.toml は既に標準版でした。",
            Self::Ko => "\nDiscord launcher_settings.toml이 이미 일반 버전이었습니다.",
            Self::De => "\nDiscord launcher_settings.toml war bereits auf Standardversion.",
            Self::Fr => "\nlauncher_settings.toml était déjà sur l'édition standard.",
            Self::Es => "\nlauncher_settings.toml ya estaba en la edición estándar.",
            Self::PtBr => "\nlauncher_settings.toml já estava na edição padrão.",
            Self::Ru => "\nlauncher_settings.toml уже использовал стандартную версию.",
            Self::En => "\nDiscord launcher_settings.toml was already on the standard edition.",
        }
    }

    pub fn uninstall_note_kept_phoenix(self) -> &'static str {
        match self {
            Self::ZhTw => "\n已保留 Discord 為 Phoenix 版本。",
            Self::ZhCn => "\n已保留 Discord 为 Phoenix 版本。",
            Self::Ja => "\nDiscord は Phoenix 版のまま維持しました。",
            Self::Ko => "\nDiscord를 Phoenix 버전으로 유지했습니다.",
            Self::De => "\nDiscord blieb auf der Phoenix-Edition.",
            Self::Fr => "\nDiscord a été conservé sur l'édition Phoenix.",
            Self::Es => "\nSe mantuvo Discord en la edición Phoenix.",
            Self::PtBr => "\nDiscord mantido na edição Phoenix.",
            Self::Ru => "\nDiscord оставлен на версии Phoenix.",
            Self::En => "\nKept Discord on Phoenix edition.",
        }
    }

    pub fn done_created_isolated(self, count: usize, dest: &str, launcher: &str) -> String {
        match self {
            Self::ZhTw => format!(
                "已建立隔離版 Phoenix 複本（{count} 個檔案）於：\n{dest}\n\n啟動器：{launcher}\n請在列表選取隔離版項目並點擊「啟動」，即可在不影響官方 Discord 的情況下執行。"
            ),
            Self::ZhCn => format!(
                "已创建隔离版 Phoenix 副本（{count} 个文件）于：\n{dest}\n\n启动器：{launcher}\n请在列表选取隔离版项目并点击「启动」，即可在不影响官方 Discord 的情况下运行。"
            ),
            Self::Ja => format!(
                "隔離版 Phoenix コピー（{count} ファイル）を作成しました:\n{dest}\n\nランチャー: {launcher}\n一覧から隔離版を選択して「起動」をクリックすると、公式 Discord に影響せず実行できます。"
            ),
            Self::Ko => format!(
                "격리된 Phoenix 사본({count}개 파일)을 생성했습니다:\n{dest}\n\n실행기: {launcher}\n목록에서 격리 항목을 선택하고 실행을 클릭하면 공식 Discord에 영향을 주지 않고 실행됩니다."
            ),
            Self::De => format!(
                "Isolierte Phoenix-Kopie ({count} Dateien) erstellt unter:\n{dest}\n\nStarter: {launcher}\nWählen Sie den isolierten Eintrag und klicken Sie auf Starten."
            ),
            Self::Fr => format!(
                "Copie isolée de Phoenix ({count} fichiers) créée dans :\n{dest}\n\nLanceur : {launcher}\nSélectionnez l'entrée isolée et cliquez sur Lancer."
            ),
            Self::Es => format!(
                "Copia aislada de Phoenix ({count} archivos) creada en:\n{dest}\n\nLanzador: {launcher}\nSelecciona la entrada aislada y haz clic en Iniciar."
            ),
            Self::PtBr => format!(
                "Cópia isolada do Phoenix ({count} arquivos) criada em:\n{dest}\n\nIniciador: {launcher}\nSelecione a entrada isolada e clique em Iniciar."
            ),
            Self::Ru => format!(
                "Создана изолированная копия Phoenix ({count} файлов):\n{dest}\n\nЗапуск: {launcher}\nВыберите изолированную запись и нажмите Запустить."
            ),
            Self::En => format!(
                "Created isolated Phoenix copy ({count} files) at:\n{dest}\n\nLauncher: {launcher}\nSelect the isolated entry and click Launch to run without modifying official Discord."
            ),
        }
    }

    pub fn done_deleted_isolated(self, root: &str) -> String {
        match self {
            Self::ZhTw => format!("已刪除隔離版 Phoenix 資料夾：\n{root}"),
            Self::ZhCn => format!("已删除隔离版 Phoenix 文件夹：\n{root}"),
            Self::Ja => format!("隔離版 Phoenix フォルダを削除しました:\n{root}"),
            Self::Ko => format!("격리된 Phoenix 폴더를 삭제했습니다:\n{root}"),
            Self::De => format!("Isolierter Phoenix-Ordner gelöscht:\n{root}"),
            Self::Fr => format!("Dossier Phoenix isolé supprimé :\n{root}"),
            Self::Es => format!("Carpeta aislada de Phoenix eliminada:\n{root}"),
            Self::PtBr => format!("Pasta isolada do Phoenix excluída:\n{root}"),
            Self::Ru => format!("Удалена изолированная папка Phoenix:\n{root}"),
            Self::En => format!("Deleted isolated Phoenix folder:\n{root}"),
        }
    }

    pub fn toast_not_installed_yet(self) -> &'static str {
        match self {
            Self::ZhTw => "尚未安裝，請先點擊「安裝 PhoenixVencord」。",
            Self::ZhCn => "尚未安装，请先点击「安装 PhoenixVencord」。",
            Self::Ja => "未インストールです。先にインストールをクリックしてください。",
            Self::Ko => "아직 설치되지 않았습니다. 먼저 설치를 클릭하세요.",
            Self::De => "Noch nicht installiert. Klicken Sie zuerst auf Installieren.",
            Self::Fr => "Pas encore installé. Cliquez d'abord sur Installer.",
            Self::Es => "Aún no instalado. Haz clic en Instalar primero.",
            Self::PtBr => "Ainda não instalado. Clique em Instalar primeiro.",
            Self::Ru => "Ещё не установлено. Сначала нажмите «Установить».",
            Self::En => "Not installed yet. Click Install first.",
        }
    }

    pub fn toast_launched_pid(self, pid: u32, isolated: bool) -> String {
        match (self, isolated) {
            (Self::ZhTw, true) => format!("已啟動隔離版 Phoenix (PID {pid})"),
            (Self::ZhTw, false) => format!("已啟動 PhoenixVencord (PID {pid})"),
            (Self::ZhCn, true) => format!("已启动隔离版 Phoenix (PID {pid})"),
            (Self::ZhCn, false) => format!("已启动 PhoenixVencord (PID {pid})"),
            (Self::Ja, true) => format!("隔離版 Phoenix を起動しました (PID {pid})"),
            (Self::Ja, false) => format!("PhoenixVencord を起動しました (PID {pid})"),
            (Self::Ko, true) => format!("격리된 Phoenix 실행됨 (PID {pid})"),
            (Self::Ko, false) => format!("PhoenixVencord 실행됨 (PID {pid})"),
            (Self::De, true) => format!("Isoliertes Phoenix gestartet (PID {pid})"),
            (Self::De, false) => format!("PhoenixVencord gestartet (PID {pid})"),
            (Self::Fr, true) => format!("Phoenix isolé lancé (PID {pid})"),
            (Self::Fr, false) => format!("PhoenixVencord lancé (PID {pid})"),
            (Self::Es, true) => format!("Phoenix aislado iniciado (PID {pid})"),
            (Self::Es, false) => format!("PhoenixVencord iniciado (PID {pid})"),
            (Self::PtBr, true) => format!("Phoenix isolado iniciado (PID {pid})"),
            (Self::PtBr, false) => format!("PhoenixVencord iniciado (PID {pid})"),
            (Self::Ru, true) => format!("Изолированный Phoenix запущен (PID {pid})"),
            (Self::Ru, false) => format!("PhoenixVencord запущен (PID {pid})"),
            (Self::En, true) => format!("Launched isolated Phoenix (pid {pid})"),
            (Self::En, false) => format!("Launched Phoenix (pid {pid})"),
        }
    }

    pub fn toast_op_in_progress(self) -> &'static str {
        match self {
            Self::ZhTw => "操作進行中，請稍候...",
            Self::ZhCn => "操作正在进行中，请稍候...",
            Self::Ja => "操作が進行中です...",
            Self::Ko => "작업이 진행 중입니다...",
            Self::De => "Vorgang läuft...",
            Self::Fr => "Opération en cours...",
            Self::Es => "Operación en curso...",
            Self::PtBr => "Operação em andamento...",
            Self::Ru => "Выполняется операция...",
            Self::En => "Operation in progress...",
        }
    }

    pub fn toast_theme_changed(self, theme_label: &str) -> String {
        match self {
            Self::ZhTw => format!("主題：{theme_label}"),
            Self::ZhCn => format!("主题：{theme_label}"),
            Self::Ja => format!("テーマ: {theme_label}"),
            Self::Ko => format!("테마: {theme_label}"),
            Self::De => format!("Design: {theme_label}"),
            Self::Fr => format!("Thème : {theme_label}"),
            Self::Es => format!("Tema: {theme_label}"),
            Self::PtBr => format!("Tema: {theme_label}"),
            Self::Ru => format!("Тема: {theme_label}"),
            Self::En => format!("Theme: {theme_label}"),
        }
    }

    pub fn browse_discord_exe_title(self) -> &'static str {
        match self {
            Self::ZhTw => "選擇現有的 Phoenix Discord.exe 或隔離複本",
            Self::ZhCn => "选择现有的 Phoenix Discord.exe 或隔离副本",
            Self::Ja => "既存の Phoenix Discord.exe または分離コピーを選択",
            Self::Ko => "기존 Phoenix Discord.exe 또는 격리 사본 선택",
            Self::De => "Vorhandene Phoenix Discord.exe oder isolierte Kopie wählen",
            Self::Fr => "Sélectionner un Discord.exe Phoenix existant ou une copie isolée",
            Self::Es => "Selecciona un Discord.exe de Phoenix existente o copia aislada",
            Self::PtBr => "Selecione um Discord.exe do Phoenix existente ou cópia isolada",
            Self::Ru => "Выберите существующий Phoenix Discord.exe или изолированную копию",
            Self::En => "Select an existing Phoenix Discord.exe or isolated local copy",
        }
    }

    pub fn install_display_name(self, version: &str, is_local: bool) -> String {
        if is_local {
            match self {
                Self::ZhTw => format!("Discord Phoenix（{version}，本機）"),
                Self::ZhCn => format!("Discord Phoenix（{version}，本地）"),
                Self::Ja => format!("Discord Phoenix（{version}、ローカル）"),
                Self::Ko => format!("Discord Phoenix ({version}, 로컬)"),
                Self::De => format!("Discord Phoenix ({version}, lokal)"),
                Self::Fr => format!("Discord Phoenix ({version}, local)"),
                Self::Es => format!("Discord Phoenix ({version}, local)"),
                Self::PtBr => format!("Discord Phoenix ({version}, local)"),
                Self::Ru => format!("Discord Phoenix ({version}, локальная)"),
                Self::En => format!("Discord Phoenix ({version}, Local)"),
            }
        } else {
            format!("Discord Phoenix ({version})")
        }
    }

    pub fn log_started(self, lang_code: &str) -> String {
        match self {
            Self::ZhTw => format!("PhoenixVencord 安裝器已啟動（語言={lang_code}）"),
            Self::ZhCn => format!("PhoenixVencord 安装器已启动（语言={lang_code}）"),
            Self::Ja => format!("PhoenixVencord インストーラーを起動しました（言語={lang_code}）"),
            Self::Ko => format!("PhoenixVencord 설치 관리자가 시작되었습니다 (언어={lang_code})"),
            Self::De => format!("PhoenixVencord-Installer gestartet (Sprache={lang_code})"),
            Self::Fr => format!("Programme d'installation PhoenixVencord démarré (langue={lang_code})"),
            Self::Es => format!("Instalador de PhoenixVencord iniciado (idioma={lang_code})"),
            Self::PtBr => format!("Instalador do PhoenixVencord iniciado (idioma={lang_code})"),
            Self::Ru => format!("Установщик PhoenixVencord запущен (язык={lang_code})"),
            Self::En => format!("PhoenixVencord Installer started (lang={lang_code})"),
        }
    }

    pub fn log_found_installs(self, count: usize) -> String {
        match self {
            Self::ZhTw => format!("找到 {count} 個 Discord Phoenix 安裝"),
            Self::ZhCn => format!("找到 {count} 个 Discord Phoenix 安装"),
            Self::Ja => format!("Discord Phoenix のインストールを {count} 件検出しました"),
            Self::Ko => format!("Discord Phoenix 설치 {count}개를 찾았습니다"),
            Self::De => format!("{count} Discord-Phoenix-Installation(en) gefunden"),
            Self::Fr => format!("{count} installation(s) Discord Phoenix trouvée(s)"),
            Self::Es => format!("Se encontraron {count} instalación(es) de Discord Phoenix"),
            Self::PtBr => format!("Encontrada(s) {count} instalação(ões) do Discord Phoenix"),
            Self::Ru => format!("Найдено установок Discord Phoenix: {count}"),
            Self::En => format!("Found {count} Discord Phoenix install(s)"),
        }
    }

    pub fn log_starting(self, stage: &str) -> String {
        match self {
            Self::ZhTw => format!("開始：{stage}"),
            Self::ZhCn => format!("开始：{stage}"),
            Self::Ja => format!("開始: {stage}"),
            Self::Ko => format!("시작: {stage}"),
            Self::De => format!("Start: {stage}"),
            Self::Fr => format!("Démarrage : {stage}"),
            Self::Es => format!("Iniciando: {stage}"),
            Self::PtBr => format!("Iniciando: {stage}"),
            Self::Ru => format!("Запуск: {stage}"),
            Self::En => format!("Starting: {stage}"),
        }
    }

    pub fn log_closed_processes(self, n: usize) -> String {
        match self {
            Self::ZhTw => format!("已關閉 {n} 個執行中的 Discord 程序"),
            Self::ZhCn => format!("已关闭 {n} 个运行中的 Discord 进程"),
            Self::Ja => format!("実行中の Discord プロセスを {n} 件終了しました"),
            Self::Ko => format!("실행 중인 Discord 프로세스 {n}개를 종료했습니다"),
            Self::De => format!("{n} laufende Discord-Prozesse beendet"),
            Self::Fr => format!("{n} processus Discord en cours fermé(s)"),
            Self::Es => format!("Se cerraron {n} proceso(s) de Discord en ejecución"),
            Self::PtBr => format!("{n} processo(s) do Discord em execução fechado(s)"),
            Self::Ru => format!("Закрыто запущенных процессов Discord: {n}"),
            Self::En => format!("Closed {n} running Discord process(es)"),
        }
    }

    pub fn log_succeeded(self, stage: &str) -> String {
        match self {
            Self::ZhTw => format!("{stage} 成功"),
            Self::ZhCn => format!("{stage} 成功"),
            Self::Ja => format!("{stage} が成功しました"),
            Self::Ko => format!("{stage} 성공"),
            Self::De => format!("{stage} erfolgreich"),
            Self::Fr => format!("{stage} réussi"),
            Self::Es => format!("{stage} correcto"),
            Self::PtBr => format!("{stage} concluído com sucesso"),
            Self::Ru => format!("{stage}: успешно"),
            Self::En => format!("{stage} succeeded"),
        }
    }

    pub fn auto_inject_line(self, label: &str) -> String {
        match self {
            Self::ZhTw => format!("\n自動注入：{label}"),
            Self::ZhCn => format!("\n自动注入：{label}"),
            Self::Ja => format!("\n自動注入: {label}"),
            Self::Ko => format!("\n자동 주입: {label}"),
            Self::De => format!("\nAutomatische Injektion: {label}"),
            Self::Fr => format!("\nInjection automatique : {label}"),
            Self::Es => format!("\nInyección automática: {label}"),
            Self::PtBr => format!("\nInjeção automática: {label}"),
            Self::Ru => format!("\nАвтоинъекция: {label}"),
            Self::En => format!("\nAuto-inject: {label}"),
        }
    }

    pub fn close_discord_error(self, err: &str) -> String {
        match self {
            Self::ZhTw => format!("無法關閉 Discord 程序：{err}"),
            Self::ZhCn => format!("无法关闭 Discord 进程：{err}"),
            Self::Ja => format!("Discord プロセスを終了できませんでした: {err}"),
            Self::Ko => format!("Discord 프로세스를 종료할 수 없습니다: {err}"),
            Self::De => format!("Discord-Prozesse konnten nicht beendet werden: {err}"),
            Self::Fr => format!("Impossible de fermer les processus Discord : {err}"),
            Self::Es => format!("No se pudieron cerrar los procesos de Discord: {err}"),
            Self::PtBr => format!("Não foi possível fechar os processos do Discord: {err}"),
            Self::Ru => format!("Не удалось закрыть процессы Discord: {err}"),
            Self::En => format!("failed to close Discord processes: {err}"),
        }
    }

    pub fn theme_label(self, theme: &str) -> &'static str {
        match theme {
            "System" => match self {
                Self::ZhTw => "跟隨系統",
                Self::ZhCn => "跟随系统",
                Self::Ja => "システム",
                Self::Ko => "시스템",
                Self::De => "System",
                Self::Fr => "Système",
                Self::Es => "Sistema",
                Self::PtBr => "Sistema",
                Self::Ru => "Система",
                Self::En => "System",
            },
            "Light" => match self {
                Self::ZhTw => "淺色",
                Self::ZhCn => "浅色",
                Self::Ja => "ライト",
                Self::Ko => "라이트",
                Self::De => "Hell",
                Self::Fr => "Clair",
                Self::Es => "Claro",
                Self::PtBr => "Claro",
                Self::Ru => "Светлая",
                Self::En => "Light",
            },
            _ => match self {
                Self::ZhTw => "深色",
                Self::ZhCn => "深色",
                Self::Ja => "ダーク",
                Self::Ko => "다크",
                Self::De => "Dunkel",
                Self::Fr => "Sombre",
                Self::Es => "Oscuro",
                Self::PtBr => "Escuro",
                Self::Ru => "Тёмная",
                Self::En => "Dark",
            },
        }
    }

    pub fn log_creating_isolated(self, from: &str, to: &str) -> String {
        match self {
            Self::ZhTw => format!("正在建立隔離複本：{from} -> {to}"),
            Self::ZhCn => format!("正在创建隔离副本：{from} -> {to}"),
            Self::Ja => format!("分離コピーを作成中: {from} -> {to}"),
            Self::Ko => format!("격리 사본 생성 중: {from} -> {to}"),
            Self::De => format!("Isolierte Kopie wird erstellt: {from} -> {to}"),
            Self::Fr => format!("Création de la copie isolée : {from} -> {to}"),
            Self::Es => format!("Creando copia aislada: {from} -> {to}"),
            Self::PtBr => format!("Criando cópia isolada: {from} -> {to}"),
            Self::Ru => format!("Создание изолированной копии: {from} -> {to}"),
            Self::En => format!("Creating isolated copy from {from} -> {to}"),
        }
    }

    pub fn log_deleting_isolated(self, path: &str) -> String {
        match self {
            Self::ZhTw => format!("正在刪除隔離複本：{path}"),
            Self::ZhCn => format!("正在删除隔离副本：{path}"),
            Self::Ja => format!("分離コピーを削除中: {path}"),
            Self::Ko => format!("격리 사본 삭제 중: {path}"),
            Self::De => format!("Isolierte Kopie wird gelöscht: {path}"),
            Self::Fr => format!("Suppression de la copie isolée : {path}"),
            Self::Es => format!("Eliminando copia aislada: {path}"),
            Self::PtBr => format!("Excluindo cópia isolada: {path}"),
            Self::Ru => format!("Удаление изолированной копии: {path}"),
            Self::En => format!("Deleting isolated copy for {path}"),
        }
    }

    pub fn log_launched_isolated(self, pid: u32) -> String {
        match self {
            Self::ZhTw => format!("已啟動隔離版 Phoenix（PID {pid}）"),
            Self::ZhCn => format!("已启动隔离版 Phoenix（PID {pid}）"),
            Self::Ja => format!("分離版 Phoenix を起動しました（PID {pid}）"),
            Self::Ko => format!("격리된 Phoenix를 시작했습니다 (PID {pid})"),
            Self::De => format!("Isoliertes Phoenix gestartet (PID {pid})"),
            Self::Fr => format!("Phoenix isolé lancé (PID {pid})"),
            Self::Es => format!("Phoenix aislado iniciado (PID {pid})"),
            Self::PtBr => format!("Phoenix isolado iniciado (PID {pid})"),
            Self::Ru => format!("Изолированный Phoenix запущен (PID {pid})"),
            Self::En => format!("Launched isolated Phoenix (pid {pid})"),
        }
    }

    pub fn log_isolated_launch_failed(self, err: &str) -> String {
        match self {
            Self::ZhTw => format!("隔離版啟動失敗：{err}"),
            Self::ZhCn => format!("隔离版启动失败：{err}"),
            Self::Ja => format!("分離版の起動に失敗しました: {err}"),
            Self::Ko => format!("격리 버전 시작 실패: {err}"),
            Self::De => format!("Start des isolierten Phoenix fehlgeschlagen: {err}"),
            Self::Fr => format!("Échec du lancement de Phoenix isolé : {err}"),
            Self::Es => format!("Error al iniciar Phoenix aislado: {err}"),
            Self::PtBr => format!("Falha ao iniciar Phoenix isolado: {err}"),
            Self::Ru => format!("Не удалось запустить изолированный Phoenix: {err}"),
            Self::En => format!("Isolated launch failed: {err}"),
        }
    }

    pub fn log_launched(self, pid: u32) -> String {
        match self {
            Self::ZhTw => format!("已啟動 PhoenixVencord（PID {pid}）"),
            Self::ZhCn => format!("已启动 PhoenixVencord（PID {pid}）"),
            Self::Ja => format!("PhoenixVencord を起動しました（PID {pid}）"),
            Self::Ko => format!("PhoenixVencord를 시작했습니다 (PID {pid})"),
            Self::De => format!("PhoenixVencord gestartet (PID {pid})"),
            Self::Fr => format!("PhoenixVencord lancé (PID {pid})"),
            Self::Es => format!("PhoenixVencord iniciado (PID {pid})"),
            Self::PtBr => format!("PhoenixVencord iniciado (PID {pid})"),
            Self::Ru => format!("PhoenixVencord запущен (PID {pid})"),
            Self::En => format!("Launched PhoenixVencord (pid {pid})"),
        }
    }

    pub fn log_launch_failed(self, err: &str) -> String {
        match self {
            Self::ZhTw => format!("啟動失敗：{err}"),
            Self::ZhCn => format!("启动失败：{err}"),
            Self::Ja => format!("起動に失敗しました: {err}"),
            Self::Ko => format!("시작 실패: {err}"),
            Self::De => format!("Start fehlgeschlagen: {err}"),
            Self::Fr => format!("Échec du lancement : {err}"),
            Self::Es => format!("Error al iniciar: {err}"),
            Self::PtBr => format!("Falha ao iniciar: {err}"),
            Self::Ru => format!("Не удалось запустить: {err}"),
            Self::En => format!("Launch failed: {err}"),
        }
    }

    pub fn log_uninstall_started(self, stage: &str, restore_non_phoenix: bool) -> String {
        match self {
            Self::ZhTw => format!("{stage}（恢復非 Phoenix 版本：{restore_non_phoenix}）"),
            Self::ZhCn => format!("{stage}（恢复非 Phoenix 版本：{restore_non_phoenix}）"),
            Self::Ja => format!("{stage}（非 Phoenix 版へ復元: {restore_non_phoenix}）"),
            Self::Ko => format!("{stage} (비-Phoenix 버전 복원: {restore_non_phoenix})"),
            Self::De => format!("{stage} (Nicht-Phoenix-Version wiederherstellen: {restore_non_phoenix})"),
            Self::Fr => format!("{stage} (restaurer la version non-Phoenix : {restore_non_phoenix})"),
            Self::Es => format!("{stage} (restaurar versión no Phoenix: {restore_non_phoenix})"),
            Self::PtBr => format!("{stage} (restaurar versão não Phoenix: {restore_non_phoenix})"),
            Self::Ru => format!("{stage} (восстановить версию не Phoenix: {restore_non_phoenix})"),
            Self::En => format!("{stage} (restore_non_phoenix={restore_non_phoenix})"),
        }
    }

    pub fn file_dialog_all_files(self) -> &'static str {
        match self {
            Self::ZhTw => "所有檔案 (*.*)",
            Self::ZhCn => "所有文件 (*.*)",
            Self::Ja => "すべてのファイル (*.*)",
            Self::Ko => "모든 파일 (*.*)",
            Self::De => "Alle Dateien (*.*)",
            Self::Fr => "Tous les fichiers (*.*)",
            Self::Es => "Todos los archivos (*.*)",
            Self::PtBr => "Todos os arquivos (*.*)",
            Self::Ru => "Все файлы (*.*)",
            Self::En => "All files (*.*)",
        }
    }

    pub fn window_create_failed(self) -> &'static str {
        match self {
            Self::ZhTw => "建立安裝器視窗失敗",
            Self::ZhCn => "创建安装器窗口失败",
            Self::Ja => "インストーラーウィンドウの作成に失敗しました",
            Self::Ko => "설치 관리자 창을 만들지 못했습니다",
            Self::De => "Installer-Fenster konnte nicht erstellt werden",
            Self::Fr => "Impossible de créer la fenêtre de l'installateur",
            Self::Es => "No se pudo crear la ventana del instalador",
            Self::PtBr => "Falha ao criar a janela do instalador",
            Self::Ru => "Не удалось создать окно установщика",
            Self::En => "failed to create installer window",
        }
    }

    pub fn fallback_version_local(self) -> &'static str {
        match self {
            Self::ZhTw => "本機",
            Self::ZhCn => "本地",
            Self::Ja => "ローカル",
            Self::Ko => "로컬",
            Self::De => "lokal",
            Self::Fr => "local",
            Self::Es => "local",
            Self::PtBr => "local",
            Self::Ru => "локальная",
            Self::En => "local",
        }
    }

    pub fn fallback_version_custom(self) -> &'static str {
        match self {
            Self::ZhTw => "自訂",
            Self::ZhCn => "自定义",
            Self::Ja => "カスタム",
            Self::Ko => "사용자 지정",
            Self::De => "benutzerdefiniert",
            Self::Fr => "personnalisé",
            Self::Es => "personalizado",
            Self::PtBr => "personalizado",
            Self::Ru => "пользовательская",
            Self::En => "custom",
        }
    }

    pub fn toast_removed_from_list(self) -> &'static str {
        match self {
            Self::ZhTw => "已從安裝列表移除",
            Self::ZhCn => "已从安装列表移除",
            Self::Ja => "一覧から削除しました",
            Self::Ko => "목록에서 제거했습니다",
            Self::De => "Aus der Liste entfernt",
            Self::Fr => "Retiré de la liste",
            Self::Es => "Eliminado de la lista",
            Self::PtBr => "Removido da lista",
            Self::Ru => "Удалено из списка",
            Self::En => "Removed from list",
        }
    }

    pub fn dlg_pick_install_title(self) -> &'static str {
        match self {
            Self::ZhTw => "新增安裝路徑",
            Self::ZhCn => "添加安装路径",
            Self::Ja => "インストールパスを追加",
            Self::Ko => "설치 위치 추가",
            Self::De => "Installationspfad hinzufügen",
            Self::Fr => "Ajouter un emplacement d'installation",
            Self::Es => "Añadir ubicación de instalación",
            Self::PtBr => "Adicionar local de instalação",
            Self::Ru => "Добавить путь установки",
            Self::En => "Add Installation Path",
        }
    }

    pub fn dlg_pick_install_msg(self) -> &'static str {
        match self {
            Self::ZhTw => "可從以下自動掃描到的路徑直接加入，或手動瀏覽選擇其他資料夾。",
            Self::ZhCn => "可从以下自动扫描到的路径直接添加，或手动浏览选择其他文件夹。",
            Self::Ja => "自動検出されたパスから選択するか、手動でフォルダーを参照できます。",
            Self::Ko => "자동으로 감지된 경로를 선택하거나 직접 폴더를 찾아 추가하세요.",
            Self::De => "Wählen Sie einen automatisch erkannten Pfad oder durchsuchen Sie manuell nach einem Ordner.",
            Self::Fr => "Sélectionnez un chemin détecté automatiquement ou parcourez manuellement un dossier.",
            Self::Es => "Selecciona una ruta detectada automáticamente o busca manualmente una carpeta.",
            Self::PtBr => "Selecione um caminho detectado automaticamente ou procure manualmente uma pasta.",
            Self::Ru => "Выберите автоматически найденный путь или укажите папку вручную.",
            Self::En => "Pick a detected installation below or browse manually for another path.",
        }
    }

    pub fn browse_manual_btn(self) -> &'static str {
        match self {
            Self::ZhTw => "手動瀏覽…",
            Self::ZhCn => "手动浏览…",
            Self::Ja => "手動で参照…",
            Self::Ko => "직접 찾기…",
            Self::De => "Manuell suchen…",
            Self::Fr => "Parcourir…",
            Self::Es => "Examinar…",
            Self::PtBr => "Procurar…",
            Self::Ru => "Обзор…",
            Self::En => "Browse manually…",
        }
    }

    pub fn show_all_hidden_btn(self) -> &'static str {
        match self {
            Self::ZhTw => "顯示已隱藏項目",
            Self::ZhCn => "显示已隐藏项",
            Self::Ja => "非表示項目を表示",
            Self::Ko => "숨긴 항목 표시",
            Self::De => "Ausgeblendete zeigen",
            Self::Fr => "Afficher masqués",
            Self::Es => "Mostrar ocultos",
            Self::PtBr => "Mostrar ocultos",
            Self::Ru => "Показать скрытые",
            Self::En => "Show hidden",
        }
    }

    pub fn picker_empty_scanned(self) -> &'static str {
        match self {
            Self::ZhTw => "沒有未加入的已掃描路徑，請使用「手動瀏覽…」選擇。",
            Self::ZhCn => "没有未添加的已扫描路径，请使用“手动浏览…”选择。",
            Self::Ja => "追加可能な検出済みパスはありません。「手動で参照…」を使用してください。",
            Self::Ko => "추가할 수 있는 감지된 경로가 없습니다. '직접 찾기…'를 사용하세요.",
            Self::De => "Keine weiteren erkannten Pfade verfügbar. Bitte „Manuell suchen…“ verwenden.",
            Self::Fr => "Aucun autre chemin détecté. Utilisez « Parcourir… ».",
            Self::Es => "No hay más rutas detectadas. Usa «Examinar…».",
            Self::PtBr => "Nenhum outro caminho detectado. Use «Procurar…».",
            Self::Ru => "Нет других найденных путей. Используйте «Обзор…».",
            Self::En => "No additional scanned paths available. Use \"Browse manually…\".",
        }
    }
}
