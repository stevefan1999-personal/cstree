use std::cell::Cell;

use cstree::syntax::SyntaxNode;

#[derive(Debug, Clone, Copy, PartialEq, Eq, cstree::Syntax)]
#[repr(u32)]
enum Kind {
    Root,
}

fn require_send<T: Send>() {}
fn require_sync<T: Sync>() {}

fn main() {
    require_send::<SyntaxNode<Kind, Cell<u32>>>();
    require_sync::<SyntaxNode<Kind, Cell<u32>>>();
}
