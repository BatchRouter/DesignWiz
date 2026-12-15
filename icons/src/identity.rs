//! Portable name-to-icon lookup. No registry, file-system or shell access is
//! performed here, so callers can keep their existing native icon fallback.

// Generate direct matches and expose the same data to the catalog integrity tests.
macro_rules! aliases {
    ($lookup:ident, $entries:ident; $($slug:literal => [$($alias:literal),+ $(,)?]),+ $(,)?) => {
        fn $lookup(name: &str) -> Option<&'static str> {
            match name {
                $($($alias)|+ => Some($slug),)+
                _ => None,
            }
        }

        #[cfg(test)]
        const $entries: &[(&str, &[&str])] = &[
            $(($slug, &[$($alias),+]),)+
        ];
    };
}

fn basename(path: &str) -> &str {
    path.rsplit(['\\', '/']).next().unwrap_or(path)
}

/// Resolves recognized Windows apps by executable, Start label, shortcut or
/// AppUserModelID. Supply a package ID or target executable ahead of a label
/// when both are available, since a shortcut can have an arbitrary label.
pub fn app(name: &str) -> Option<&'static str> {
    let name = name.trim();
    let name = name
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
        .unwrap_or(name)
        .to_ascii_lowercase();

    if let Some(id) = name
        .strip_prefix("shell:appsfolder\\")
        .or_else(|| name.strip_prefix("shell:appsfolder/"))
    {
        return app_id(id);
    }
    if let Some(slug) = app_id(&name) {
        return Some(slug);
    }
    if name.starts_with("shell:") {
        return None;
    }

    let filename = basename(&name);
    if let Some(stem) = filename.strip_suffix(".exe") {
        return executable(stem);
    }
    if let Some(label) = filename.strip_suffix(".lnk") {
        return app_label(label)
            .or_else(|| executable(label.strip_suffix(".exe").unwrap_or(label)));
    }
    if filename == name {
        executable(filename).or_else(|| app_label(filename))
    } else {
        executable(filename)
    }
}

