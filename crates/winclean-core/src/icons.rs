//! The icon of each program of the list, as an image that the UI can show.
//!
//! Icons are only read, like Windows does for its own list: nothing of the
//! program runs, and nothing is looked up on the network.

use std::path::{Path, PathBuf};

/// Icons of Windows have this size, so it is not blurred on most screens.
#[cfg_attr(not(windows), allow(dead_code))]
const SIDE: usize = 48;

/// Where the icon of a program may be, best first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Place {
    /// A file and the number of the icon in it, as Windows writes it.
    File(PathBuf, i32),
    /// Package family name.
    Store(String),
}

/// Cuts `"C:\Thing\thing.exe",-101`. The name itself can have commas.
pub fn parse_place(text: &str) -> Option<(PathBuf, i32)> {
    let text = text.trim();
    let (path, number) = match text.rsplit_once(',') {
        Some((path, number)) => match number.trim().parse() {
            Ok(number) => (path, number),
            Err(_) => (text, 0),
        },
        None => (text, 0),
    };
    let path = path.trim().trim_matches('"');
    (!path.is_empty()).then(|| (path.into(), number))
}

/// The key where Windows Installer keeps a product: its code, with each part
/// written backwards.
pub fn installer_key(product: &str) -> Option<String> {
    let digits: String = product.chars().filter(char::is_ascii_hexdigit).collect();
    if digits.len() != 32 {
        return None;
    }
    let mut key = String::new();
    let mut from = 0;
    for size in [8, 4, 4, 2, 2, 2, 2, 2, 2, 2, 2] {
        key.extend(digits[from..from + size].chars().rev());
        from += size;
    }
    Some(key.to_uppercase())
}

/// The program that gives its name to the folder: `Thing Studio 3` → `thing.exe`.
/// `None` rather than the icon of something else.
pub fn main_program<'a>(name: &str, files: &'a [PathBuf]) -> Option<&'a Path> {
    let plain = |text: &str| -> String {
        text.chars()
            .filter(|c| c.is_alphanumeric())
            .flat_map(char::to_lowercase)
            .collect()
    };
    let name = plain(name);
    files
        .iter()
        .filter_map(|file| {
            let own = crate::programs::file_name(file);
            let (own, end) = own.rsplit_once('.')?;
            let own = plain(own);
            (end.eq_ignore_ascii_case("exe") && own.len() > 2 && name.starts_with(&own))
                .then_some((own.len(), file.as_path()))
        })
        .max_by_key(|(length, _)| *length)
        .map(|(_, file)| file)
}

/// A bitmap with transparency, from rows of blue, green, red and alpha that
/// start at the top.
pub fn bitmap(pixels: &[u8], side: usize) -> Vec<u8> {
    const HEAD: u32 = 14 + 108;
    let (side, size) = (side as i32, pixels.len() as u32);
    let mut file = b"BM".to_vec();
    for number in [HEAD + size, 0, HEAD, 108, side as u32, (-side) as u32] {
        file.extend(number.to_le_bytes());
    }
    file.extend([1, 0, 32, 0]); // one layer, 32 bits
    let masks = [0x00ff_0000, 0x0000_ff00, 0x0000_00ff, 0xff00_0000];
    for number in [3, size, 0, 0, 0, 0].into_iter().chain(masks) {
        file.extend(u32::to_le_bytes(number));
    }
    file.extend(b"BGRs"); // normal screen colours
    file.resize(HEAD as usize, 0);
    file.extend(pixels);
    file
}

/// `None` for what is not an image that WinClean knows.
pub fn data_url(image: &[u8]) -> Option<String> {
    let kind = match image {
        [b'B', b'M', ..] => "bmp",
        [0x89, b'P', b'N', b'G', ..] => "png",
        [0xff, 0xd8, 0xff, ..] => "jpeg",
        _ => return None,
    };
    Some(format!("data:image/{kind};base64,{}", base64(image)))
}

