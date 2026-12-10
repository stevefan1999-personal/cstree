use std::rc::Rc;

use cstree::{
    Syntax,
    green::GreenNode,
    interning::{Resolver, TokenKey},
    syntax::SyntaxNode,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, cstree::Syntax)]
#[repr(u32)]
enum Kind {
    Root,
}

struct LocalResolver(Rc<String>);

impl Resolver for LocalResolver {
    fn try_resolve(&self, _: TokenKey) -> Option<&str> {
        Some(self.0.as_str())
    }
}

fn main() {
    let tree = GreenNode::new(Kind::Root.into_raw(), core::iter::empty());
    SyntaxNode::<Kind>::new_root_with_resolver(tree, LocalResolver(Rc::new("text".into())));
}