aliases!(app_id, APP_IDS;
    "explorer" => ["microsoft.windows.explorer"],
    "notepad" => ["microsoft.windowsnotepad_8wekyb3d8bbwe!app"],
    "photos" => ["microsoft.windows.photos_8wekyb3d8bbwe!app"],
    "calculator" => ["microsoft.windowscalculator_8wekyb3d8bbwe!app"],
    "snipping-tool" => ["microsoft.screensketch_8wekyb3d8bbwe!app"],
    "paint" => ["microsoft.paint_8wekyb3d8bbwe!app"],
    "terminal" => [
        "microsoft.windowsterminal_8wekyb3d8bbwe!app",
        "microsoft.windowsterminalpreview_8wekyb3d8bbwe!app",
    ],
    "edge" => [
        "msedge",
        "microsoft.microsoftedge_8wekyb3d8bbwe!microsoftedge",
        "microsoft.microsoftedge.stable_8wekyb3d8bbwe!app",
    ],
    "mail" => ["microsoft.windowscommunicationsapps_8wekyb3d8bbwe!microsoft.windowslive.mail"],
    "calendar" => [
        "microsoft.windowscommunicationsapps_8wekyb3d8bbwe!microsoft.windowslive.calendar",
    ],
    "camera" => ["microsoft.windowscamera_8wekyb3d8bbwe!app"],
    "media-player" => [
        "microsoft.windows.mediaplayer32",
        "microsoft.zunemusic_8wekyb3d8bbwe!microsoft.zunemusic",
    ],
    "clock" => ["microsoft.windowsalarms_8wekyb3d8bbwe!app"],
    "maps" => ["microsoft.windowsmaps_8wekyb3d8bbwe!app"],
    "store" => ["microsoft.windowsstore_8wekyb3d8bbwe!app"],
    "phone-link" => ["microsoft.yourphone_8wekyb3d8bbwe!app"],
    "people" => ["microsoft.people_8wekyb3d8bbwe!app"],
    "sound-recorder" => ["microsoft.windowssoundrecorder_8wekyb3d8bbwe!app"],
    "sticky-notes" => ["microsoft.microsoftstickynotes_8wekyb3d8bbwe!app"],
    "get-help" => ["microsoft.gethelp_8wekyb3d8bbwe!app"],
    "tips" => [
        "microsoft.getstarted_8wekyb3d8bbwe!app",
        "microsoftwindows.client.cbs_cw5n1h2txyewy!webexperiencehost",
    ],
    "solitaire" => ["microsoft.microsoftsolitairecollection_8wekyb3d8bbwe!app"],
    "clipchamp" => ["clipchamp.clipchamp_yxz26nhyzhsrt!app"],
    "xbox" => [
        "microsoft.gamingapp_8wekyb3d8bbwe!microsoft.xbox.app",
        "microsoft.gamingapp_8wekyb3d8bbwe!microsoft.xbox.appl",
        "microsoft.xboxapp_8wekyb3d8bbwe!microsoft.xboxapp",
    ],
    "game-bar" => ["microsoft.xboxgamingoverlay_8wekyb3d8bbwe!app"],
    "onedrive" => ["microsoft.skydrive.desktop", "microsoft.onedrive"],
    "microsoft-365" => [
        "microsoft.microsoftofficehub_8wekyb3d8bbwe!microsoft.microsoftofficehub",
    ],
    "word" => ["microsoft.office.winword.exe.15", "microsoft.office.desktop_8wekyb3d8bbwe!word"],
    "excel" => ["microsoft.office.excel.exe.15", "microsoft.office.desktop_8wekyb3d8bbwe!excel"],
    "powerpoint" => [
        "microsoft.office.powerpnt.exe.15",
        "microsoft.office.desktop_8wekyb3d8bbwe!powerpoint",
    ],
    "onenote" => [
        "microsoft.office.onenote.exe.15",
        "microsoft.office.desktop_8wekyb3d8bbwe!onenote",
        "microsoft.office.onenote_8wekyb3d8bbwe!microsoft.onenoteim",
    ],
    "outlook" => [
        "microsoft.office.outlook.exe.15",
        "microsoft.office.desktop_8wekyb3d8bbwe!outlook",
        "microsoft.outlookforwindows_8wekyb3d8bbwe!microsoft.outlookforwindows",
    ],
    "teams" => [
        "com.squirrel.teams.teams",
        "msteams_8wekyb3d8bbwe!msteams",
        "microsoftteams_8wekyb3d8bbwe!microsoftteams",
        "microsoft.teamsforwork_8wekyb3d8bbwe!msteams",
    ],
    "whiteboard" => ["microsoft.whiteboard_8wekyb3d8bbwe!whiteboard"],
    "to-do" => ["microsoft.todos_8wekyb3d8bbwe!app"],
    "visio" => ["microsoft.office.visio.exe.15"],
    "access" => ["microsoft.office.msaccess.exe.15", "microsoft.office.desktop_8wekyb3d8bbwe!access"],
    "publisher" => [
        "microsoft.office.mspub.exe.15",
        "microsoft.office.desktop_8wekyb3d8bbwe!publisher",
    ],
    "project" => ["microsoft.office.winproj.exe.15"],
    "skype" => ["microsoft.skypeapp_kzf8qxf38zg5c!app"],
    "journal" => ["microsoft.microsoftjournal_8wekyb3d8bbwe!app"],
    "movie-tv" => ["microsoft.zunevideo_8wekyb3d8bbwe!microsoft.zunevideo"],
    "weather" => ["microsoft.bingweather_8wekyb3d8bbwe!app"],
    "news" => ["microsoft.bingnews_8wekyb3d8bbwe!appexnews"],
    "feedback-hub" => ["microsoft.windowsfeedbackhub_8wekyb3d8bbwe!app"],
    "paint-3d" => ["microsoft.mspaint_8wekyb3d8bbwe!microsoft.mspaint"],
    "copilot" => [
        "microsoft.copilot_8wekyb3d8bbwe!app",
        "microsoft.microsoftofficehub_8wekyb3d8bbwe!copilotapphost",
    ],
    "quick-assist" => ["microsoftcorporationii.quickassist_8wekyb3d8bbwe!app"],
    "settings" => [
        "ms-settings:",
        "windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel",
    ],
    "security" => [
        "microsoft.sechealthui_8wekyb3d8bbwe!sechealthui",
        "microsoft.windows.sechealthui_cw5n1h2txyewy!sechealthui",
    ],
    "control-panel" => ["microsoft.windows.controlpanel", "shell:controlpanelfolder"],
    "run" => ["microsoft.windows.shell.rundialog"],
    "remote-desktop" => ["microsoft.windows.remotedesktop", "microsoft.remotedesktop_8wekyb3d8bbwe!app"],
    "backup" => ["microsoftwindows.client.cbs_cw5n1h2txyewy!windowsbackup"],
    "windows-tools" => ["microsoft.windows.administrativetools"],
    "windows-terminal-linux" => [
        "microsoft.wsl",
        "microsoftcorporationii.windowssubsystemforlinux_8wekyb3d8bbwe!wsl",
    ],
    "visual-studio" => ["microsoft.visualstudio.installer"],
    "vs-code" => [
        "microsoft.visualstudiocode",
        "microsoft.visualstudiocodeinsiders",
        "microsoft.visualstudiocode_8wekyb3d8bbwe!vscode",
    ],
    "power-automate" => ["microsoft.powerautomatedesktop_8wekyb3d8bbwe!pad.console"],
    "dev-home" => ["microsoft.windows.devhome_8wekyb3d8bbwe!app"],
    "click-to-do" => ["microsoftwindows.client.coreai_cw5n1h2txyewy!clicktodoapp"],
    "widgets" => [
        "microsoftwindows.client.webexperience_cw5n1h2txyewy!widgets",
        "microsoftwindows.client.webexperience_cw5n1h2txyewy!global.widgetboard",
    ],
    "app" => ["microsoft.desktopappinstaller_8wekyb3d8bbwe!app"],
);

