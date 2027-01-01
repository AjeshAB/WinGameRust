//! rust-settings: the desktop background's picture, on every display or on one of them.
use super::*;
use std::{path::{Path, PathBuf}, sync::atomic::{AtomicUsize, Ordering::Relaxed}, time::SystemTime};
use winrust_common::{live_wallpaper::{self, displays}, wallpaper};

static SCREEN: AtomicUsize = AtomicUsize::new(0); // the nth display, 0 = all of them; a download sets its picture from a thread

/// The entry of the list (the displays, then "All displays") for the display `n`.
fn entry(n: usize, displays: usize) -> usize {
    if n == 0 || n > displays { displays } else { n - 1 }
}

/// The display for the entry `i` of the list.
fn display(i: usize, displays: usize) -> usize {
    if i < displays { i + 1 } else { 0 }
}

pub fn choices() -> (Vec<String>, Option<usize>) {
    let shown = displays();
    let word = t!("Экран", "Display", ar: "العرض", ja: "ディスプレイ", pt: "Tela", zh: "显示器", es: "Pantalla", de: "Bildschirm", fr: "Écran", tr: "Ekran", tw: "顯示器", ko: "디스플레이", uk: "Екран", pl: "Ekran");
    let main = t!("основной", "main", ar: "رئيسية", ja: "メイン", pt: "principal", zh: "主", es: "principal", de: "Hauptbildschirm", fr: "principal", tr: "ana", tw: "主要", ko: "주", uk: "основний", pl: "główny");
    let mut list: Vec<String> = shown.iter().enumerate().map(|(i, d)| {
        let (l, t, r, b) = d.rect;
        format!("{word} {} — {} × {}{}", i + 1, r - l, b - t, if (l, t) == (0, 0) { format!(" ({main})") } else { String::new() })
    }).collect();
    list.push(t!("Все экраны", "All displays", ar: "جميع الشاشات", ja: "すべてのディスプレイ", pt: "Todas as telas", zh: "所有显示器", es: "Todas las pantallas", de: "Alle Bildschirme", fr: "Tous les écrans", tr: "Tüm ekranlar", tw: "所有顯示器", ko: "모든 디스플레이", uk: "Усі екрани", pl: "Wszystkie ekrany").into());
    (list, Some(entry(SCREEN.load(Relaxed), shown.len())))
}

pub fn pick(i: usize) {
    SCREEN.store(display(i, displays().len()), Relaxed);
}

pub fn next() {
    SCREEN.store((SCREEN.load(Relaxed) + 1) % (displays().len() + 1), Relaxed);
}

fn text() -> String {
    let (mut list, cur) = choices();
    cur.filter(|&i| i < list.len()).map(|i| list.swap_remove(i)).unwrap_or_default()
}

/// Which display the rows below act on (a picture, a color, a link); no row with a single display.
pub fn row() -> Option<Row> {
    (displays().len() > 1).then(|| Row::Cycle(t!("Экран", "Display", ja: "ディスプレイ", pt: "Tela", zh: "显示器", es: "Pantalla", de: "Bildschirm", fr: "Écran", tr: "Ekran", tw: "顯示器", ko: "디스플레이", uk: "Екран", ar: "الشاشة", pl: "Ekran").into(), text, Op::PictureScreen))
}

/// Localized name of a static wallpaper fit mode.
pub fn fit_label(fit: wallpaper::Fit) -> &'static str {
    use wallpaper::Fit;
    match fit {
        Fit::Fill => t!("Заполнение", "Fill", ar: "ملء", ja: "画面に合わせる", pt: "Preencher", zh: "填充", cs: "Vyplnit", es: "Rellenar", de: "Ausfüllen", fr: "Remplir", tr: "Doldur", tw: "填滿", ko: "채우기", uk: "Заповнення", pl: "Wypełnij"),
        Fit::Fit => t!("По размеру", "Fit", ar: "ملاءمة", ja: "全体を表示", pt: "Ajustar", zh: "适应", cs: "Přizpůsobit", es: "Ajustar", de: "Anpassen", fr: "Ajuster", tr: "Sığdır", tw: "符合", ko: "맞춤", uk: "Умістити", pl: "Dopasuj"),
        Fit::Stretch => t!("Растянуть", "Stretch", ar: "تمديد", ja: "拡大して表示", pt: "Ampliar", zh: "拉伸", cs: "Roztáhnout", es: "Expandir", de: "Strecken", fr: "Étirer", tr: "Uzat", tw: "延展", ko: "확대", uk: "Розтягнути", pl: "Rozciągnij"),
        Fit::Tile => t!("Замостить", "Tile", ar: "تجانب", ja: "並べて表示", pt: "Lado a lado", zh: "平铺", cs: "Vedle sebe", es: "Mosaico", de: "Kachel", fr: "Mosaïque", tr: "Döşe", tw: "並排", ko: "바둑판식 배열", uk: "Плиткою", pl: "Sąsiadująco"),
        Fit::Center => t!("По центру", "Center", ar: "توسيط", ja: "中央に表示", pt: "Centralizar", zh: "居中", cs: "Na střed", es: "Centro", de: "Zentriert", fr: "Centrer", tr: "Ortala", tw: "置中", ko: "가운데", uk: "По центру", pl: "Do środka"),
        Fit::Span => t!("Расширение", "Span", ar: "توزيع", ja: "スパン", pt: "Estender", zh: "跨区", cs: "Rozpětí", es: "Distribuir", de: "Verteilen", fr: "Étendre", tr: "Yay", tw: "跨距", ko: "스팬", uk: "Розширення", pl: "Rozłóż na ekrany"),
    }
}

