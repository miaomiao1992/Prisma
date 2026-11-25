use crate::util::Size;

pub struct Viewport {
    pub size: Size,
}

impl Viewport {
    pub fn new() -> Self {
        Self {
            size: Size {
                width: 0,
                height: 0,
            },
        }
    }
}
