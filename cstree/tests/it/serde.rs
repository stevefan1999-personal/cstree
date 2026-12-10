use crate::{ResolvedNode, build_recursive, build_tree_with_cache};

use super::{Element, SyntaxKind, SyntaxNode};
use cstree::{
    build::{GreenNodeBuilder, NodeCache},
    interning::new_interner,
    util::NodeOrToken,
};
use serde_test::Token;
use std::fmt;

/// Macro for generating a list of `serde_test::Token`s using a simpler DSL.
macro_rules! event_tokens {
    ($($name:ident($($token:tt)*)),*) => {
        [
            $(
                event_tokens!(@token, $name($($token)*))
            ),*
        ].concat()
    };

    (@token, token($kind:expr, $str:expr)) => {
        event_tokens!(@token, token_text($kind, Token::BorrowedStr($str)))
    };

    (@token, token_text($kind:expr, $text:expr)) => {
        [
            Token::Struct { name: "Event", len: 2 },
            Token::BorrowedStr("t"),
            Token::UnitVariant{ name: "Event", variant: "Token" },
            Token::BorrowedStr("c"),
            Token::Tuple { len: 2 },
            Token::U32($kind),
            $text,
            Token::TupleEnd,
            Token::StructEnd,
        ].as_ref()
    };

    (@token, node($kind:expr, $data:expr)) => {
        [
            Token::Struct { name: "Event", len: 2 },
            Token::BorrowedStr("t"),
            Token::UnitVariant{ name: "Event", variant: "EnterNode" },
            Token::BorrowedStr("c"),
            Token::Tuple { len: 2 },
            Token::U32($kind),
            Token::Bool($data),
            Token::TupleEnd,
            Token::StructEnd,
        ].as_ref()
    };

    (@token, leave_node()) => {
        [
            Token::Struct { name: "Event", len: 1 },
            Token::BorrowedStr("t"),
            Token::UnitVariant{ name: "Event", variant: "LeaveNode" },
            Token::StructEnd,
        ].as_ref()
    };

    (@token, data($data:expr)) => {
        [Token::Str($data)].as_ref()
    };

    (@token, seq($len:expr)) => {
        [Token::Seq { len: Option::Some($len) }].as_ref()
    };

    (@token, seq_end()) => {
        [Token::SeqEnd].as_ref()
    };

    (@token, tuple($len:expr)) => {
        [Token::Tuple { len: $len }].as_ref()
    };

    (@token, tuple_end()) => {
        [Token::TupleEnd].as_ref()
    };

    (@token,) => {};
}

fn three_level_tree_with_data_tokens() -> Vec<Token> {
    event_tokens!(
        tuple(2),
        seq(14),
        node(0, true),
        node(1, true),
        node(2, true),
        token(3, "foo"),
        token(4, "bar"),
        leave_node(),
        token(5, "baz"),
        leave_node(),
        node(6, true),
        token(7, "pub"),
        token(8, "fn"),
        token(9, "tree"),
        leave_node(),
        leave_node(),
        seq_end(),
        seq(4),
        data("1"),
        data("2"),
        data("3"),
        data("4"),
        seq_end(),
        tuple_end()
    )
}

fn three_level_tree_tokens() -> Vec<Token> {
    event_tokens!(
        tuple(2),
        seq(14),
        node(0, false),
        node(1, false),
        node(2, false),
        token(3, "foo"),
        token(4, "bar"),
        leave_node(),
        token(5, "baz"),
        leave_node(),
        node(6, false),
        token(7, "pub"),
        token(8, "fn"),
        token(9, "tree"),
        leave_node(),
        leave_node(),
        seq_end(),
        seq(0),
        seq_end(),
        tuple_end()
    )
}

struct NonSerializable;

/// Serializable SyntaxNode that doesn't have a identity `PartialEq` implementation,
/// but checks if both trees have equal nodes and tokens.
struct TestNode {
    node:      ResolvedNode<String>,
    with_data: bool,
}

impl TestNode {
    fn new(node: ResolvedNode<String>) -> Self {
        Self { node, with_data: false }
    }

    fn with_data(node: ResolvedNode<String>) -> Self {
        Self { node, with_data: true }
    }
}

impl fmt::Debug for TestNode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.node, f)
    }
}

impl serde::Serialize for TestNode {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        if self.with_data {
            self.node.as_serialize_with_data().serialize(serializer)
        } else {
            self.node.serialize(serializer)
        }
    }
}

impl<'de> serde::Deserialize<'de> for TestNode {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        Ok(Self {
            node:      ResolvedNode::deserialize(deserializer)?,
            with_data: true,
        })
    }
}

impl PartialEq for TestNode {
    fn eq(&self, other: &TestNode) -> bool {
        self.node.kind() == other.node.kind()
            && self.node.get_data() == other.node.get_data()
            && self.node.text_range() == other.node.text_range()
            && self
                .node
                .children_with_tokens()
                .zip(other.node.children_with_tokens())
                .all(|(this, other)| match (this, other) {
                    (NodeOrToken::Node(this), NodeOrToken::Node(other)) => {
                        TestNode::new(this.clone()) == TestNode::new(other.clone())
                    }
                    (NodeOrToken::Token(this), NodeOrToken::Token(other)) => {
                        this.kind() == other.kind()
                            && this.text_range() == other.text_range()
                            && this.text() == other.text()
                    }
                    _ => unreachable!(),
                })
    }
}