aliases!(executable, EXECUTABLES;
    "explorer" => ["explorer"],
    "notepad" => ["notepad"],
    "photos" => ["microsoft.photos", "photos", "photosapp"],
    "calculator" => ["calc", "calculatorapp"],
    "snipping-tool" => ["snippingtool", "screensketch"],
    "paint" => ["mspaint"],
    "terminal" => ["wt", "windowsterminal"],
    "powershell" => ["powershell", "powershell_ise", "pwsh"],
    "cmd" => ["cmd"],
    "edge" => ["msedge", "microsoftedge"],
    "mail" => ["hxmail"],
    "calendar" => ["hxcalendarappimm"],
    "camera" => ["windowscamera"],
    "media-player" => ["wmplayer", "microsoft.media.player"],
    "clock" => ["time"],
    "maps" => ["windowsmaps"],
    "store" => ["winstore.app"],
    "phone-link" => ["yourphone", "phonelink", "phoneexperiencehost"],
    "sound-recorder" => ["soundrec", "soundrecorder", "windowssoundrecorder"],
    "sticky-notes" => ["stikynot", "microsoft.notes", "stickynotesstub"],
    "get-help" => ["gethelp"],
    "solitaire" => ["solitairecollection"],
    "clipchamp" => ["clipchamp"],
    "xbox" => ["xboxpcapp", "xboxpcappce"],
    "game-bar" => ["gamebar"],
    "onedrive" => ["onedrive", "groove"],
    "microsoft-365" => ["copilotapp_proxy"],
    "word" => ["winword"],
    "excel" => ["excel"],
    "powerpoint" => ["powerpnt"],
    "onenote" => ["onenote", "onenoteim"],
    "outlook" => ["outlook", "olk"],
    "teams" => ["teams", "ms-teams", "msteams"],
    "whiteboard" => ["microsoft.whiteboard"],
    "to-do" => ["todo"],
    "visio" => ["visio"],
    "access" => ["msaccess"],
    "publisher" => ["mspub"],
    "project" => ["winproj"],
    "skype" => ["skype", "skypeapp", "lync"],
    "movie-tv" => ["videoui"],
    "weather" => ["microsoft.msn.weather"],
    "news" => ["newsstub"],
    "paint-3d" => ["paintstudio.view"],
    "copilot" => ["copilotapp", "copilotapphost", "copilotdesktop"],
    "quick-assist" => ["quickassist"],
    "settings" => ["systemsettings"],
    "security" => ["sechealthui", "secpol.msc"],
    "task-manager" => ["taskmgr"],
    "registry" => ["regedit", "regedt32"],
    "control-panel" => ["control"],
    "remote-desktop" => ["mstsc", "msrdc"],
    "backup" => ["sdclt", "windowsbackupclient"],
    "event-viewer" => ["eventvwr", "eventvwr.msc"],
    "task-scheduler" => ["taskschd", "taskschd.msc"],
    "services" => ["services.msc"],
    "disk-management" => ["diskmgmt", "diskmgmt.msc"],
    "disk-cleanup" => ["cleanmgr"],
    "defragment" => ["dfrgui", "defrag"],
    "device-manager" => ["devmgmt", "devmgmt.msc"],
    "resource-monitor" => ["resmon", "perfmon", "perfmon.msc"],
    "system-info" => ["msinfo32", "winver", "sysdm.cpl"],
    "firewall" => ["firewall.cpl", "wf.msc"],
    "user-accounts" => ["netplwiz", "lusrmgr.msc"],
    "search" => ["searchapp", "searchhost", "searchui"],
    "fonts" => ["fontview"],
    "character-map" => ["charmap"],
    "magnifier" => ["magnify"],
    "narrator" => ["narrator"],
    "windows-terminal-linux" => ["wsl", "wslg"],
    "visual-studio" => ["devenv", "vs_installer", "visualstudioinstaller"],
    "vs-code" => ["code", "code - insiders", "code-insiders"],
    "power-automate" => ["pad.console.host"],
    "dev-home" => ["devhome"],
    "sandbox" => ["windowssandbox"],
    "print-management" => ["printmanagement.msc"],
    "computer-management" => ["compmgmt", "compmgmt.msc"],
    "server" => ["virtmgmt.msc"],
    "recovery" => ["rstrui", "recoverydrive", "systemreset"],
    "diagnostics" => ["msdt", "mdsched", "dxdiag"],
    "encryption" => ["bitlockerwizard", "bitlockertogo"],
    "power" => ["powercfg.cpl"],
    "personalization" => ["desk.cpl"],
    "language" => ["intl.cpl"],
    "sound" => ["mmsys.cpl"],
    "accessibility" => ["utilman", "easeofaccessdialog"],
    "app" => ["appinstaller", "appwiz.cpl", "winget"],
    "widgets" => ["widgets"],
    "apiwiz" => ["apiwiz"],
    "benchwiz" => ["benchwiz"],
    "copywiz" => ["copywiz", "cwz"],
    "corewiz" => ["corewiz"],
    "designwiz" => ["designwiz"],
    "diskwiz" => ["diskwiz"],
    "docwiz" => ["docwiz"],
    "exewiz" => ["exewiz", "ewiz"],
    "filewiz" => ["filewiz"],
    "grepwiz" => ["grepwiz"],
    "hashwiz" => ["hashwiz"],
    "keywiz" => ["keywiz"],
    "mcpwiz" => ["mcpwiz"],
    "searchwiz" => ["searchwiz", "searchwiz-cli", "srw"],
    "shellwiz" => ["shellwiz"],
    "spacewiz" => ["spacewiz", "spacewiz-scan", "swz"],
    "startwiz" => ["startwiz"],
    "watchwiz" => ["watchwiz"],
    "zipwiz" => ["zipwiz", "zipwiz-desktop", "zwz"],
    "wiz-tools" => ["wiz-tools"],
);

