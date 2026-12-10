use std::cell::Cell;

use cstree::{
    Syntax,
    green::GreenNode,
    interning::{Resolver, TokenKey},
    syntax::ResolvedNode,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, cstree::Syntax)]
#[repr(u32)]
enum Kind {
    Root,
}

struct LocalResolver(Cell<bool>);

impl Resolver for LocalResolver {
    fn try_resolve(&self, _: TokenKey) -> Option<&str> {
        self.0.set(true);
        Some("text")
    }
}

fn main() {
    let tree = GreenNode::new(Kind::Root.into_raw(), core::iter::empty());
    ResolvedNode::<Kind>::new_root_with_resolver(tree, LocalResolver(Cell::new(false)));
}