#[rustfmt::skip]
fn three_level_tree() -> Element<'static> {
    use Element::*;

    Node(vec![
        Node(vec![
             Node(vec![
                  Token("foo"),
                  Token("bar")
             ]),
             Token("baz")
        ]),
        Node(vec![
             Token("pub"),
             Token("fn"),
             Token("tree")
        ]),
    ])
}

fn build_tree(root: Element<'_>) -> ResolvedNode<String> {
    let mut builder: GreenNodeBuilder<SyntaxKind> = GreenNodeBuilder::new();
    build_recursive(&root, &mut builder, 0);
    let (node, cache) = builder.finish();
    SyntaxNode::new_root_with_resolver(node, cache.unwrap().into_interner().unwrap())
}

fn attach_data(node: &SyntaxNode<String>) {
    node.descendants().enumerate().for_each(|(idx, node)| {
        node.set_data(format!("{}", idx + 1));
    });
}

#[test]
fn serialize_tree_with_data_with_resolver() {
    let mut interner = new_interner();
    let mut cache = NodeCache::with_interner(&mut interner);

    let root = three_level_tree();
    let root = build_tree_with_cache(&root, &mut cache);
    let tree = SyntaxNode::<String>::new_root(root.clone());
    attach_data(&tree);

    let serialized = serde_json::to_string(&tree.as_serialize_with_data_with_resolver(&interner)).unwrap();
    let deserialized: TestNode = serde_json::from_str(&serialized).unwrap();

    let expected = SyntaxNode::new_root_with_resolver(root, interner);
    attach_data(&expected);
    assert_eq!(TestNode::new(expected), deserialized);
}

#[test]
fn serialize_tree_with_resolver() {
    let mut interner = new_interner();
    let mut cache = NodeCache::with_interner(&mut interner);

    let root = three_level_tree();
    let root = build_tree_with_cache(&root, &mut cache);
    let tree = SyntaxNode::<NonSerializable>::new_root(root.clone());

    let serialized = serde_json::to_string(&tree.as_serialize_with_resolver(&interner)).unwrap();
    let deserialized: TestNode = serde_json::from_str(&serialized).unwrap();

    let expected = SyntaxNode::new_root_with_resolver(root, interner);
    assert_eq!(TestNode::new(expected), deserialized);
}

#[test]
fn serialize_tree_with_data() {
    let tree = build_tree(three_level_tree());
    let tree = TestNode::with_data(tree);
    attach_data(&tree.node);

    serde_test::assert_tokens(&tree, three_level_tree_with_data_tokens().as_slice());
}

#[test]
fn serialize_tree_without_data() {
    let tree = build_tree(three_level_tree());
    let tree = TestNode::new(tree);

    serde_test::assert_tokens(&tree, three_level_tree_tokens().as_slice());
}

#[test]
fn token_text_roundtrips_in_json() {
    let texts = [
        "plain",
        "line\nbreak",
        "back\\slash",
        "quoted \"text\"",
        "Grüße 世界 🦀",
        "",
        "line\nbreak",
    ];
    let tree = build_tree(Element::Node(texts.iter().copied().map(Element::Token).collect()));
    let serialized = serde_json::to_vec(&tree).unwrap();
    let from_slice: ResolvedNode<String> = serde_json::from_slice(&serialized).unwrap();
    let from_reader: ResolvedNode<String> = serde_json::from_reader(serialized.as_slice()).unwrap();
    drop(serialized);

    for deserialized in [from_slice, from_reader] {
        let tokens: Vec<_> = deserialized
            .children_with_tokens()
            .map(|element| element.into_token().unwrap())
            .collect();
        assert_eq!(tokens.iter().map(|token| token.text()).collect::<Vec<_>>(), texts);
        assert_eq!(tokens[1].text_key(), tokens[6].text_key());
        assert!(tokens[1].text_key().is_some());
        assert_eq!(TestNode::new(tree.clone()), TestNode::new(deserialized));
    }
}

#[test]
fn deserialize_borrowed_transient_and_owned_token_text() {
    let text = "line\nbreak\\\"世界";
    let tree = TestNode::new(build_tree(Element::Node(vec![Element::Token(text)])));

    for token in [Token::BorrowedStr(text), Token::Str(text), Token::String(text)] {
        let tokens = event_tokens!(
            tuple(2),
            seq(3),
            node(0, false),
            token_text(1, token),
            leave_node(),
            seq_end(),
            seq(0),
            seq_end(),
            tuple_end()
        );
        serde_test::assert_de_tokens(&tree, &tokens);
    }
}

#[test]
fn deserialize_rejects_non_string_token_text() {
    for text in [
        serde_json::Value::Null,
        serde_json::json!(42),
        serde_json::json!(["text"]),
    ] {
        let serialized = serde_json::json!([
            [
                { "t": "EnterNode", "c": [0, false] },
                { "t": "Token", "c": [1, text] },
                { "t": "LeaveNode" }
            ],
            []
        ]);
        let error = serde_json::from_value::<ResolvedNode>(serialized).unwrap_err();
        assert_eq!(error.classify(), serde_json::error::Category::Data);
    }
}

#[test]
fn deserialize_rejects_invalid_string_encoding() {
    let prefix = br#"[[{"t":"EnterNode","c":[0,false]},{"t":"Token","c":[1,""#;
    let suffix = br#""]},{"t":"LeaveNode"}],[]]"#;
    for text in [br"\q".as_slice(), br"\uD800", b"\xff"] {
        let serialized = [prefix.as_slice(), text, suffix.as_slice()].concat();
        let error = serde_json::from_slice::<ResolvedNode>(&serialized).unwrap_err();
        assert_eq!(error.classify(), serde_json::error::Category::Syntax);
    }
}
