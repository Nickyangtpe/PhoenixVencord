//! Toasts, errors, status/completion messages, logs, and picker strings.

use super::Lang;

impl Lang {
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
