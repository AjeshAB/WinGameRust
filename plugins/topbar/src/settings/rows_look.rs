//! Bar settings rows: colours, transparency and dimming (section 0).

use super::*;

/// The theme and colours are picked in WinRust Settings. Tests walk every row, whatever this computer has installed.
pub(super) fn in_settings() -> bool {
    !cfg!(test) && crate::winrust_settings().is_some()
}

/// The sections' names: without the theme and colours, the first one says what is left in it.
pub(super) fn named(mut all: [(&'static str, &'static str, &'static str); 11]) -> [(&'static str, &'static str, &'static str); 11] {
    if in_settings() {
        all[0].1 = t!("Прозрачность и затемнение", "Transparency and dimming", ar: "الشفافية والتعتيم", ja: "透明度と減光", pt: "Transparência e escurecimento", zh: "透明与变暗", es: "Transparencia y atenuación", de: "Transparenz und Abdunkeln", fr: "Transparence et assombrissement", tr: "Saydamlık ve karartma", tw: "透明與變暗", ko: "투명도 및 어둡게", uk: "Прозорість і затемнення", pl: "Przezroczystość i przyciemnianie");
        all[0].2 = "";
    }
    all
}

pub(super) unsafe fn theme_rows() -> Vec<Row> {
    use i18n::style as st;
    // where WinRust Settings is installed its Personalization picks the theme and colours; the bar alone keeps them here
    let own = !in_settings();
    let mut v: Vec<Row> = Vec::new();
    if own {
        v.push(head(t!("Цвета поверх темы", "Colors on top of the theme", ar: "الألوان فوق السمة", ja: "テーマの上に適用する色", pt: "Cores sobre o tema", zh: "在主题之上的颜色", es: "Colores sobre el tema", de: "Farben über dem Design", fr: "Couleurs personnalisées par-dessus le thème", tr: "Temanın üstüne renk ekle", tw: "覆蓋於佈景主題上的色彩", ko: "테마 색상 사용자 지정", uk: "Кольори поверх теми", pl: "Kolory nałożone na motyw")));
        let names = [
            t!("Фон", "Background", ar: "الخلفية", ja: "背景", pt: "Fundo", zh: "背景", es: "Fondo", de: "Hintergrund", fr: "Arrière-plan", tr: "Arka plan", tw: "背景", ko: "배경", uk: "Тло", pl: "Tło"),
            t!("Линии и рамки", "Lines and borders", ar: "الخطوط والحدود", ja: "線と枠", pt: "Linhas e bordas", zh: "线条与边框", es: "Líneas y bordes", de: "Linien und Rahmen", fr: "Lignes et bordures", tr: "Çizgiler ve kenarlıklar", tw: "線條與邊框", ko: "선 및 테두리", uk: "Лінії та рамки", pl: "Linie i obramowania"),
            t!("Наведение", "Hover", ar: "عند التمرير", ja: "ホバー", pt: "Passar o mouse", zh: "悬停", es: "Al pasar el puntero", fr: "Survol", tr: "Üzerine gelince", tw: "滑鼠停留時", ko: "마우스를 올렸을 때", uk: "Наведення", de: "Darüberfahren", pl: "Najechanie"),
            t!("Нажатие и выбранное", "Pressed and selected", ar: "مضغوط ومحدد", ja: "押下中と選択中", pt: "Pressionado e selecionado", zh: "按下和选中", es: "Presionado y seleccionado", de: "Gedrückt und ausgewählt", fr: "Enfoncé et sélectionné", tr: "Basılı ve seçili", tw: "按下與選取", ko: "눌림 및 선택", uk: "Натиснуте та вибране", pl: "Naciśnięte i wybrane"),
            t!("Акцент", "Accent", ar: "لون التمييز", ja: "アクセント", pt: "Destaque", zh: "强调色", es: "Énfasis", de: "Akzent", fr: "Accentuation", tr: "Vurgu", tw: "強調色", ko: "강조색", uk: "Акцент", pl: "Akcent"),
            t!("Текст", "Text", ar: "النص", ja: "テキスト", pt: "Texto", zh: "文本", es: "Texto", fr: "Texte", tr: "Metin", tw: "文字", ko: "글자 크기", uk: "Текст", de: "Text", pl: "Tekst"),
            t!("Второстепенный текст", "Secondary text", ar: "النص الثانوي", ja: "補助テキスト", pt: "Texto secundário", zh: "次要文本", es: "Texto secundario", de: "Sekundärer Text", fr: "Texte secondaire", tr: "İkincil metin", tw: "次要文字", ko: "보조 텍스트", uk: "Другорядний текст", pl: "Tekst pomocniczy"),
            t!("Значки", "Icons", ar: "الأيقونات", ja: "アイコン", pt: "Ícones", zh: "图标", cs: "Ikony", es: "Iconos", de: "Symbole", fr: "Icônes", tr: "Simgeler", tw: "圖示", ko: "아이콘", uk: "Значки", pl: "Ikony"),
        ];
        let cur = st::custom_colors().unwrap_or([u32::MAX; 8]);
        let p = st::pal();
        let now = [p.bg, p.line, p.hover, p.active, p.accent, p.text, p.dim, st::icon_ink()]; // what is shown now: the dialog starts there
        for (i, n) in names.into_iter().enumerate() {
            let mine = if cur[i] != u32::MAX { t!("свой", "custom", ar: "مخصص", ja: "カスタム", pt: "personalizada", zh: "自定义", es: "personalizado", de: "benutzerdefiniert", fr: "personnalisé", tr: "özel", tw: "自訂", ko: "사용자 지정", uk: "власний", pl: "własny") } else { "" };
            v.push(Row::new(n, Kind::Action, move |_| pick_color(i, now[i])).swatch(now[i]).hint(mine));
        }
        v.push(Row::new(t!("Вернуть цвета темы", "Back to the theme's colors", ar: "العودة إلى ألوان السمة", ja: "テーマの色に戻す", pt: "Voltar às cores do tema", zh: "恢复主题颜色", es: "Volver a los colores del tema", de: "Zurück zu den Farben des Designs", fr: "Rétablir les couleurs du thème", tr: "Temanın renklerine dön", tw: "還原為佈景主題色彩", ko: "테마 색상으로 되돌리기", uk: "Повернути кольори теми", pl: "Wróć do kolorów motywu"), Kind::Danger, |_| {
            st::reset_custom();
            relook(false);
        }));
    } else {
        v.clear();
    }
    v.push(head(t!("Прозрачность", "Transparency", ar: "الشفافية", ja: "透明度", pt: "Transparência", zh: "透明度", es: "Transparencia", de: "Transparenz", fr: "Transparence", tr: "Saydamlık", tw: "透明度", ko: "투명도", uk: "Прозорість", pl: "Przezroczystość")));
    let opts: Vec<_> = st::OPACITIES.into_iter().map(|v| (v, pct(v))).collect();
    v.push(choice(t!("Непрозрачность панели", "Bar opacity", ar: "عتامة الشريط", ja: "バーの不透明度", pt: "Opacidade da barra", zh: "任务栏不透明度", es: "Opacidad de la barra", de: "Deckkraft der Leiste", fr: "Opacité de la barre", tr: "Çubuk opaklığı", tw: "工作列不透明度", ko: "작업 표시줄 불투명도", uk: "Непрозорість панелі", pl: "Krycie paska"), &opts, st::bar_opacity(), |v| {
        st::set_bar_opacity(v);
        relook(false);
    }));
    v.push(toggle(t!("Непрозрачная панель при развёрнутом окне", "Opaque when a window is maximized", ar: "معتمة عند تكبير نافذة", ja: "ウィンドウ最大化時は不透明にする", pt: "Opaca com janela maximizada", zh: "窗口最大化时不透明", cs: "Neprůhledná při maximalizovaném okně", es: "Opaca al maximizar una ventana", de: "Deckend bei maximiertem Fenster", fr: "Opaque lorsqu’une fenêtre est agrandie", tr: "Pencere ekranı kapladığında opak", tw: "視窗最大化時不透明", ko: "창이 최대화되면 불투명하게", uk: "Непрозора панель при розгорнутому вікні", pl: "Nieprzezroczysty przy zmaksymalizowanym oknie"), opt(Opt::OpaqueMaximized) != 0, || {
        flip(Opt::OpaqueMaximized);
        relook(false);
        second::invalidate();
    }).hint(t!("Панель становится полностью непрозрачной, пока на её мониторе развёрнуто окно", "Turns the bar fully opaque while a window is maximized on its monitor", ar: "يجعل الشريط معتمًا بالكامل عند تكبير نافذة على شاشته", ja: "そのモニターでウィンドウが最大化されている間、バーを完全に不透明にします", pt: "Torna a barra totalmente opaca enquanto uma janela estiver maximizada no monitor", zh: "当该显示器上有窗口最大化时，任务栏变为完全不透明", cs: "Při maximalizovaném okně na daném monitoru je panel zcela neprůhledný", es: "Hace la barra totalmente opaca mientras haya una ventana maximizada en ese monitor", de: "Macht die Leiste vollständig deckend, solange auf diesem Monitor ein Fenster maximiert ist", fr: "Rend la barre totalement opaque tant qu’une fenêtre est agrandie sur cet écran", tr: "Bu ekranda bir pencere ekranı kapladığında çubuğu tamamen opak yapar", tw: "當該顯示器上有視窗最大化時，工作列變為完全不透明", ko: "해당 모니터에서 창이 최대화되어 있는 동안 작업 표시줄을 완전히 불투명하게 표시합니다", uk: "Робить панель повністю непрозорою, доки на її моніторі розгорнуте вікно", pl: "Czyni pasek w pełni nieprzezroczystym, gdy na tym monitorze jest zmaksymalizowane okno")));
    v.push(toggle(t!("Прозрачный фон превью окон", "Transparent preview background", ja: "プレビューの背景を透過", pt: "Fundo transparente nas prévias", zh: "透明预览背景", es: "Fondo transparente de la vista previa", tw: "視窗預覽透明背景", uk: "Прозорий фон попереднього перегляду вікон", ar: "خلفية معاينة شفافة", fr: "Fond transparent des aperçus", de: "Transparenter Hintergrund der Vorschau", tr: "Saydam önizleme arka planı", pl: "Przezroczyste tło podglądu"), opt(Opt::PreviewGlass) != 0, || flip(Opt::PreviewGlass)));
    v.push(toggle(t!("Плоская панель", "Flat bar", ja: "フラットなタスクバー", pt: "Barra plana", zh: "扁平任务栏", cs: "Plochý panel", es: "Barra plana", de: "Flache Leiste", fr: "Barre plate", tr: "Düz çubuk", tw: "平面工作列", ko: "평면 작업 표시줄", uk: "Пласка панель", ar: "شريط مسطح", pl: "Płaski pasek"), opt(Opt::FlatBar) != 0, || {
        flip(Opt::FlatBar);
        relook(false);
        second::invalidate();
    }).hint(t!("Без полоски и подсветки у края", "No edge line or glow", ja: "縁の線と光沢なし", pt: "Sem linha nem brilho na borda", zh: "无边缘线条和光泽", cs: "Bez linky a záře u okraje", es: "Sin línea ni brillo en el borde", de: "Ohne Kantenlinie und Schimmer", fr: "Sans ligne ni reflet sur le bord", tr: "Kenar çizgisi ve parıltı olmadan", tw: "無邊緣線條與光澤", ko: "가장자리 선과 광택 없음", uk: "Без смужки й підсвічування біля краю", ar: "بلا خط حافة أو توهج", pl: "Bez linii i poświaty na krawędzi")));
    v.push(toggle(t!("Скрыть линию перед областью уведомлений", "Hide the line before the tray", ar: "إخفاء الخط قبل علبة النظام", ja: "トレイの前の線を隠す", pt: "Ocultar a linha antes da bandeja", zh: "隐藏托盘前的分隔线", cs: "Skrýt čáru před oznamovací oblastí", es: "Ocultar la línea antes de la bandeja", de: "Linie vor dem Infobereich ausblenden", fr: "Masquer le trait avant la zone de notification", tr: "Tepsiden önceki çizgiyi gizle", tw: "隱藏系統匣前的分隔線", ko: "트레이 앞의 선 숨기기", uk: "Приховати лінію перед областю сповіщень", pl: "Ukryj linię przed zasobnikiem"), opt(Opt::NoTrayLine) != 0, || {
        flip(Opt::NoTrayLine);
        relook(false);
        second::invalidate();
    }).hint(t!("Убирает тонкую линию между кнопками программ и значками в трее", "Removes the thin line between the app buttons and the tray icons", ar: "يزيل الخط الرفيع بين أزرار التطبيقات وأيقونات علبة النظام", ja: "アプリのボタンとトレイ アイコンの間の細い線を消します", pt: "Remove a linha fina entre os botões dos aplicativos e os ícones da bandeja", zh: "移除应用按钮与托盘图标之间的细线", cs: "Odstraní tenkou čáru mezi tlačítky aplikací a ikonami v oznamovací oblasti", es: "Quita la línea fina entre los botones de las apps y los iconos de la bandeja", de: "Entfernt die feine Linie zwischen den App-Schaltflächen und den Symbolen im Infobereich", fr: "Retire le trait fin entre les boutons des applications et les icônes de la zone de notification", tr: "Uygulama düğmeleri ile tepsi simgeleri arasındaki ince çizgiyi kaldırır", tw: "移除應用程式按鈕與系統匣圖示之間的細線", ko: "앱 버튼과 트레이 아이콘 사이의 가는 선을 없앱니다", uk: "Прибирає тонку лінію між кнопками програм і значками в треї", pl: "Usuwa cienką linię między przyciskami aplikacji a ikonami w zasobniku")));
    v.push(head(t!("Затемнение", "Dimming", ja: "減光", pt: "Escurecimento", zh: "自动变暗", cs: "Ztmavení", es: "Atenuación", de: "Abdunkeln", fr: "Assombrissement", tr: "Karartma", tw: "閒置變暗", ko: "어둡게 하기", uk: "Затемнення", ar: "التعتيم", pl: "Przyciemnianie")));
    v.push(toggle(t!("Затемнять панель при простое", "Dim the taskbar when idle", ja: "アイドル時にタスクバーを暗くする", pt: "Escurecer a barra quando ociosa", zh: "空闲时调暗任务栏", cs: "Ztmavit panel při nečinnosti", es: "Atenuar la barra cuando está inactiva", de: "Leiste im Leerlauf abdunkeln", fr: "Assombrir la barre inactive", tr: "Boştayken çubuğu karart", tw: "閒置時調暗工作列", ko: "유휴 상태에서 작업 표시줄 어둡게 하기", uk: "Затемнювати панель під час простою", ar: "تعتيم شريط المهام عند الخمول", pl: "Przyciemniaj pasek zadań w bezczynności"), crate::dim::enabled(), || {
        flip(Opt::DimIdle);
        relook(false);
    }).hint(t!("Снижает выгорание OLED; возвращается при наведении и открытии меню", "Helps prevent OLED burn-in; reveals on hover and open flyouts", ar: "يساعد على منع احتراق OLED؛ يظهر عند التمرير وفتح النوافذ المنبثقة", ja: "OLED の焼き付きを抑え、ホバーやメニュー表示で元に戻ります", pt: "Ajuda a evitar burn-in em OLED; volta ao passar o mouse e abrir menus", zh: "减少 OLED 烧屏；悬停或打开菜单时恢复亮度", cs: "Omezuje vypalování OLED; rozjasní se při najetí myší nebo otevření nabídky", es: "Ayuda a evitar el quemado en OLED; se ilumina al pasar el ratón y abrir menús", de: "Schont OLED-Displays; hellt sich beim Zeigen und Öffnen von Menüs auf", fr: "Limite le marquage OLED ; s'éclaircit au survol et à l'ouverture des menus", tr: "OLED yanmasını azaltır; üzerine gelince ve menüler açılınca aydınlanır", tw: "減少 OLED 烙印；游標懸停或開啟選單時恢復亮度", ko: "OLED 번인을 줄이고 마우스를 올리거나 메뉴를 열면 밝아집니다", uk: "Зменшує вигоряння OLED; відновлюється під час наведення та відкриття меню", pl: "Pomaga zapobiegać wypalaniu OLED; rozjaśnia się po najechaniu i przy otwartych panelach")));
    let strengths: Vec<(u32, String)> = crate::dim::STRENGTH_CHOICES.into_iter().map(|s| (s, pct(s))).collect();
    v.push(choice(t!("Степень затемнения", "Dim strength", ar: "قوة التعتيم", ja: "減光の強さ", pt: "Intensidade do escurecimento", zh: "变暗强度", cs: "Síla ztmavení", es: "Intensidad de atenuación", de: "Abdunklungsstärke", fr: "Intensité d'assombrissement", tr: "Karartma gücü", tw: "變暗強度", ko: "어둡기 강도", uk: "Ступінь затемнення", pl: "Siła przyciemnienia"), &strengths, crate::dim::strength(), |s| {
        crate::set_opt(Opt::DimStrength, if s == crate::dim::DEFAULT_STRENGTH { 0 } else { s });
    }));
    let delays: Vec<(u32, String)> = crate::dim::DELAY_CHOICES
        .into_iter()
        .map(|(opt_v, ms)| {
            let label = if ms == 0 {
                t!("Сразу", "Immediately", ar: "فورًا", ja: "すぐ", pt: "Imediatamente", zh: "立即", cs: "Ihned", es: "Al instante", de: "Sofort", fr: "Immédiatement", tr: "Hemen", tw: "立即", ko: "즉시", uk: "Одразу", pl: "Od razu").to_string()
            } else {
                tf!("{} с", "{} s", ar: "{} ثانية", ja: "{} 秒", pt: "{} s", zh: "{} 秒", cs: "{} s", es: "{} s", de: "{} s", fr: "{} s", tr: "{} sn", tw: "{} 秒", ko: "{}초", uk: "{} с", pl: "{} s", ms as f32 / 1000.0)
            };
            (opt_v, label)
        })
        .collect();
    v.push(choice(t!("Затемнять после ухода курсора", "Dim after the mouse leaves", ar: "التعتيم بعد مغادرة الماوس", ja: "ポインターが離れてから暗くするまで", pt: "Escurecer após o mouse sair", zh: "鼠标离开后延迟变暗", cs: "Ztmavit po opuštění myší", es: "Atenuar al retirar el ratón", de: "Nach Verlassen mit der Maus abdunkeln", fr: "Assombrir après le départ du curseur", tr: "Fare ayrıldıktan sonra karart", tw: "滑鼠離開後延遲變暗", ko: "마우스가 떠난 후 어둡게 하기", uk: "Затемнювати після відходу курсора", pl: "Przyciemnij po odsunięciu myszy"), &delays, crate::dim::delay_opt(), |opt_v| {
        crate::set_opt(Opt::DimDelay, opt_v);
    }));
    if let Some(exe) = crate::winrust_settings() {
        v.push(head("WinRust"));
        v.push(Row::new(crate::tip_text(crate::GEAR), Kind::Action, move |_| _ = i18n::launch::program(&exe.to_string_lossy())));
    }
    v
}
