//! The pins of Rust port slice 27, the omap and pairs
//! merge source slice. Every name PORT27-1 to PORT27-5
//! carry stands here as a test against the reader, each
//! one able to fail on the reading it pins.

use stillgate::yaml::{parse_yaml, python_repr};

/// The reading of a document in its repr form, the form in
/// which these pins compare values.
fn reads(doc: &str) -> Option<String> {
    parse_yaml(doc).map(|value| python_repr(&value))
}

// PORT27-1, an omap or pairs value standing as a merge
// source at a direct merge key.

#[test]
fn test_port27_an_omap_or_pairs_value_merges_at_a_direct_merge_key() {
    // The flow omap cell.
    assert_eq!(
        reads("{<<: !!omap [{a: 1}, {b: 2}], c: 3}"),
        Some("{'b': 2, 'a': 1, 'c': 3}".to_string())
    );
    // The flow pairs cell.
    assert_eq!(
        reads("{<<: !!pairs [{a: 1}, {b: 2}], c: 3}"),
        Some("{'b': 2, 'a': 1, 'c': 3}".to_string())
    );
    // The block omap cell.
    assert_eq!(
        reads("c: 3\n<<: !!omap\n  - a: 1\n  - b: 2\n"),
        Some("{'b': 2, 'a': 1, 'c': 3}".to_string())
    );
    // The merge written second cell, the merged pairs
    // standing in front of the explicit pairs.
    assert_eq!(
        reads("{c: 3, <<: !!omap [{a: 1}, {b: 2}]}"),
        Some("{'b': 2, 'a': 1, 'c': 3}".to_string())
    );
    // The nested cell, the pairs source standing at a
    // mapping value.
    assert_eq!(
        reads("{k: {<<: !!pairs [{a: 1}]}}"),
        Some("{'k': {'a': 1}}".to_string())
    );
    // The nested cell in block dress, the omap source
    // standing at a mapping value in a block mapping.
    assert_eq!(
        reads("k:\n  <<: !!omap\n    - a: 1\n"),
        Some("{'k': {'a': 1}}".to_string())
    );
}

#[test]
fn test_port27_an_omap_or_pairs_value_merges_behind_an_alias_and_a_merge_tag() {
    // The block alias omap cell, a pairs value bound
    // under an anchor and a derived mapping merging the
    // alias.
    assert_eq!(
        reads("base: &p !!omap [{a: 1}, {b: 2}]\nsub:\n  <<: *p\n  c: 3\n"),
        Some("{'base': [('a', 1), ('b', 2)], 'sub': {'b': 2, 'a': 1, 'c': 3}}".to_string())
    );
    // The alias pairs cell.
    assert_eq!(
        reads("base: &p !!pairs [{a: 1}]\nsub:\n  <<: *p\n"),
        Some("{'base': [('a', 1)], 'sub': {'a': 1}}".to_string())
    );
    // The merge tag cell, the merge key standing under
    // the merge tag.
    assert_eq!(
        reads("{!!merge <<: !!omap [{a: 1}]}"),
        Some("{'a': 1}".to_string())
    );
    // The flow sequence pair cell, the omap value
    // standing as the pair value behind a merge tagged
    // key.
    assert_eq!(
        reads("[!!merge foo: !!omap [{a: 1}, {b: 2}]]"),
        Some("[{'b': 2, 'a': 1}]".to_string())
    );
    // The anchored at the merge site cell, the source
    // bound under an anchor standing on the merge key
    // itself.
    assert_eq!(
        reads("{<<: &p !!omap [{a: 1}], c: 3}"),
        Some("{'a': 1, 'c': 3}".to_string())
    );
}

// PORT27-1 at its limit, a source whose entry does not
// stand as one pair free of a merge key, and the shapes
// beside it that the conversion refuses where the
// runtime flattening merges without constructing.

#[test]
fn test_port27_a_merge_source_whose_entry_does_not_stand_as_one_pair_free_of_a_merge_key_still_refuses(
) {
    // The two pair entry cell.
    assert_eq!(reads("{<<: !!omap [{a: 1, b: 2}]}"), None);
    // The merge carried entry cell.
    assert_eq!(reads("{<<: !!omap [{<<: {a: 1}}]}"), None);
    // The mapping node under the tag cell.
    assert_eq!(reads("{<<: !!omap {a: 1}}"), None);
    // The set tagged entry cell.
    assert_eq!(reads("<<: !!omap [!!set {a: null}]\n"), None);
    // The merge plus plain entry cell, an entry
    // carrying a merge key beside a plain pair.
    assert_eq!(reads("{<<: !!omap [{a: 1}, {<<: {x: 1}, b: 2}]}"), None);
    // The empty entry cell.
    assert_eq!(reads("{<<: !!omap [{}]}"), None);
    // The set tagged entry cell in pairs dress, the
    // same shape standing inside a pairs source.
    assert_eq!(reads("<<: !!pairs [!!set {a: null}]\n"), None);
}

// PORT27-2, an omap or pairs value standing as an item
// of a list standing as a merge source.