aliases!(app_label, APP_LABELS;
    "explorer" => ["file explorer", "windows explorer"],
    "notepad" => ["windows notepad"],
    "photos" => ["photos", "windows photos", "microsoft photos"],
    "calculator" => ["calculator", "windows calculator"],
    "snipping-tool" => ["snipping tool", "snip & sketch"],
    "paint" => ["paint", "microsoft paint"],
    "terminal" => ["terminal", "windows terminal", "terminal preview", "windows terminal preview"],
    "powershell" => [
        "windows powershell", "windows powershell (x86)",
        "windows powershell ise", "windows powershell ise (x86)", "powershell 7", "powershell 7 (x64)",
    ],
    "cmd" => ["command prompt", "windows command processor"],
    "edge" => ["microsoft edge", "microsoft edge beta", "microsoft edge dev", "microsoft edge canary"],
    "mail" => ["mail", "windows mail"],
    "calendar" => ["calendar", "windows calendar"],
    "camera" => ["camera", "windows camera"],
    "media-player" => [
        "media player", "windows media player", "windows media player legacy", "groove music",
    ],
    "clock" => ["clock", "windows clock", "alarms & clock", "windows alarms & clock"],
    "maps" => ["maps", "windows maps"],
    "store" => ["microsoft store", "windows store"],
    "phone-link" => ["phone link", "your phone", "microsoft phone link"],
    "people" => ["people", "microsoft people"],
    "sound-recorder" => ["sound recorder", "voice recorder", "windows voice recorder"],
    "sticky-notes" => ["sticky notes", "microsoft sticky notes"],
    "get-help" => ["get help"],
    "tips" => ["tips", "get started", "windows tips"],
    "solitaire" => ["solitaire & casual games", "microsoft solitaire collection", "microsoft solitaire & casual games"],
    "clipchamp" => ["microsoft clipchamp"],
    "xbox" => ["xbox", "xbox app", "xbox console companion"],
    "game-bar" => ["game bar", "xbox game bar"],
    "onedrive" => ["microsoft onedrive"],
    "microsoft-365" => ["microsoft 365", "microsoft office", "microsoft 365 (office)", "microsoft 365 copilot"],
    "word" => ["word", "microsoft word"],
    "excel" => ["microsoft excel"],
    "powerpoint" => ["powerpoint", "microsoft powerpoint"],
    "onenote" => ["microsoft onenote", "onenote for windows 10"],
    "outlook" => ["microsoft outlook", "outlook (classic)", "outlook (new)", "outlook for windows"],
    "teams" => ["microsoft teams", "microsoft teams (work or school)", "microsoft teams (personal)"],
    "whiteboard" => ["whiteboard", "microsoft whiteboard"],
    "to-do" => ["microsoft to do", "microsoft to-do"],
    "visio" => ["microsoft visio"],
    "access" => ["access", "microsoft access"],
    "publisher" => ["publisher", "microsoft publisher"],
    "project" => ["project", "microsoft project"],
    "skype" => ["skype for business", "skype for desktop", "microsoft skype"],
    "journal" => ["journal", "microsoft journal", "windows journal"],
    "movie-tv" => ["movies & tv", "films & tv", "microsoft movies & tv"],
    "weather" => ["weather", "msn weather", "microsoft weather"],
    "news" => ["microsoft news", "msn news"],
    "feedback-hub" => ["feedback hub", "windows feedback hub"],
    "paint-3d" => ["paint 3d", "microsoft paint 3d"],
    "copilot" => ["copilot", "microsoft copilot", "copilot in windows"],
    "quick-assist" => ["quick assist", "microsoft quick assist"],
    "settings" => ["settings", "windows settings"],
    "security" => ["windows security", "windows defender", "windows defender security center", "local security policy"],
    "task-manager" => ["task manager", "windows task manager"],
    "registry" => ["registry editor"],
    "control-panel" => ["control panel"],
    "run" => ["run"],
    "remote-desktop" => ["remote desktop", "remote desktop connection", "microsoft remote desktop"],
    "backup" => ["windows backup", "backup and restore (windows 7)"],
    "windows-tools" => ["windows tools", "administrative tools", "windows administrative tools"],
    "event-viewer" => ["event viewer"],
    "task-scheduler" => ["task scheduler"],
    "services" => ["services", "component services"],
    "disk-management" => ["disk management", "create and format hard disk partitions"],
    "disk-cleanup" => ["disk cleanup"],
    "defragment" => ["defragment and optimize drives"],
    "device-manager" => ["device manager"],
    "resource-monitor" => ["resource monitor", "performance monitor"],
    "system-info" => ["system information"],
    "firewall" => ["windows defender firewall", "windows defender firewall with advanced security"],
    "update" => ["windows update"],
    "user-accounts" => ["user accounts", "local users and groups"],
    "search" => ["windows search"],
    "fonts" => ["font settings", "windows font viewer"],
    "character-map" => ["character map"],
    "magnifier" => ["magnifier", "windows magnifier"],
    "narrator" => ["windows narrator"],
    "windows-terminal-linux" => ["windows subsystem for linux"],
    "visual-studio" => [
        "visual studio installer", "visual studio 2017", "visual studio 2019", "visual studio 2022",
        "visual studio 2026", "microsoft visual studio", "visual studio",
    ],
    "vs-code" => ["visual studio code", "visual studio code - insiders"],
    "power-automate" => ["power automate", "power automate desktop", "microsoft power automate"],
    "dev-home" => ["dev home"],
    "click-to-do" => ["click to do"],
    "sandbox" => ["windows sandbox"],
    "print-management" => ["print management"],
    "computer-management" => ["computer management"],
    "server" => ["hyper-v manager"],
    "recovery" => ["recovery drive", "system restore"],
    "diagnostics" => ["windows memory diagnostic", "directx diagnostic tool"],
    "encryption" => ["bitlocker", "manage bitlocker", "bitlocker drive encryption"],
    "power" => ["power options"],
    "clipboard" => ["windows clipboard", "clipboard history"],
    "notifications" => ["notification center", "windows notifications"],
    "app" => ["app installer", "windows package manager"],
    "widgets" => ["windows widgets"],
    "wiz-tools" => ["wiz tools"],
);

