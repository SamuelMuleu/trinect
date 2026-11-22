use tokio::io::{AsyncRead, AsyncReadExt};

use super::{bgrx_to_rgba, fill_region};
use crate::client::Error;

const RAW: u8 = 1;
const BACKGROUND_SPECIFIED: u8 = 2;
const FOREGROUND_SPECIFIED: u8 = 4;
const ANY_SUBRECTS: u8 = 8;
const SUBRECTS_COLOURED: u8 = 16;
const TILE: usize = 16;

/// Reads a Hextile rectangle (RFC 6143 7.7.4) and returns its RGBA pixels.
pub(crate) async fn read<R: AsyncRead + Unpin>(
    reader: &mut R,
    width: usize,
    height: usize,
) -> Result<Vec<u8>, Error> {
    let mut rgba = vec![0u8; width * height * 4];
    // Background and foreground carry over from one tile to the next.
    let mut background = [0, 0, 0, 0xff];
    let mut foreground = [0, 0, 0, 0xff];
    let mut pixel = [0u8; 4];

    for tile_y in (0..height).step_by(TILE) {
        for tile_x in (0..width).step_by(TILE) {
            let tile_w = TILE.min(width - tile_x);
            let tile_h = TILE.min(height - tile_y);
            let subencoding = reader.read_u8().await?;

            if subencoding & RAW != 0 {
                let mut raw = vec![0u8; tile_w * tile_h * 4];
                reader.read_exact(&mut raw).await?;
                for (row, source) in raw.chunks_exact(tile_w * 4).enumerate() {
                    let start = ((tile_y + row) * width + tile_x) * 4;
                    for (dst, src) in
                        rgba[start..start + tile_w * 4].chunks_exact_mut(4).zip(source.chunks_exact(4))
                    {
                        dst.copy_from_slice(&bgrx_to_rgba(src));
                    }
                }
                continue;
            }
            if subencoding & BACKGROUND_SPECIFIED != 0 {
                reader.read_exact(&mut pixel).await?;
                background = bgrx_to_rgba(&pixel);
            }
            if subencoding & FOREGROUND_SPECIFIED != 0 {
                reader.read_exact(&mut pixel).await?;
                foreground = bgrx_to_rgba(&pixel);
            }
            fill_region(&mut rgba, width, (tile_x, tile_y, tile_w, tile_h), background);
            if subencoding & ANY_SUBRECTS == 0 {
                continue;
            }

            let count = usize::from(reader.read_u8().await?);
            let coloured = subencoding & SUBRECTS_COLOURED != 0;
            let entry = if coloured { 6 } else { 2 };
            let mut subrects = vec![0u8; count * entry];
            reader.read_exact(&mut subrects).await?;
            for subrect in subrects.chunks_exact(entry) {
                let (color, geometry) = if coloured {
                    (bgrx_to_rgba(&subrect[..4]), &subrect[4..])
                } else {
                    (foreground, subrect)
                };
                let x = usize::from(geometry[0] >> 4);
                let y = usize::from(geometry[0] & 0x0f);
                let w = usize::from(geometry[1] >> 4) + 1;
                let h = usize::from(geometry[1] & 0x0f) + 1;
                if x + w > tile_w || y + h > tile_h {
                    return Err(Error::Protocol("Hextile subrectangle outside its tile".into()));
                }
                fill_region(&mut rgba, width, (tile_x + x, tile_y + y, w, h), color);
            }
        }
    }
    Ok(rgba)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn decodes_background_and_coloured_subrects_across_tiles() {
        // 17x1: two tiles. Tile 1 sets a red background and one blue 1x1
        // subrect at x=2; tile 2 reuses the red background.
        let mut data = vec![BACKGROUND_SPECIFIED | ANY_SUBRECTS | SUBRECTS_COLOURED];
        data.extend_from_slice(&[0, 0, 0xff, 0]);
        data.push(1);
        data.extend_from_slice(&[0xff, 0, 0, 0, 0x20, 0x00]);
        data.push(0);
        let rgba = read(&mut data.as_slice(), 17, 1).await.unwrap();
        let red = [0xff, 0, 0, 0xff];
        assert_eq!(&rgba[0..4], &red);
        assert_eq!(&rgba[8..12], &[0, 0, 0xff, 0xff]);
        assert_eq!(&rgba[16 * 4..], &red);
    }

    #[tokio::test]
    async fn rejects_subrect_outside_tile() {
        let data = [ANY_SUBRECTS, 1, 0x00, 0x30];
        let result = read(&mut data.as_slice(), 2, 1).await;
        assert!(matches!(result, Err(Error::Protocol(_))));
    }
}
