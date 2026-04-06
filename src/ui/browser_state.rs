use crate::ucm::types::{NamespaceChild, NamespaceListing};

#[derive(Debug, Clone)]
pub struct BrowserEntry {
    pub kind: EntryKind,
    pub name: String,
    pub depth: usize,
    pub expanded: bool,
    pub children_loaded: bool,
}

#[derive(Debug, Clone)]
pub enum EntryKind {
    Namespace { hash: String },
    Term { hash: String, tag: Option<String> },
    Type { hash: String, tag: Option<String> },
    Patch,
}

pub struct BrowserState {
    pub entries: Vec<BrowserEntry>,
    pub selected: usize,
    pub connected: bool,
}

impl BrowserState {
    pub fn new() -> Self {
        Self { entries: Vec::new(), selected: 0, connected: false }
    }

    pub fn load_root(&mut self, listing: &NamespaceListing) {
        self.entries.clear();
        self.selected = 0;
        self.connected = true;
        for child in &listing.namespace_listing_children {
            self.entries.push(child_to_entry(child, 0));
        }
        self.sort_entries();
    }

    pub fn load_children(&mut self, index: usize, listing: &NamespaceListing) {
        if index >= self.entries.len() { return; }
        self.entries[index].expanded = true;
        self.entries[index].children_loaded = true;
        let depth = self.entries[index].depth + 1;
        let mut children: Vec<BrowserEntry> = listing
            .namespace_listing_children
            .iter()
            .map(|c| child_to_entry(c, depth))
            .collect();
        // Sort children: namespaces first, then types, then terms
        children.sort_by(|a, b| {
            fn kind_order(k: &EntryKind) -> u8 {
                match k {
                    EntryKind::Namespace { .. } => 0,
                    EntryKind::Type { .. } => 1,
                    EntryKind::Term { .. } => 2,
                    EntryKind::Patch => 3,
                }
            }
            kind_order(&a.kind).cmp(&kind_order(&b.kind)).then(a.name.cmp(&b.name))
        });
        let insert_pos = index + 1;
        for (i, child) in children.into_iter().enumerate() {
            self.entries.insert(insert_pos + i, child);
        }
    }

    pub fn collapse(&mut self, index: usize) {
        if index >= self.entries.len() { return; }
        let parent_depth = self.entries[index].depth;
        self.entries[index].expanded = false;
        let mut remove_end = index + 1;
        while remove_end < self.entries.len() && self.entries[remove_end].depth > parent_depth {
            remove_end += 1;
        }
        self.entries.drain((index + 1)..remove_end);
    }

    pub fn move_up(&mut self) {
        if self.selected > 0 { self.selected -= 1; }
    }

    pub fn move_down(&mut self) {
        if self.selected + 1 < self.entries.len() { self.selected += 1; }
    }

    pub fn selected_entry(&self) -> Option<&BrowserEntry> {
        self.entries.get(self.selected)
    }

    fn sort_entries(&mut self) {
        self.entries.sort_by(|a, b| {
            fn kind_order(k: &EntryKind) -> u8 {
                match k {
                    EntryKind::Namespace { .. } => 0,
                    EntryKind::Type { .. } => 1,
                    EntryKind::Term { .. } => 2,
                    EntryKind::Patch => 3,
                }
            }
            kind_order(&a.kind).cmp(&kind_order(&b.kind)).then(a.name.cmp(&b.name))
        });
    }
}

fn child_to_entry(child: &NamespaceChild, depth: usize) -> BrowserEntry {
    match child {
        NamespaceChild::Subnamespace(ns) => BrowserEntry {
            kind: EntryKind::Namespace { hash: ns.namespace_hash.clone() },
            name: ns.namespace_name.clone(),
            depth, expanded: false, children_loaded: false,
        },
        NamespaceChild::TermObject(t) => BrowserEntry {
            kind: EntryKind::Term { hash: t.term_hash.clone(), tag: t.term_tag.clone() },
            name: t.term_name.clone(),
            depth, expanded: false, children_loaded: false,
        },
        NamespaceChild::TypeObject(t) => BrowserEntry {
            kind: EntryKind::Type { hash: t.type_hash.clone(), tag: t.type_tag.clone() },
            name: t.type_name.clone(),
            depth, expanded: false, children_loaded: false,
        },
        NamespaceChild::PatchObject(p) => BrowserEntry {
            kind: EntryKind::Patch,
            name: p.patch_name.clone(),
            depth, expanded: false, children_loaded: false,
        },
    }
}