/// Resolves a folder name or path. Ordinary directories use the folder icon.
pub fn folder(name: &str) -> &'static str {
    let name = basename(name.trim().trim_end_matches(['\\', '/'])).to_ascii_lowercase();
    folder_name(&name).unwrap_or("folder")
}

aliases!(folder_name, FOLDER_NAMES;
    "folder-home" => ["~", "home", "userprofile"],
    "folder-user" => ["users", "profiles"],
    "folder-desktop" => ["desktop", "shell:desktop"],
    "folder-documents" => ["documents", "my documents", "shell:personal"],
    "folder-downloads" => ["downloads", "shell:downloads"],
    "folder-pictures" => ["pictures", "my pictures", "photos", "camera roll", "screenshots", "shell:my pictures"],
    "folder-music" => ["music", "my music", "shell:my music"],
    "folder-videos" => ["videos", "my videos", "movies", "shell:my video"],
    "folder-cloud" => ["onedrive", "skydrive", "icloud drive", "google drive", "dropbox", "shell:onedrive"],
    "folder-network" => ["network", "network places", "my network places", "shell:networkplacesfolder"],
    "folder-favorites" => ["favorites", "favourites", "shell:favorites"],
    "folder-library" => ["library", "libraries", "shell:libraries"],
    "folder-objects" => ["3d objects"],
    "folder-search" => ["searches", "saved searches", "search results", "shell:searches"],
    "folder-shared" => ["shared", "shared folders"],
    "folder-public" => ["public", "public share", "shell:public"],
    "folder-locked" => ["personal vault"],
    "folder-archive" => ["archive", "archives"],
    "folder-code" => ["src", "source", "code", "repos", "repositories"],
    "folder-temp" => ["temp", "tmp", "cache"],
    "folder-apps" => ["applications", "program files", "program files (x86)", "windowsapps", "shell:appsfolder"],
    "folder-games" => ["games", "saved games", "shell:savedgames"],
    "folder-backup" => ["backup", "backups", "filehistory", "windowsimagebackup"],
);