/// The six wallpaper fit choices and the index of the current one.
pub fn fit_choices() -> (Vec<String>, Option<usize>) {
    let cur = wallpaper::fit();
    (wallpaper::Fit::ALL.iter().map(|&f| fit_label(f).to_string()).collect(), wallpaper::Fit::ALL.iter().position(|&f| f == cur))
}

fn fit_text() -> String {
    fit_label(wallpaper::fit()).into()
}

/// Applies entry `i` of `fit_choices()`.
pub fn pick_fit(i: usize) -> bool {
    wallpaper::Fit::ALL.get(i).is_some_and(|&f| wallpaper::set_fit(f))
}

/// The wallpaper fit picker row on the Wallpapers page.
pub fn fit_row() -> Row {
    Row::Cycle(t!("Положение", "Choose a fit", ar: "اختيار ملاءمة", ja: "調整方法を選ぶ", pt: "Escolher um ajuste", zh: "选择契合度", cs: "Zvolit přizpůsobení", es: "Elegir un ajuste", de: "Anpassung auswählen", fr: "Choisir un ajustement", tr: "Bir uyum seç", tw: "選擇顯示方式", ko: "맞춤 선택", uk: "Розміщення", pl: "Dopasowanie obrazu").into(), fit_text, Op::PictureFit)
}

/// The key of the chosen display; None = all of them.
pub fn chosen() -> Option<String> {
    let n = SCREEN.load(Relaxed);
    displays().into_iter().nth(n.checked_sub(1)?).map(|d| d.key).filter(|k| !k.is_empty())
}

/// The still picture of the chosen display.
pub fn still() -> (Option<PathBuf>, Option<SystemTime>) {
    chosen().map_or_else(wallpaper::stamp, |key| wallpaper::screen_stamp(&key))
}


/// Shows the picture `file` on the chosen display (and ends a video wallpaper an earlier WinRust left playing there).
pub fn set(file: &str) -> Result<(), String> {
    if let Some(key) = chosen() {
        wallpaper::set_screen(&key, Path::new(file)).map_err(|e| e.to_string())?;
        live_wallpaper::off_on(&key);
        return Ok(());
    }
    wallpaper::set_everywhere(file).map_err(|e| e.to_string())?;
    live_wallpaper::off();
    wallpaper::end_slideshow();
    Ok(())
}

/// File-picker filter for desktop and lock screen pictures.
pub fn image_filter() -> String {
    format!("{}\0*.jpg;*.jpeg;*.png;*.bmp;*.gif;*.tif;*.tiff;*.webp;*.jfif", t!("Изображения", "Images", zh: "图片", tw: "圖片", ja: "画像", pt: "Imagens", cs: "Obrázky", es: "Imágenes", de: "Bilder", fr: "Images", tr: "Resimler", ko: "이미지", uk: "Зображення", ar: "الصور", pl: "Obrazy"))
}

/// Asks for a picture and shows it. Ok(false) = cancelled.
pub fn choose(owner: HWND) -> Result<bool, String> {
    let Some(file) = sys::pick_file(owner, &image_filter()) else { return Ok(false) };
    set(&file).map(|()| true)
}

#[cfg(test)]
mod tests {
    use super::{display, entry, fit_choices, fit_label, wallpaper};

    #[test]
    fn all_displays_is_the_last_entry_and_every_display_has_its_own() {
        for n in 1..=4 {
            assert_eq!((entry(0, n), display(n, n)), (n, 0));
            assert!((0..n).all(|i| entry(display(i, n), n) == i));
        }
        assert_eq!(entry(3, 2), 2); // the chosen display was unplugged
    }

    #[test]
    fn wallpaper_fit_choices_cover_all_six_windows_modes_and_registry_pairs() {
        let (list, cur) = fit_choices();
        assert_eq!(list.len(), 6);
        assert!(cur.is_some_and(|i| i < list.len()));
        for (i, &mode) in wallpaper::Fit::ALL.iter().enumerate() {
            assert_eq!(list[i], fit_label(mode));
            assert!(!list[i].is_empty());
        }
        // Round-trip all 6 modes through an isolated HKCU test key (never touches live Control Panel\Desktop).
        let sub = format!(r"Software\winrust-settings-fit-test-{}", std::process::id());
        let key = format!(r"HKCU\{sub}");
        for mode in wallpaper::Fit::ALL {
            assert!(wallpaper::write_fit_to(&key, mode));
            assert_eq!(wallpaper::read_fit_from(&key), mode);
        }
        unsafe { windows_sys::Win32::System::Registry::RegDeleteTreeW(windows_sys::Win32::System::Registry::HKEY_CURRENT_USER, crate::sys::wide(&sub).as_ptr()) };
    }
}
