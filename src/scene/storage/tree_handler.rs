use crate::{
    error::PrismaError,
    scene::{NodeID, storage::handler::TreeHandler},
};

impl<'a> TreeHandler<'a> {
    pub(crate) fn get_nodes(&self) -> Vec<NodeID> {
        self.storage.keys().cloned().collect()
    }

    pub fn get_family(&self, id: NodeID) -> Result<Vec<NodeID>, PrismaError> {
        let mut family: Vec<NodeID> = Vec::new();
        self.tree_get_family(id, &mut family)?;
        Ok(family)
    }

    fn tree_get_family(&self, id: NodeID, output: &mut Vec<NodeID>) -> Result<(), PrismaError> {
        output.push(id);
        for child_id in self
            .storage
            .get(&id)
            .ok_or(PrismaError::NodeComponentNotFound(id))?
            .get_children()
        {
            self.tree_get_family(child_id, output)?;
        }
        Ok(())
    }

    pub fn get_root_parent(&self, id: NodeID) -> NodeID {
        let mut current = id;

        while let Some(parent) = self.get_unchecked(current).get_parent() {
            current = parent;
        }
        current
    }

    pub fn get_parents(&self, id: NodeID) -> Result<Vec<NodeID>, PrismaError> {
        let mut parents: Vec<NodeID> = Vec::new();

        if let Some(parent) = self.get(id)?.get_parent() {
            parents.push(parent);
            parents.extend(self.get_parents(parent)?);
        }

        Ok(parents)
    }
}