/// Resolves a file name or path by its extension, with exact matches for
/// conventional names such as `Dockerfile` and `.gitignore`.
pub fn file(name: &str) -> &'static str {
    let name = basename(name).to_ascii_lowercase();
    named_file(&name)
        .or_else(|| file_extension(name.rsplit_once('.')?.1))
        .unwrap_or("file")
}

aliases!(named_file, FILE_NAMES;
    "file-text" => ["authors", "changelog", "copying", "license", "notice", "readme"],
    "file-code" => ["cmakelists.txt", "dockerfile", "gnumakefile", "makefile", "rakefile"],
    "file-config" => [
        ".editorconfig", ".env", ".gitattributes", ".gitconfig", ".gitignore", ".gitmodules",
        ".npmrc", ".vimrc", "cargo.lock", "desktop.ini",
    ],
);

aliases!(file_extension, FILE_EXTENSIONS;
    "file-text" => ["log", "markdown", "md", "rst", "text", "txt"],
    "file-document" => ["doc", "docm", "docx", "dot", "dotm", "dotx", "epub", "mobi", "odt", "rtf", "tex", "wps"],
    "file-pdf" => ["pdf"],
    "file-spreadsheet" => ["csv", "numbers", "ods", "ots", "tsv", "xls", "xlsb", "xlsm", "xlsx", "xlt", "xltm", "xltx"],
    "file-presentation" => ["key", "odp", "pot", "potm", "potx", "pps", "ppsm", "ppsx", "ppt", "pptm", "pptx"],
    "file-image" => [
        "arw", "avif", "bmp", "cr2", "cr3", "dng", "gif", "heic", "heif", "ico", "jfif", "jpe", "jpeg",
        "jpg", "nef", "orf", "png", "psd", "raf", "raw", "rw2", "tif", "tiff", "webp",
    ],
    "file-audio" => [
        "aac", "aif", "aiff", "alac", "amr", "ape", "flac", "m4a", "m4b", "mid", "midi", "mp3", "oga",
        "ogg", "opus", "wav", "wma",
    ],
    "file-video" => [
        "3gp", "asf", "avi", "flv", "m2ts", "m4v", "mkv", "mov", "mp4", "mpe", "mpeg", "mpg",
        "mpv", "ogv", "vob", "webm", "wmv",
    ],
    "file-archive" => ["7z", "bz2", "cab", "gz", "jar", "lz", "lz4", "rar", "tar", "tbz", "tbz2", "tgz", "txz", "xz", "zip", "zst"],
    "file-shortcut" => ["desktop", "lnk", "url", "website", "webloc"],
    "file-code" => [
        "asm", "c", "cc", "cpp", "cs", "csproj", "cts", "dart", "fs", "go", "h", "hpp", "hs", "inl",
        "java", "js", "jsx", "kt", "lua", "mjs", "mts", "php", "psm1", "py", "r", "rb", "rs",
        "sln", "svelte", "swift", "ts", "tsx", "vb", "vue", "zig",
    ],
    "file-html" => ["htm", "html", "xhtml"],
    "file-css" => ["css", "less", "sass", "scss"],
    "file-json" => ["geojson", "json", "jsonc", "jsonl", "ndjson", "webmanifest"],
    "file-terminal" => ["bash", "bat", "cmd", "fish", "ps1", "sh", "terminal", "zsh"],
    "file-font" => ["eot", "fon", "otf", "ttc", "ttf", "woff", "woff2"],
    "file-installer" => ["apk", "appinstaller", "appx", "appxbundle", "deb", "msi", "msix", "msixbundle", "msp", "pkg", "rpm"],
    "file-executable" => ["appimage", "com", "cpl", "dll", "dylib", "exe", "scr", "so", "sys"],
    "file-disk-image" => ["bin", "cue", "dmg", "img", "iso", "qcow2", "vhd", "vhdx", "vmdk"],
    "file-database" => ["accdb", "db", "db3", "mdb", "parquet", "sql", "sqlite", "sqlite3"],
    "file-config" => ["cfg", "conf", "cnf", "env", "ini", "plist", "properties", "reg", "toml", "xml", "yaml", "yml"],
    "file-certificate" => ["cer", "crt", "der", "p12", "p7b", "pem", "pfx"],
    "file-calendar" => ["ical", "ics", "ifb", "vcs"],
    "file-vector" => ["ai", "cdr", "emf", "eps", "odg", "svg", "svgz", "wmf"],
);

