use std::sync::Arc;

use gpui_kit::RenderImage;
use image::{Frame, RgbaImage};

pub(crate) fn picture(width: u32, height: u32, rgba: &[u8]) -> Option<Arc<RenderImage>> {
    let bytes = (width as usize)
        .checked_mul(height as usize)?
        .checked_mul(4)?;
    if bytes == 0 || rgba.len() != bytes {
        return None;
    }
    let mut blue_first = RgbaImage::from_raw(width, height, rgba.to_vec())?;
    for pixel in blue_first.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    Some(Arc::new(RenderImage::new(vec![Frame::new(blue_first)])))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_is_drawn_with_blue_first_as_the_window_wants_it() {
        let drawn = picture(2, 1, &[10, 20, 30, 255, 40, 50, 60, 255]).unwrap();
        assert_eq!(
            drawn.as_bytes(0),
            Some(&[30, 20, 10, 255, 60, 50, 40, 255][..])
        );
    }

    #[test]
    fn a_picture_of_the_wrong_size_is_not_drawn() {
        assert!(picture(2, 2, &[0; 12]).is_none());
        assert!(picture(0, 0, &[]).is_none());
    }
}
