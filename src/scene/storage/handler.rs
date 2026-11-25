use crate::error::PrismaError;
use crate::node::component::{NodePosition, NodeQueue, NodeState, NodeVisual};
use crate::scene::node::{NodeID, component::NodeTree};
use crate::scene::storage::macros::define_handlers;
use crate::util::StyleDisplay;
use crate::util::{PrismaBox, Size};
use std::collections::HashMap;

define_handlers!(
    { TreeHandler, NodeTree }
    {StateHandler, NodeState}
    {VisualStateHandler, NodeVisual}
    {QueueHandler, NodeQueue}
    {PositionHandler, NodePosition}
);

pub struct StorageHandler<'a> {
    pub tree: TreeHandler<'a>,
    pub state: StateHandler<'a>,
    pub queue: QueueHandler<'a>,
    pub visual: VisualStateHandler<'a>,
    pub position: PositionHandler<'a>,
}
impl<'a> StorageHandler<'a> {
    /// Returns `true` if the node exists.
    pub fn contains(&self, id: NodeID) -> bool {
        let Self {
            tree,
            state,
            visual,
            queue,
            position,
        } = self;
        tree.contains(id)
            && state.contains(id)
            && visual.contains(id)
            && queue.contains(id)
            && position.contains(id)
    }

    /// Returns a list of all existing nodes excluding nodes with [`StyleDisplay::None`].
    pub fn get_nodes(&self) -> Vec<NodeID> {
        let mut nodes: Vec<NodeID> = self
            .tree
            .get_nodes()
            .iter()
            .filter_map(|id| {
                self.visual
                    .get(*id)
                    .ok()
                    .filter(|node_visual| node_visual.get_display() != StyleDisplay::None)
                    .map(|_| *id)
            })
            .collect();
        nodes.sort();
        nodes
    }

    /// Returns a list of all existing nodes including nodes with [`StyleDisplay::None`].
    pub fn get_all_nodes(&self) -> Vec<NodeID> {
        self.tree.get_nodes()
    }

    pub(crate) fn insert_context(&mut self, id: NodeID) {
        let Self {
            tree,
            state,
            visual,
            queue,
            position,
        } = self;
        queue.insert(id);
        state.insert(id);
        visual.insert(id);
        tree.insert(id);
        position.insert(id);
    }

    pub(crate) fn create_flow(&self) -> Vec<NodeID> {
        let mut flow = Vec::new();

        for id in self.get_nodes() {
            let root = self.tree.get_root_parent(id);
            if !flow.contains(&root) {
                flow.extend(self.tree.get_family(root).unwrap());
            }
        }
        flow
    }

    pub(crate) fn get_node_bounding_box(&mut self, id: NodeID) -> PrismaBox {
        let Size { width, height } = self.get_node_border_size(id);
        let parents = self.tree.get_parents(id).unwrap();
        let mut x: i32 = 0;
        let mut y: i32 = 0;

        for parent in parents {
            x += self.visual.get_unchecked(parent).get_padding().get_left() as i32;
            y += self.visual.get_unchecked(parent).get_padding().get_top() as i32;
        }

        PrismaBox {
            x,
            y,
            width,
            height,
        }
    }

    pub(crate) fn get_node_content_box(&mut self, id: NodeID) -> PrismaBox {
        let Size { width, height } = self.get_node_content_size(id);
        let parents = self.tree.get_parents(id).unwrap();
        let mut x: i32 = self.visual.get_unchecked(id).get_padding().get_left() as i32;
        let mut y: i32 = self.visual.get_unchecked(id).get_padding().get_top() as i32;

        for parent in parents {
            x += self.visual.get_unchecked(parent).get_padding().get_left() as i32;
            y += self.visual.get_unchecked(parent).get_padding().get_top() as i32;
        }

        PrismaBox {
            x,
            y,
            width,
            height,
        }
    }

    fn resolve_content_size(&self, id: NodeID) -> Size {
        let node_visual = self.visual.get_unchecked(id);
        if let Some(parent) = self.tree.get_unchecked(id).get_parent() {
            node_visual.get_content_size(Some(self.resolve_content_size(parent)))
        } else {
            node_visual.get_content_size(None)
        }
    }

    pub fn get_node_content_size(&self, id: NodeID) -> Size {
        self.resolve_content_size(id)
    }

    pub fn get_node_padding_size(&self, id: NodeID) -> Size {
        self.visual
            .get_unchecked(id)
            .get_padding_size(self.get_node_content_size(id))
    }

    pub fn get_node_border_size(&self, id: NodeID) -> Size {
        self.visual
            .get_unchecked(id)
            .get_border_size(self.get_node_padding_size(id))
    }

    pub fn get_node_margin_size(&self, id: NodeID) -> Size {
        self.visual
            .get_unchecked(id)
            .get_border_size(self.get_node_border_size(id))
    }

    pub(crate) fn remove_context(&mut self, id: NodeID) {
        let Self {
            tree,
            state,
            visual,
            queue,
            position,
        } = self;

        if let Some(parent) = tree.get_unchecked(id).get_parent() {
            tree.get_unchecked_mut(parent).remove_child(id);
        }

        queue.remove(id);
        state.remove(id);
        visual.remove(id);
        tree.remove(id);
        position.remove(id);
    }
}