fn base64(bytes: &[u8]) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for part in bytes.chunks(3) {
        let at = |i: usize| u32::from(part.get(i).copied().unwrap_or(0));
        let bits = at(0) << 16 | at(1) << 8 | at(2);
        for i in 0..4 {
            text.push(if i > part.len() {
                '='
            } else {
                char::from(LETTERS[(bits >> (18 - 6 * i) & 63) as usize])
            });
        }
    }
    text
}

/// Old icons have no transparency: they say apart which dots are empty (white
/// in `mask`).
#[cfg_attr(not(windows), allow(dead_code))]
fn use_mask(pixels: &mut [u8], mask: &[u8]) {
    if pixels.chunks(4).any(|dot| dot[3] != 0) {
        return;
    }
    for (dot, hidden) in pixels.chunks_mut(4).zip(mask.chunks(4)) {
        dot[3] = if hidden[0] == 0 { 255 } else { 0 };
    }
}

#[cfg(windows)]
pub use real::load;

#[cfg(windows)]
mod real {
    use super::*;
    use windows::core::HSTRING;
    use windows::Win32::Graphics::Gdi::{
        CreateCompatibleDC, DeleteDC, DeleteObject, GetDIBits, BITMAPINFO, BITMAPINFOHEADER,
        DIB_RGB_COLORS, HBITMAP,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        DestroyIcon, GetIconInfo, PrivateExtractIconsW, HICON, ICONINFO,
    };

    /// The first icon that can be read.
    pub fn load(places: &[Place]) -> Option<String> {
        places.iter().find_map(|place| match place {
            Place::File(path, number) => data_url(&bitmap(
                &from_file(path, *number).filter(|p| visible(p))?,
                SIDE,
            )),
            Place::Store(family) => data_url(&from_store(family).ok()??),
        })
    }

    fn visible(pixels: &[u8]) -> bool {
        pixels.chunks(4).any(|dot| dot[3] != 0)
    }

    fn from_file(path: &Path, number: i32) -> Option<Vec<u8>> {
        if !crate::programs::on_disk(path) {
            return None;
        }
        let mut name = [0u16; 260];
        let text: Vec<u16> = path.to_string_lossy().encode_utf16().collect();
        // The last one stays at zero.
        name[..259].get_mut(..text.len())?.copy_from_slice(&text);
        // For Windows, -1 is not an icon but a question.
        let number = if number == -1 { 0 } else { number };
        let mut icons = [HICON::default()];
        let side = SIDE as i32;
        // SAFETY: the name ends in zero and the icon is destroyed below.
        unsafe {
            PrivateExtractIconsW(&name, number, side, side, Some(&mut icons), None, 0);
            if icons[0].is_invalid() {
                return None;
            }
            let pixels = dots(icons[0]);
            let _ = DestroyIcon(icons[0]);
            pixels
        }
    }

    /// # Safety
    /// `icon` must be a live icon.
    unsafe fn dots(icon: HICON) -> Option<Vec<u8>> {
        let mut info = ICONINFO::default();
        // SAFETY: the caller gives a live icon; Windows gives copies of its two
        // images, which are deleted here.
        unsafe {
            GetIconInfo(icon, &mut info).ok()?;
            let color = read(info.hbmColor);
            let mask = read(info.hbmMask);
            for image in [info.hbmColor, info.hbmMask] {
                let _ = DeleteObject(image.into());
            }
            let mut color = color?;
            use_mask(&mut color, &mask?);
            Some(color)
        }
    }

    /// # Safety
    /// `image` must be a live bitmap or nothing.
    unsafe fn read(image: HBITMAP) -> Option<Vec<u8>> {
        if image.is_invalid() {
            return None;
        }
        let side = SIDE as i32;
        let mut pixels = vec![0u8; SIDE * SIDE * 4];
        let mut info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: side,
                biHeight: -side,
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        // SAFETY: the buffer has exactly the rows asked for.
        let rows = unsafe {
            let screen = CreateCompatibleDC(None);
            let rows = GetDIBits(
                screen,
                image,
                0,
                SIDE as u32,
                Some(pixels.as_mut_ptr().cast()),
                &mut info,
                DIB_RGB_COLORS,
            );
            let _ = DeleteDC(screen);
            rows
        };
        (rows == side).then_some(pixels)
    }

