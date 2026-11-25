pub struct PrismaBox {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl PrismaBox {
    pub fn new() -> Self {
        Self {
            x: 0,
            y: 0,
            width: 0,
            height: 0,
        }
    }
}
