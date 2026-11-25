use std::collections::HashMap;

use crate::{
    error::PrismaError,
    node::component::{NodePosition, NodeQueue, NodeVisual},
    scene::{
        NodeID,
        node::{
            NodeView,
            component::{NodeState, NodeTree},
        },
        storage::{
            StorageHandler,
            handler::{
                PositionHandler, QueueHandler, StateHandler, TreeHandler, VisualStateHandler,
            },
        },
    },
    util::StyleDisplay,
};

pub struct NodeStorage {
    tree: HashMap<NodeID, NodeTree>,
    visual: HashMap<NodeID, NodeVisual>,
    state: HashMap<NodeID, NodeState>,
    queue: HashMap<NodeID, NodeQueue>,
    position: HashMap<NodeID, NodePosition>,
}
impl NodeStorage {
    pub(crate) fn new() -> Self {
        Self {
            tree: HashMap::new(),
            state: HashMap::new(),
            visual: HashMap::new(),
            queue: HashMap::new(),
            position: HashMap::new(),
        }
    }

    pub fn new_node(&mut self) -> NodeView<'_> {
        let id = NodeID::next();
        self.storage().insert_context(id);

        self.get_node(id).expect("Node creation failed!")
    }

    pub fn contains(&mut self, id: NodeID) -> bool {
        self.storage().contains(id)
    }

    pub fn storage(&mut self) -> StorageHandler<'_> {
        StorageHandler {
            tree: TreeHandler::new(&mut self.tree),
            state: StateHandler::new(&mut self.state),
            queue: QueueHandler::new(&mut self.queue),
            visual: VisualStateHandler::new(&mut self.visual),
            position: PositionHandler::new(&mut self.position),
        }
    }

    pub fn get_node(&mut self, id: NodeID) -> Result<NodeView<'_>, PrismaError> {
        NodeView::new(id, self.storage())
    }

    pub fn get_nodes(&self) -> Vec<NodeID> {
        let mut nodes: Vec<NodeID> = self
            .tree
            .keys()
            .filter_map(|id| {
                self.visual
                    .get(id)
                    .filter(|node_visual| node_visual.get_display() != StyleDisplay::None)
                    .map(|_| *id)
            })
            .collect();
        nodes.sort();
        nodes
    }

    pub fn get_all_nodes(&self) -> Vec<NodeID> {
        let mut nodes: Vec<NodeID> = self.tree.keys().map(|id| *id).collect();
        nodes.sort();
        nodes
    }

    pub fn destroy_node(&mut self, id: NodeID) -> Result<(), PrismaError> {
        if !self.contains(id) {
            return Err(PrismaError::NodeNotFound(id));
        }

        self.storage().remove_context(id);
        Ok(())
    }

    pub fn get_node_position(&self) {
        let _nodes = self.get_nodes();
    }
}
