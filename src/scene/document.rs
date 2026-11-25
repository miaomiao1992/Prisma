use crate::{
    node::NodeID,
    scene::storage::StorageHandler,
    util::{Color, Size},
};

pub struct Document {
    pub color: Color,
    pub size: Size,
    flow: Vec<NodeID>,
}

impl Document {
    pub fn new() -> Self {
        Self {
            color: Color::WHITE,
            size: Size {
                width: 512,
                height: 1024,
            },
            flow: Vec::new(),
        }
    }
}
