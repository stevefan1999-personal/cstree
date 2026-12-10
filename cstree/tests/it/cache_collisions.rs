use cstree::{
    build::{GreenNodeBuilder, NodeCache},
    green::GreenNode,
    interning::{InternKey, Interner, TokenInterner, new_interner},
};

use super::{SyntaxKind, SyntaxNode};

const FIRST: [&str; 3] = ["081b", "044b", "04c3"];
const SECOND: [&str; 3] = ["0415", "0b9d", "054a"];
// These distinct children have the same cached 32-bit hash, 0xece583f6.
const INTERNED_KEYS: [(u32, &str); 6] = [
    (350, "081b"),
    (487, "0b9d"),
    (1190, "054a"),
    (1449, "0415"),
    (3497, "04c3"),
    (3735, "044b"),
];

fn cache() -> NodeCache<'static> {
    let mut interner = new_interner();
    let max_key = INTERNED_KEYS.iter().map(|&(key, _)| key).max().unwrap();
    for key in 0..=max_key {
        let text = INTERNED_KEYS
            .iter()
            .find_map(|&(candidate, text)| (candidate == key).then_some(text))
            .map_or_else(|| format!("unused_{key}"), str::to_owned);
        assert_eq!(interner.get_or_intern(&text).into_u32(), key);
    }
    NodeCache::from_interner(interner)
}

fn add_node(builder: &mut GreenNodeBuilder<'_, '_, SyntaxKind, TokenInterner>, tokens: &[&str]) {
    builder.start_node(SyntaxKind(1));
    for text in tokens {
        builder.token(SyntaxKind(0), text);
    }
    builder.finish_node();
}

fn build_node(cache: &mut NodeCache<'_>, tokens: &[&str]) -> GreenNode {
    let mut builder = GreenNodeBuilder::with_cache(cache);
    add_node(&mut builder, tokens);
    builder.finish().0
}

#[test]
fn sibling_nodes_with_colliding_hashes_keep_their_text() {
    let mut cache = cache();
    let mut builder = GreenNodeBuilder::with_cache(&mut cache);
    builder.start_node(SyntaxKind(2));
    add_node(&mut builder, &FIRST);
    add_node(&mut builder, &SECOND);
    builder.finish_node();
    let (tree, _) = builder.finish();
    let tree: SyntaxNode = SyntaxNode::new_root(tree);
    let texts: Vec<_> = tree.children().map(|node| node.display(cache.interner())).collect();
    assert_eq!(texts, [FIRST.concat(), SECOND.concat()]);
}

#[test]
fn reused_cache_distinguishes_colliding_nodes_and_preserves_repeated_nodes() {
    let mut cache = cache();
    let first = build_node(&mut cache, &FIRST);
    let second = build_node(&mut cache, &SECOND);
    let repeated = build_node(&mut cache, &FIRST);
    assert_eq!(first, repeated);
    assert_ne!(first, second);
    let tree: SyntaxNode = SyntaxNode::new_root(second);
    assert_eq!(tree.display(cache.interner()), SECOND.concat());
}
