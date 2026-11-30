use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use image::imageops::FilterType;
use image::{Rgba, RgbaImage};

use crate::error::{Result, UngravityError};
use crate::paths;

const UNGRAVITY_LOGO_PNG: &[u8] = include_bytes!("../../../assets/ungravity-logo-512.png");

/// Parses a `#RRGGBB` hex color string into `(r, g, b)`. Falls back to indigo on invalid input.
pub fn parse_hex_color(hex: &str) -> (u8, u8, u8) {
    let s = hex.trim().trim_start_matches('#');
    if s.len() == 6 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&s[0..2], 16),
            u8::from_str_radix(&s[2..4], 16),
            u8::from_str_radix(&s[4..6], 16),
        ) {
            return (r, g, b);
        }
    }
    (99, 102, 241)
}

/// Recolors the Ungravity logo's glowing foreground symbol with `hex_color` while keeping
/// the dark squircle background and transparent outer margins intact.
fn tint_icon_image(img: &mut RgbaImage, hex_color: &str) {
    let (tr, tg, tb) = parse_hex_color(hex_color);

    for pixel in img.pixels_mut() {
        let [r, g, b, a] = pixel.0;
        if a == 0 {
            continue;
        }
        // Dark squircle background pixels have low luminance; foreground "U" + orb are bright
        let max_ch = r.max(g).max(b) as f32;
        if max_ch > 45.0 {
            let intensity = (max_ch / 255.0).clamp(0.25, 1.0);
            let nr = (tr as f32 * intensity).round() as u8;
            let ng = (tg as f32 * intensity).round() as u8;
            let nb = (tb as f32 * intensity).round() as u8;
            *pixel = Rgba([nr, ng, nb, a]);
        } else {
            // Subtle colored rim/glow on the dark squircle
            let nr = ((r as f32 * 0.85) + (tr as f32 * 0.08)).min(255.0) as u8;
            let ng = ((g as f32 * 0.85) + (tg as f32 * 0.08)).min(255.0) as u8;
            let nb = ((b as f32 * 0.85) + (tb as f32 * 0.08)).min(255.0) as u8;
            *pixel = Rgba([nr, ng, nb, a]);
        }
    }
}

/// Generates a tinted Ungravity `.icns` file on macOS.
pub fn generate_tinted_icns(_source_icns: &Path, hex_color: &str, out_icns: &Path) -> Result<()> {
    let mut rgba = image::load_from_memory(UNGRAVITY_LOGO_PNG)
        .map_err(|e| UngravityError::CommandFailed(e.to_string()))?
        .to_rgba8();

    tint_icon_image(&mut rgba, hex_color);

    let tmp_dir = tempfile::tempdir()?;
    let iconset = tmp_dir.path().join("profile.iconset");
    fs::create_dir_all(&iconset)?;

    let dynamic = image::DynamicImage::ImageRgba8(rgba);
    for (size, filename) in [
        (128, "icon_128x128.png"),
        (256, "icon_128x128@2x.png"),
        (256, "icon_256x256.png"),
        (512, "icon_256x256@2x.png"),
        (512, "icon_512x512.png"),
    ] {
        let resized = dynamic.resize_exact(size, size, FilterType::Lanczos3);
        resized
            .save(iconset.join(filename))
            .map_err(|e| UngravityError::CommandFailed(e.to_string()))?;
    }

    if let Some(parent) = out_icns.parent() {
        fs::create_dir_all(parent)?;
    }

    let out = Command::new("iconutil")
        .args(["-c", "icns"])
        .arg(&iconset)
        .arg("-o")
        .arg(out_icns)
        .output()?;

    if !out.status.success() {
        return Err(UngravityError::CommandFailed(
            String::from_utf8_lossy(&out.stderr).to_string(),
        ));
    }

    Ok(())
}

pub fn profile_app_bundle_dir(profile_name: &str) -> PathBuf {
    paths::ungravity_home()
        .join(".apps")
        .join(profile_name)
        .join("Antigravity.app")
}

/// Removes the per-profile cloned `.app` bundle if it exists.
pub fn remove_profile_app_bundle(profile_name: &str) {
    let dir = paths::ungravity_home().join(".apps").join(profile_name);
    if dir.exists() {
        let _ = fs::remove_dir_all(dir);
    }
}

/// Ensures a per-profile APFS-cloned `.app` bundle exists with a tinted Dock icon (macOS).
#[cfg(target_os = "macos")]
pub fn ensure_profile_app_bundle(
    profile_name: &str,
    source_app: &Path,
    hex_color: &str,
) -> Result<PathBuf> {
    let bundle = profile_app_bundle_dir(profile_name);
    let source_plist = source_app.join("Contents").join("Info.plist");
    let bundle_plist = bundle.join("Contents").join("Info.plist");
    let source_icns = source_app.join("Contents").join("Resources").join("icon.icns");
    let target_icns = bundle.join("Contents").join("Resources").join("icon.icns");
    let parent_dir = bundle.parent().unwrap();
    let color_marker = parent_dir.join(".icon-color");
    let source_marker = parent_dir.join(".source-plist");

    let source_bytes = fs::read(&source_plist).unwrap_or_default();
    let needs_clone = !bundle.exists()
        || fs::read(&source_marker).ok().as_deref() != Some(source_bytes.as_slice());

    if needs_clone {
        fs::create_dir_all(parent_dir)?;
        if bundle.exists() {
            fs::remove_dir_all(&bundle)?;
        }
        let status = Command::new("cp")
            .arg("-Rc")
            .arg(source_app)
            .arg(&bundle)
            .status()?;
        if !status.success() {
            return Err(UngravityError::CommandFailed(
                "failed to clone Antigravity.app with cp -Rc".to_string(),
            ));
        }

        // Give each profile bundle a unique CFBundleIdentifier so macOS Dock doesn't
        // reuse the cached icon of /Applications/Antigravity.app.
        // Keep CFBundleName as "Antigravity" so Electron still locates `Antigravity Helper.app`.
        let bundle_id = format!("com.google.antigravity.profile.{profile_name}");
        let _ = Command::new("/usr/libexec/PlistBuddy")
            .args([
                "-c",
                &format!("Set :CFBundleIdentifier {bundle_id}"),
            ])
            .arg(&bundle_plist)
            .status();

        fs::write(&source_marker, &source_bytes)?;
        let _ = fs::remove_file(&color_marker);
    }

    let current_color = fs::read_to_string(&color_marker).unwrap_or_default();
    if current_color.trim() != hex_color {
        generate_tinted_icns(&source_icns, hex_color, &target_icns)?;
        // Re-sign the cloned bundle (ad-hoc) after modifying Info.plist / icon.icns
        // so macOS ARM64 does not kill it with Code Signature Invalid.
        let sign_status = Command::new("codesign")
            .args([
                "--force",
                "--sign",
                "-",
                "--preserve-metadata=entitlements",
            ])
            .arg(&bundle)
            .status()?;
        if !sign_status.success() {
            return Err(UngravityError::CommandFailed(
                "failed to ad-hoc sign cloned Antigravity.app".to_string(),
            ));
        }
        fs::write(&color_marker, hex_color)?;
        let _ = Command::new("touch").arg(&bundle).status();
        let _ = Command::new(
            "/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister",
        )
        .args(["-f"])
        .arg(&bundle)
        .status();
    }

    Ok(bundle)
}