    /// The logo of a Store app, as the Start menu shows it.
    fn from_store(family: &str) -> windows::core::Result<Option<Vec<u8>>> {
        use windows::Foundation::Size;
        use windows::Management::Deployment::PackageManager;
        use windows::Storage::Streams::DataReader;

        const MOST: u64 = 512 * 1024;
        let size = Size {
            Width: SIDE as f32,
            Height: SIDE as f32,
        };
        let packages = PackageManager::new()?.FindPackagesByUserSecurityIdPackageFamilyName(
            &HSTRING::new(),
            &HSTRING::from(family),
        )?;
        let Some(package) = packages.into_iter().next() else {
            return Ok(None);
        };
        let logo = package
            .GetAppListEntries()
            .and_then(|apps| apps.GetAt(0)?.DisplayInfo()?.GetLogo(size))
            .or_else(|_| package.GetLogoAsRandomAccessStreamReference(size))?;
        let stream = logo.OpenReadAsync()?.join()?;
        let length = stream.Size()?;
        if length > MOST {
            return Ok(None);
        }
        let reader = DataReader::CreateDataReader(&stream)?;
        let mut image = vec![0; reader.LoadAsync(length as u32)?.join()? as usize];
        reader.ReadBytes(&mut image)?;
        Ok(Some(image))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_are_cut_like_windows_does() {
        let cut = |text: &str| parse_place(text).map(|(p, n)| (p.to_string_lossy().into(), n));
        let is = |path: &str, number: i32| Some((path.to_owned(), number));
        assert_eq!(cut(r"C:\A\a.exe"), is(r"C:\A\a.exe", 0));
        assert_eq!(cut(r#""C:\A b\a.exe",-101"#), is(r"C:\A b\a.exe", -101));
        assert_eq!(cut(r"C:\A, b\a.ico"), is(r"C:\A, b\a.ico", 0));
        assert_eq!(cut(r"C:\A, b\a.dll, 3"), is(r"C:\A, b\a.dll", 3));
        assert_eq!(cut(" "), None);
    }

    #[test]
    fn products_are_written_backwards() {
        assert_eq!(
            installer_key("{12345678-abcd-EF01-2345-6789ABCDEF01}").as_deref(),
            Some("87654321DCBA10FE32547698BADCFE10")
        );
        assert_eq!(installer_key("Thing_is1"), None);
    }

    #[test]
    fn the_main_program_has_the_name_of_the_thing() {
        let files = [
            "thing.exe",
            "thingstudio.exe",
            "unins000.exe",
            "th.exe",
            "thing.dll",
        ]
        .map(|f| PathBuf::from(format!(r"C:\Thing\{f}")));
        let main = |name: &str| main_program(name, &files).map(crate::programs::file_name);
        assert_eq!(main("Thing Studio 3").as_deref(), Some("thingstudio.exe"));
        assert_eq!(main("Thing 2").as_deref(), Some("thing.exe"));
        assert_eq!(main("Other"), None);
    }

    #[test]
    fn images_can_be_read_by_the_ui() {
        assert_eq!(base64(b"Man"), "TWFu");
        assert_eq!(base64(b"Ma"), "TWE=");
        assert_eq!(base64(b"M"), "TQ==");
        assert_eq!(data_url(b"<svg onload=x>"), None);
        let file = bitmap(&[0; 2 * 2 * 4], 2);
        assert_eq!(file.len(), 122 + 16);
        assert_eq!(file[2..6], 138u32.to_le_bytes());
        assert!(data_url(&file)
            .unwrap()
            .starts_with("data:image/bmp;base64,Qk"));
    }

    #[test]
    fn old_icons_get_their_transparency() {
        let mask = [0, 0, 0, 0, 255, 255, 255, 0];
        let mut old = [1, 2, 3, 0, 4, 5, 6, 0];
        use_mask(&mut old, &mask);
        assert_eq!(old, [1, 2, 3, 255, 4, 5, 6, 0]);
        let mut new = [1, 2, 3, 9, 4, 5, 6, 0];
        use_mask(&mut new, &mask);
        assert_eq!(new, [1, 2, 3, 9, 4, 5, 6, 0]);
    }
}