#[test]
fn test_port27_an_omap_or_pairs_value_inside_a_list_of_sources_still_refuses() {
    // The omap first cell.
    assert_eq!(reads("{<<: [!!omap [{a: 1}], {b: 2}]}"), None);
    // The pairs behind a mapping cell.
    assert_eq!(reads("{<<: [{b: 2}, !!pairs [{a: 1}, {c: 3}]]}"), None);
    // The two omaps cell.
    assert_eq!(reads("{<<: [!!omap [{a: 1}], !!omap [{b: 2}]]}"), None);
    // The mapping list control cell, a list of mapping
    // sources merging as it merges tonight.
    assert_eq!(
        reads("{<<: [{a: 1}, {b: 2}]}"),
        Some("{'b': 2, 'a': 1}".to_string())
    );
}

// PORT27-3, the merged order and duplicates of an omap
// or pairs source.

#[test]
fn test_port27_the_merged_order_and_duplicates_of_an_omap_or_pairs_source_stand() {
    // The reversed order cell, the merged pairs standing
    // in the reverse of the order the source writes its
    // entries.
    assert_eq!(
        reads("{<<: !!omap [{b: 2}, {a: 1}]}"),
        Some("{'a': 1, 'b': 2}".to_string())
    );
    // The repeated key across entries cell, the earlier
    // entry taking the standing.
    assert_eq!(
        reads("{<<: !!omap [{a: 1}, {b: 2}, {a: 3}]}"),
        Some("{'a': 1, 'b': 2}".to_string())
    );
    // The pairs earliest entry cell, the same standing
    // under the pairs tag.
    assert_eq!(
        reads("{<<: !!pairs [{a: 1}, {b: 2}, {a: 3}]}"),
        Some("{'a': 1, 'b': 2}".to_string())
    );
    // The explicit override cell, an explicit pair of
    // the carrying mapping taking its standing over a
    // merged pair of the same key.
    assert_eq!(
        reads("a: 9\n<<: !!omap [{a: 1}, {b: 2}]\n"),
        Some("{'b': 2, 'a': 9}".to_string())
    );
    // The empty source cell, an empty source merging
    // nothing.
    assert_eq!(reads("{<<: !!omap [], c: 3}"), Some("{'c': 3}".to_string()));
}

// PORT27-4, the borders around a merged omap or pairs
// value.

#[test]
fn test_port27_the_borders_around_a_merged_omap_or_pairs_value_stand() {
    // The value alone cell.
    assert_eq!(
        reads("!!omap [{a: 1}, {b: 2}]"),
        Some("[('a', 1), ('b', 2)]".to_string())
    );
    // The pairs alone cell.
    assert_eq!(
        reads("!!pairs [{a: 1}, {a: 2}]"),
        Some("[('a', 1), ('a', 2)]".to_string())
    );
    // The value as key cell.
    assert_eq!(reads("{!!omap [{a: 1}]: 1}"), None);
    // The scalar source cell.
    assert_eq!(reads("{<<: abc}"), None);
    // The mapping source cell.
    assert_eq!(
        reads("{<<: {a: 1}, b: 2}"),
        Some("{'a': 1, 'b': 2}".to_string())
    );
    // The set source cell.
    assert_eq!(
        reads("{<<: !!set {a}, b: 2}"),
        Some("{'a': None, 'b': 2}".to_string())
    );
    // The aliased plain value cell, an anchored pairs
    // value bound and aliased as a plain value.
    assert_eq!(
        reads("a: &p !!omap [{x: 1}]\nb: *p\n"),
        Some("{'a': [('x', 1)], 'b': [('x', 1)]}".to_string())
    );
    // The aliased plain value cell in pairs dress, an
    // anchored pairs value under the pairs tag bound
    // and aliased as a plain value.
    assert_eq!(
        reads("a: &p !!pairs [{x: 1}]\nb: *p\n"),
        Some("{'a': [('x', 1)], 'b': [('x', 1)]}".to_string())
    );
    // The non mapping entry cell, a source whose entry
    // is not a mapping refusing whole.
    assert_eq!(reads("{<<: !!omap [abc]}"), None);
    // The wrong kind alone cell, a value under the tag
    // standing over a node of the wrong kind standing
    // alone.
    assert_eq!(reads("!!omap {a: 1}\n"), None);
}

// PORT27-5 at the charge, a pairs source standing
// charged at the expansion bound as a mapping source is
// charged.

#[test]
fn test_port27_an_omap_or_pairs_source_stands_charged_at_the_expansion_bound() {
    // The cell beneath the bound, the anchored omap
    // merged at twelve hundred single merge mappings and
    // reading whole at every one of them.
    let mut beneath = String::from("base: &p !!omap [{a: 1}, {b: 2}, {c: 3}]\n");
    let mut expected = String::from("{'base': [('a', 1), ('b', 2), ('c', 3)]");
    for i in 0..1200 {
        beneath += &format!("d{}:\n  <<: *p\n", i);
        expected += &format!(", 'd{}': {{'c': 3, 'b': 2, 'a': 1}}", i);
    }
    expected += "}";
    assert_eq!(reads(&beneath), Some(expected));
    // The bound cell, the same omap merged at fifteen
    // hundred single merge mappings and refusing on the
    // charge the pairs arm carries.
    let mut at_bound = String::from("base: &p !!omap [{a: 1}, {b: 2}, {c: 3}]\n");
    for i in 0..1500 {
        at_bound += &format!("d{}:\n  <<: *p\n", i);
    }
    assert_eq!(reads(&at_bound), None);
}
