//! Where a node of a document is, as an `XPath` an operator can paste.

use std::collections::HashMap;

use xml_engine::{Node, NodeKind};

/// What tells one node from every other.
type Identity = (u64, u32, u32);

/// Where the nodes of one document are, said one by one: each parent's
/// children are counted once, however many of them are asked for.
#[derive(Debug, Default)]
pub(crate) struct Places {
    /// The parents whose children are counted, and the ordinal, among its
    /// siblings of its name, of each child whose name repeats.
    counted: HashMap<Identity, HashMap<Identity, usize>>,
}

impl Places {
    /// Where `node` is: `/Invoice/Line[2]`, `/Invoice/@currency`; an ordinal
    /// only where a name repeats.
    pub(crate) fn of(&mut self, node: &Node) -> String {
        let mut steps = Vec::new();
        let mut current = Some(node.clone());
        while let Some(here) = current {
            current = here.parent();
            let name = here.name().map(|name| name.local_name().to_string());
            match (here.kind(), name) {
                (NodeKind::Element, Some(name)) => {
                    let ordinal = current
                        .as_ref()
                        .and_then(|parent| self.ordinal(parent, &here));
                    steps.push(ordinal.map_or_else(
                        || format!("/{name}"),
                        |ordinal| format!("/{name}[{ordinal}]"),
                    ));
                }
                (NodeKind::Attribute, Some(name)) => steps.push(format!("/@{name}")),
                _ => {}
            }
        }
        if steps.is_empty() {
            return "/".to_string();
        }
        steps.into_iter().rev().collect()
    }

    /// `child`'s ordinal among the children of `parent` that bear its name,
    /// where there are more than one.
    fn ordinal(&mut self, parent: &Node, child: &Node) -> Option<usize> {
        self.counted
            .entry(parent.identity())
            .or_insert_with(|| ordinals(parent))
            .get(&child.identity())
            .copied()
    }
}

/// The ordinal of each child element of `parent` whose name repeats.
fn ordinals(parent: &Node) -> HashMap<Identity, usize> {
    let mut found = HashMap::new();
    // The first of each name, and how many bear it so far.
    let mut named: HashMap<String, (Identity, usize)> = HashMap::new();
    for child in parent.children() {
        let Some(name) = child.name().filter(|_| child.kind() == NodeKind::Element) else {
            continue;
        };
        let (first, count) = named
            .entry(name.local_name().to_string())
            .or_insert_with(|| (child.identity(), 0));
        *count = count.saturating_add(1);
        if *count == 2 {
            found.insert(*first, 1);
        }
        if *count > 1 {
            found.insert(child.identity(), *count);
        }
    }
    found
}
