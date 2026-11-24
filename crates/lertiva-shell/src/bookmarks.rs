//! S13 — bookmark folders (tree on the bookmark bar).

use crate::ShellError;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum BookmarkNode {
    Url {
        id: u32,
        #[serde(default)]
        parent_id: Option<u32>,
        url: String,
        title: String,
    },
    Folder {
        id: u32,
        #[serde(default)]
        parent_id: Option<u32>,
        title: String,
    },
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BookmarkEntry {
    pub url: String,
    pub title: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct BookmarkBarItem {
    pub bar_index: usize,
    pub id: u32,
    pub kind: String,
    pub title: String,
    pub url: Option<String>,
    pub child_count: u32,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct BookmarkBarStatus {
    pub bar_visible: bool,
    pub item_count: usize,
    pub items: Vec<BookmarkBarItem>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct BookmarkFolderChild {
    pub id: u32,
    pub kind: String,
    pub title: String,
    pub url: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct BookmarkStore {
    pub nodes: Vec<BookmarkNode>,
    pub next_id: u32,
}

impl BookmarkStore {
    pub fn from_legacy(entries: &[BookmarkEntry]) -> Self {
        let mut store = Self::default();
        for e in entries {
            let id = store.next_id;
            store.next_id += 1;
            store.nodes.push(BookmarkNode::Url {
                id,
                parent_id: None,
                url: e.url.clone(),
                title: e.title.clone(),
            });
        }
        store
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    pub fn all_url_entries(&self) -> Vec<BookmarkEntry> {
        self.nodes
            .iter()
            .filter_map(|n| match n {
                BookmarkNode::Url { url, title, .. } => Some(BookmarkEntry {
                    url: url.clone(),
                    title: title.clone(),
                }),
                BookmarkNode::Folder { .. } => None,
            })
            .collect()
    }

    fn node_index(&self, id: u32) -> Option<usize> {
        self.nodes.iter().position(|n| n.node_id() == id)
    }

    fn root_children(&self) -> Vec<&BookmarkNode> {
        self.nodes
            .iter()
            .filter(|n| n.parent_id().is_none())
            .collect()
    }

    pub fn bar_status(&self) -> BookmarkBarStatus {
        let root = self.root_children();
        let items: Vec<BookmarkBarItem> = root
            .iter()
            .enumerate()
            .map(|(bar_index, n)| self.bar_item_view(bar_index, n))
            .collect();
        BookmarkBarStatus {
            bar_visible: true,
            item_count: items.len(),
            items,
        }
    }

    fn bar_item_view(&self, bar_index: usize, node: &BookmarkNode) -> BookmarkBarItem {
        match node {
            BookmarkNode::Url { id, url, title, .. } => BookmarkBarItem {
                bar_index,
                id: *id,
                kind: "url".into(),
                title: title.clone(),
                url: Some(url.clone()),
                child_count: 0,
            },
            BookmarkNode::Folder { id, title, .. } => BookmarkBarItem {
                bar_index,
                id: *id,
                kind: "folder".into(),
                title: title.clone(),
                url: None,
                child_count: self.child_count(*id),
            },
        }
    }

    fn child_count(&self, folder_id: u32) -> u32 {
        self.nodes
            .iter()
            .filter(|n| n.parent_id() == Some(folder_id))
            .count() as u32
    }

    pub fn folder_children(&self, folder_id: u32) -> Result<Vec<BookmarkFolderChild>, ShellError> {
        if !self
            .nodes
            .iter()
            .any(|n| matches!(n, BookmarkNode::Folder { id, .. } if *id == folder_id))
        {
            return Err(ShellError::BookmarkFolderNotFound);
        }
        Ok(self
            .nodes
            .iter()
            .filter(|n| n.parent_id() == Some(folder_id))
            .map(|n| match n {
                BookmarkNode::Url { id, url, title, .. } => BookmarkFolderChild {
                    id: *id,
                    kind: "url".into(),
                    title: title.clone(),
                    url: Some(url.clone()),
                },
                BookmarkNode::Folder { id, title, .. } => BookmarkFolderChild {
                    id: *id,
                    kind: "folder".into(),
                    title: title.clone(),
                    url: None,
                },
            })
            .collect())
    }

    pub fn add_url_active(
        &mut self,
        parent_id: Option<u32>,
        url: String,
        title: String,
    ) -> Result<BookmarkEntry, ShellError> {
        self.validate_parent(parent_id)?;
        if self.nodes.iter().any(|n| n.url() == Some(url.as_str())) {
            return Err(ShellError::BookmarkDuplicate);
        }
        let id = self.next_id;
        self.next_id += 1;
        let entry = BookmarkEntry {
            url: url.clone(),
            title: title.clone(),
        };
        self.nodes.push(BookmarkNode::Url {
            id,
            parent_id,
            url,
            title,
        });
        Ok(entry)
    }

    pub fn create_folder(
        &mut self,
        parent_id: Option<u32>,
        title: &str,
    ) -> Result<u32, ShellError> {
        let trimmed = title.trim();
        if trimmed.is_empty() {
            return Err(ShellError::InvalidBookmarkTitle);
        }
        self.validate_parent(parent_id)?;
        let id = self.next_id;
        self.next_id += 1;
        self.nodes.push(BookmarkNode::Folder {
            id,
            parent_id,
            title: trimmed.to_string(),
        });
        Ok(id)
    }

    fn validate_parent(&self, parent_id: Option<u32>) -> Result<(), ShellError> {
        let Some(pid) = parent_id else {
            return Ok(());
        };
        if self
            .nodes
            .iter()
            .any(|n| matches!(n, BookmarkNode::Folder { id, .. } if *id == pid))
        {
            Ok(())
        } else {
            Err(ShellError::BookmarkFolderNotFound)
        }
    }

    pub fn navigate_bar_index(&self, index: usize) -> Result<String, ShellError> {
        let root = self.root_children();
        let node = root.get(index).ok_or(ShellError::BookmarkNotFound)?;
        match node {
            BookmarkNode::Url { url, .. } => Ok(url.clone()),
            BookmarkNode::Folder { .. } => Err(ShellError::BookmarkIsFolder),
        }
    }

    pub fn navigate_node_id(&self, id: u32) -> Result<String, ShellError> {
        let node = self
            .nodes
            .iter()
            .find(|n| n.node_id() == id)
            .ok_or(ShellError::BookmarkNotFound)?;
        match node {
            BookmarkNode::Url { url, .. } => Ok(url.clone()),
            BookmarkNode::Folder { .. } => Err(ShellError::BookmarkIsFolder),
        }
    }

    pub fn remove_bar_index(&mut self, index: usize) -> Result<(), ShellError> {
        let root = self.root_children();
        let id = root
            .get(index)
            .ok_or(ShellError::BookmarkNotFound)?
            .node_id();
        self.remove_subtree(id);
        Ok(())
    }

    pub fn rename_bar_index(
        &mut self,
        index: usize,
        title: &str,
    ) -> Result<BookmarkEntry, ShellError> {
        let trimmed = title.trim();
        if trimmed.is_empty() {
            return Err(ShellError::InvalidBookmarkTitle);
        }
        let root = self.root_children();
        let id = root
            .get(index)
            .ok_or(ShellError::BookmarkNotFound)?
            .node_id();
        let pos = self.node_index(id).ok_or(ShellError::BookmarkNotFound)?;
        match &mut self.nodes[pos] {
            BookmarkNode::Url { title: t, url, .. } => {
                *t = trimmed.to_string();
                Ok(BookmarkEntry {
                    url: url.clone(),
                    title: trimmed.to_string(),
                })
            }
            BookmarkNode::Folder { title: t, .. } => {
                *t = trimmed.to_string();
                Ok(BookmarkEntry {
                    url: String::new(),
                    title: trimmed.to_string(),
                })
            }
        }
    }

    pub fn reorder_bar_root(
        &mut self,
        from_index: usize,
        to_index: usize,
    ) -> Result<(), ShellError> {
        if from_index == to_index {
            return Ok(());
        }
        let root_ids: Vec<u32> = self
            .root_children()
            .into_iter()
            .map(|n| n.node_id())
            .collect();
        let from_id = *root_ids
            .get(from_index)
            .ok_or(ShellError::BookmarkNotFound)?;
        let to_id = *root_ids.get(to_index).ok_or(ShellError::BookmarkNotFound)?;
        let from_pos = self
            .node_index(from_id)
            .ok_or(ShellError::BookmarkNotFound)?;
        let to_pos = self.node_index(to_id).ok_or(ShellError::BookmarkNotFound)?;
        self.nodes.swap(from_pos, to_pos);
        Ok(())
    }

    fn is_descendant_of(&self, ancestor_id: u32, node_id: u32) -> bool {
        let mut stack = vec![ancestor_id];
        while let Some(id) = stack.pop() {
            for child in self.nodes.iter().filter(|n| n.parent_id() == Some(id)) {
                let cid = child.node_id();
                if cid == node_id {
                    return true;
                }
                stack.push(cid);
            }
        }
        false
    }

    pub fn reparent_node(
        &mut self,
        node_id: u32,
        new_parent: Option<u32>,
    ) -> Result<(), ShellError> {
        if let Some(pid) = new_parent {
            if pid == node_id {
                return Err(ShellError::BookmarkIsFolder);
            }
            if self.is_descendant_of(node_id, pid) {
                return Err(ShellError::BookmarkIsFolder);
            }
            self.validate_parent(Some(pid))?;
        }
        let pos = self
            .node_index(node_id)
            .ok_or(ShellError::BookmarkNotFound)?;
        match &mut self.nodes[pos] {
            BookmarkNode::Url { parent_id, .. } | BookmarkNode::Folder { parent_id, .. } => {
                *parent_id = new_parent;
            }
        }
        Ok(())
    }

    pub fn move_bar_index_into_folder(
        &mut self,
        bar_index: usize,
        folder_id: u32,
    ) -> Result<(), ShellError> {
        let root = self.root_children();
        let node = root.get(bar_index).ok_or(ShellError::BookmarkNotFound)?;
        let node_id = node.node_id();
        if matches!(node, BookmarkNode::Folder { id, .. } if *id == folder_id) {
            return Err(ShellError::BookmarkIsFolder);
        }
        self.reparent_node(node_id, Some(folder_id))
    }

    fn remove_subtree(&mut self, id: u32) {
        let child_ids: Vec<u32> = self
            .nodes
            .iter()
            .filter(|n| n.parent_id() == Some(id))
            .map(|n| n.node_id())
            .collect();
        for cid in child_ids {
            self.remove_subtree(cid);
        }
        if let Some(pos) = self.node_index(id) {
            self.nodes.remove(pos);
        }
    }
}

impl BookmarkNode {
    fn node_id(&self) -> u32 {
        match self {
            BookmarkNode::Url { id, .. } | BookmarkNode::Folder { id, .. } => *id,
        }
    }

    fn parent_id(&self) -> Option<u32> {
        match self {
            BookmarkNode::Url { parent_id, .. } | BookmarkNode::Folder { parent_id, .. } => {
                *parent_id
            }
        }
    }

    fn url(&self) -> Option<&str> {
        match self {
            BookmarkNode::Url { url, .. } => Some(url.as_str()),
            BookmarkNode::Folder { .. } => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn s13_bookmark_bar_reorder_and_reparent() {
        let mut store = BookmarkStore::default();
        let folder = store.create_folder(None, "F").unwrap();
        store
            .add_url_active(None, "https://a.test/".into(), "A".into())
            .unwrap();
        store
            .add_url_active(None, "https://b.test/".into(), "B".into())
            .unwrap();
        store.move_bar_index_into_folder(2, folder).unwrap();
        assert_eq!(store.bar_status().item_count, 2);
        let kids = store.folder_children(folder).unwrap();
        assert_eq!(kids.len(), 1);
        assert_eq!(kids[0].title, "B");
        store.reorder_bar_root(0, 1).unwrap();
        assert_eq!(store.bar_status().items[0].title, "A");
    }

    #[test]
    fn s13_folder_children_and_remove() {
        let mut store = BookmarkStore::default();
        let folder = store.create_folder(None, "Work").unwrap();
        store
            .add_url_active(Some(folder), "https://example.com/".into(), "Ex".into())
            .unwrap();
        store
            .add_url_active(None, "https://other.test/".into(), "Other".into())
            .unwrap();
        let bar = store.bar_status();
        assert_eq!(bar.item_count, 2);
        assert_eq!(bar.items[0].kind, "folder");
        assert_eq!(bar.items[0].child_count, 1);
        let kids = store.folder_children(folder).unwrap();
        assert_eq!(kids.len(), 1);
        store.remove_bar_index(0).unwrap();
        assert_eq!(store.bar_status().item_count, 1);
        assert!(store.folder_children(folder).is_err());
    }
}
