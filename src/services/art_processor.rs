use std::sync::Arc;

use anyhow::Result;
use gpui_kit::{Hsla, RenderImage, hsla};
use image::{Frame, imageops};

use crate::services::http_client_impl::ReqwestHttpClient;

#[derive(Clone)]
pub struct ProcessedArtwork {
    pub blurred: Arc<RenderImage>,
    pub accent: Hsla,
}

/// Fetches a cover thumbnail (using the shared disk cache & fast IPv4 client), extracts a vibrant
/// dominant accent color, and generates a Gaussian-blurred BGRA `RenderImage` for backdrop glow.
pub async fn process_cover_ambient(url: String) -> Result<ProcessedArtwork> {
    smol::unblock(move || -> Result<ProcessedArtwork> {
        let bytes = if let Some(cached) = ReqwestHttpClient::cached_bytes_for(&url) {
            cached
        } else {
            let client = ReqwestHttpClient::build_fast_client();
            let mut last_err = None;
            let mut body = None;
            for _attempt in 0..3 {
                match client.get(&url).timeout(std::time::Duration::from_secs(5)).send() {
                    Ok(resp) if resp.status().is_success() => {
                        if let Ok(b) = resp.bytes()
                            && ReqwestHttpClient::is_valid_image_bytes(&b)
                        {
                            let vec = b.to_vec();
                            ReqwestHttpClient::store_cached_bytes(&url, &vec);
                            body = Some(vec);
                            break;
                        }
                    }
                    Ok(resp) => last_err = Some(anyhow::anyhow!("HTTP {}", resp.status())),
                    Err(e) => last_err = Some(e.into()),
                }
                std::thread::sleep(std::time::Duration::from_millis(250));
            }
            match body {
                Some(b) => b,
                None => return Err(last_err.unwrap_or_else(|| anyhow::anyhow!("Failed to load artwork"))),
            }
        };
        let dyn_img = image::load_from_memory(&bytes)?;
        let small = dyn_img.resize_to_fill(72, 72, imageops::FilterType::Triangle);
        let rgba = small.to_rgba8();

        let accent = extract_vibrant_accent(&rgba);
        let mut blurred = imageops::blur(&rgba, 14.0);
        // GPUI RenderImage expects BGRA pixel order.
        for px in blurred.chunks_exact_mut(4) {
            px.swap(0, 2);
        }

        let frames = vec![Frame::new(blurred)];
        Ok(ProcessedArtwork {
            blurred: Arc::new(RenderImage::new(frames)),
            accent,
        })
    })
    .await
}

fn extract_vibrant_accent(rgba: &image::RgbaImage) -> Hsla {
    let mut best_score = -1.0_f32;
    let mut best_hsl = (217.0_f32 / 360.0, 0.78_f32, 0.56_f32);

    for px in rgba.pixels() {
        let r = px[0] as f32 / 255.0;
        let g = px[1] as f32 / 255.0;
        let b = px[2] as f32 / 255.0;
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let delta = max - min;
        let l = (max + min) * 0.5;
        let s = if delta < 1e-4 {
            0.0
        } else {
            delta / (1.0 - (2.0 * l - 1.0).abs()).max(1e-4)
        };

        let h = if delta < 1e-4 {
            0.0
        } else if (max - r).abs() < 1e-4 {
            ((g - b) / delta).rem_euclid(6.0) / 6.0
        } else if (max - g).abs() < 1e-4 {
            ((b - r) / delta + 2.0) / 6.0
        } else {
            ((r - g) / delta + 4.0) / 6.0
        };

        // Prefer saturated mid-tone hues rather than pure black/white.
        let lum_weight = 1.0 - ((l - 0.52).abs() * 1.8).min(0.95);
        let score = s * 2.2 * lum_weight;
        if score > best_score {
            best_score = score;
            best_hsl = (h, s.clamp(0.45, 0.92), l.clamp(0.42, 0.64));
        }
    }

    hsla(best_hsl.0, best_hsl.1, best_hsl.2, 1.0)
}