/// Looks up the icon for a Windows `SHSTOCKICONID`.
/// Unknown IDs and the `SIID_MAX_ICONS` sentinel yield `None`.
pub fn stock(id: i32) -> Option<&'static str> {
    // Values match the Windows SDK's SHSTOCKICONID enum. Keep these literals
    // here so this crate can resolve stock icons on every target.
    let slug = match id {
        0 | 30 => "file",                                           // DOCNOASSOC, SLOWFILE
        1 | 83 => "file-document",                                  // DOCASSOC, RENAME
        2 | 82 => "app",                                            // APPLICATION, SOFTWARE
        3 | 75 | 76 => "folder",      // FOLDER, FOLDERBACK, FOLDERFRONT
        4 => "folder-open",           // FOLDEROPEN
        5 | 6 => "floppy-drive",      // DRIVE525, DRIVE35
        7 => "removable-drive",       // DRIVEREMOVE
        8 | 58 | 140 => "hard-drive", // DRIVEFIXED, DRIVEUNKNOWN, CLUSTEREDDRIVE
        9 => "network-drive",         // DRIVENET
        10 => "network-offline",      // DRIVENETDISABLED
        11 | 59 | 132 | 133 => "optical-drive", // DRIVECD, DRIVEDVD, DRIVEHDDVD, DRIVEBD
        12 => "ram",                  // DRIVERAM
        13 | 104 => "internet",       // WORLD, INTERNET
        15 => "server",               // SERVER
        16 | 50 | 54 => "printer",    // PRINTER, PRINTERNET, PRINTERFILE
        17 | 103 => "network",        // MYNETWORK, NETWORKCONNECT
        22 => "search",               // FIND
        23 => "help",                 // HELP
        28 | 51 => "folder-shared",   // SHARE, SERVERSHARE
        29 => "file-shortcut",        // LINK
        31 | 84 => "recycle-bin-empty", // RECYCLER, DELETE
        32 => "recycle-bin-full",     // RECYCLERFULL
        40 | 65 | 85 => "audio-disc", // MEDIACDAUDIO, MEDIACDAUDIOPLUS, MEDIAAUDIODVD
        47 => "lock",                 // LOCK
        49 => "folder-search",        // AUTOLIST
        52 | 53 => "fax",             // PRINTERFAX, PRINTERFAXNET
        55 | 57 | 74 => "folder-library", // STACK, STUFFEDFOLDER, MIXEDFILES
        56 | 66..=70 | 87 | 91 => "cd-disc", // CD, SVCD and VCD media
        60..=64 | 86 | 88..=90 | 92 | 93 | 134..=139 => "dvd-disc", // DVD, HD-DVD and Blu-ray media
        71 => "folder-music",         // AUDIOFILES
        72 => "folder-pictures",      // IMAGEFILES
        73 => "folder-videos",        // VIDEOFILES
        77 => "uac-shield",           // SHIELD
        78 => "warning",              // WARNING
        79 => "info",                 // INFO
        80 => "error",                // ERROR
        81 => "key",                  // KEY
        94 => "computer",             // DESKTOPPC
        95 => "laptop",               // MOBILEPC
        96 => "user-accounts",        // USERS
        97 | 98 => "memory-card",     // MEDIASMARTMEDIA, MEDIACOMPACTFLASH
        99 => "phone",                // DEVICECELLPHONE
        100 => "camera",              // DEVICECAMERA
        101 => "video-camera",        // DEVICEVIDEOCAMERA
        102 => "media-player",        // DEVICEAUDIOPLAYER
        105 => "file-archive",        // ZIPFILE
        106 => "settings",            // SETTINGS
        _ => return None,
    };
    Some(slug)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn app_aliases_use_exact_windows_identities() {
        for (input, expected) in [
            ("explorer", "explorer"),
            (r#" "C:\Windows\EXPLORER.exe" "#, "explorer"),
            (r"C:\ProgramData\Start Menu\File Explorer.LNK", "explorer"),
            ("Notepad.exe", "notepad"),
            ("Microsoft.WindowsNotepad_8wekyb3d8bbwe!App", "notepad"),
            (
                r"Shell:AppsFolder\Microsoft.WindowsCalculator_8wekyb3d8bbwe!App",
                "calculator",
            ),
            (
                "Microsoft.WindowsCommunicationsApps_8wekyb3d8bbwe!Microsoft.WindowsLive.Mail",
                "mail",
            ),
            (
                "Microsoft.WindowsCommunicationsApps_8wekyb3d8bbwe!Microsoft.WindowsLive.Calendar",
                "calendar",
            ),
            (
                "MicrosoftWindows.Client.CBS_cw5n1h2txyewy!WindowsBackup",
                "backup",
            ),
            ("Microsoft.Windows.ControlPanel", "control-panel"),
            ("Microsoft.Office.WINWORD.EXE.15", "word"),
            (r"C:\Windows\System32\eventvwr.msc", "event-viewer"),
            (r#" "C:\Program Files\Wiz\SpaceWiz.EXE" "#, "spacewiz"),
            (r"C:\Wiz\zipwiz-desktop.exe", "zipwiz"),
            (r"C:\Wiz\ExeWiz.exe", "exewiz"),
            ("ewiz.exe", "exewiz"),
            ("SearchWiz.lnk", "searchwiz"),
            ("Wiz Tools.lnk", "wiz-tools"),
        ] {
            assert_eq!(app(input), Some(expected), "{input}");
        }
        for input in [
            "",
            "Firefox.exe",
            "LibreOffice Writer",
            "Microsoft AutoUpdate Manager",
            "Notepad++.exe",
            "My Calculator.lnk",
            "Camera.exe",
            "word.exe",
            "custom-spacewiz.exe",
            "Microsoft.WindowsCalculator_xxxxx!App",
            r"shell:AppsFolder\Microsoft.WindowsCalculator_8wekyb3d8bbwe!OtherApp",
            r"shell:AppsFolder\UnrelatedPublisher.App_8wekyb3d8bbwe!App\explorer.exe",
        ] {
            assert_eq!(app(input), None, "{input}");
        }
    }

    #[test]
    fn file_and_folder_icons_use_the_last_path_component() {
        assert_eq!(folder(r"C:\Users\demo\Downloads\"), "folder-downloads");
        assert_eq!(folder("/home/demo/Pictures/"), "folder-pictures");
        assert_eq!(folder(r"C:\Users\demo\Downloads\Other"), "folder");
        assert_eq!(folder(r"C:\"), "folder");
        assert_eq!(file(r"C:\Data\BUDGET.XLSX"), "file-spreadsheet");
        assert_eq!(file("/home/demo/.gitignore"), "file-config");
        assert_eq!(file("Dockerfile"), "file-code");
        assert_eq!(file("Archive.TAR.GZ"), "file-archive");
        assert_eq!(file("File Explorer.LNK"), "file-shortcut");
        assert_eq!(file(".PDF"), "file-pdf");
        assert_eq!(file("C:/early.zip/unknown"), "file");
        assert_eq!(file("document.unregistered"), "file");
        assert_eq!(file(""), "file");
    }

    #[test]
    fn stock_icons_use_windows_sdk_values() {
        for (id, icon) in [
            (0, "file"),
            (2, "app"),
            (3, "folder"),
            (4, "folder-open"),
            (8, "hard-drive"),
            (10, "network-offline"),
            (13, "internet"),
            (16, "printer"),
            (31, "recycle-bin-empty"),
            (32, "recycle-bin-full"),
            (77, "uac-shield"),
            (95, "laptop"),
            (105, "file-archive"),
            (106, "settings"),
        ] {
            assert_eq!(stock(id), Some(icon), "stock ID {id}");
        }
        for id in [-1, 14, 109, 141, 181, i32::MAX] {
            assert_eq!(stock(id), None, "stock ID {id}");
        }
        assert_eq!((0..181).filter_map(stock).count(), 93);
    }

    #[test]
    fn aliases_are_unique_normalized_and_use_catalog_icons() {
        for table in [
            APP_IDS,
            EXECUTABLES,
            APP_LABELS,
            FOLDER_NAMES,
            FILE_NAMES,
            FILE_EXTENSIONS,
        ] {
            let mut seen = HashSet::new();
            for &(slug, aliases) in table {
                assert!(crate::svg(slug).is_some(), "unregistered slug {slug}");
                for &alias in aliases {
                    assert_eq!(alias, alias.trim().to_ascii_lowercase());
                    assert!(seen.insert(alias), "duplicate alias {alias}");
                }
            }
        }

        for table in [APP_IDS, EXECUTABLES, APP_LABELS] {
            for &(slug, aliases) in table {
                for alias in aliases {
                    assert_eq!(app(alias), Some(slug), "{alias}");
                }
            }
        }
        for slug in (0..181).filter_map(stock).chain([folder(""), file("")]) {
            assert!(crate::svg(slug).is_some(), "unregistered slug {slug}");
        }
    }
}
