//! The pins of Rust port slice 26, the set merge source
//! slice. Every name PORT26-1 to PORT26-5 carry stands
//! here as a test against the reader, each one able to
//! fail on the reading it pins.

use stillgate::yaml::{parse_yaml, python_repr};

/// The reading of a document in its repr form, the form in
/// which these pins compare values.
fn reads(doc: &str) -> Option<String> {
    parse_yaml(doc).map(|value| python_repr(&value))
}

// PORT26-1, a set standing as a merge source at a direct
// merge key.

#[test]
fn test_port26_a_set_merges_at_a_direct_merge_key() {
    // The flow cell.
    assert_eq!(
        reads("{<<: !!set {a, b}, c: 3}"),
        Some("{'a': None, 'b': None, 'c': 3}".to_string())
    );
    // The block set cell, its members written as explicit
    // keys.
    assert_eq!(
        reads("<<: !!set\n  ? a\n  ? b\nc: 3\n"),
        Some("{'a': None, 'b': None, 'c': 3}".to_string())
    );
    // The merge written second cell, the merged pairs
    // standing in front of the explicit pairs.
    assert_eq!(
        reads("{c: 3, <<: !!set {a}}"),
        Some("{'a': None, 'c': 3}".to_string())
    );
    // The nested cell, the set source standing at a
    // mapping value.
    assert_eq!(
        reads("{k: {<<: !!set {a}}}"),
        Some("{'k': {'a': None}}".to_string())
    );
    // The nested cell in block dress, the set source
    // standing at a mapping value in a block mapping.
    assert_eq!(
        reads("k:\n  <<: !!set\n    ? a\n"),
        Some("{'k': {'a': None}}".to_string())
    );
}

#[test]
fn test_port26_a_set_merges_behind_an_alias_and_a_merge_tag() {
    // The block alias cell, a set bound under an anchor
    // and a derived mapping merging the alias.
    assert_eq!(
        reads("base: &s !!set\n  ? x\n  ? y\nderived:\n  <<: *s\n  z: 1\n"),
        Some("{'base': {'x', 'y'}, 'derived': {'x': None, 'y': None, 'z': 1}}".to_string())
    );
    // The alias key form cell, a set bound at a value and
    // merged inside a nested mapping.
    assert_eq!(
        reads("top: &s !!set {x}\nnested:\n  <<: *s\n"),
        Some("{'top': {'x'}, 'nested': {'x': None}}".to_string())
    );
    // The merge tag cell, the merge key standing under
    // the merge tag.
    assert_eq!(
        reads("{!!merge <<: !!set {a}}"),
        Some("{'a': None}".to_string())
    );
    // The flow sequence pair cell, the set standing as
    // the pair value behind a merge tagged key.
    assert_eq!(
        reads("[!!merge foo: !!set {a, b}]"),
        Some("[{'a': None, 'b': None}]".to_string())
    );
}

// PORT26-1 at its limit, a member standing written with
// a value the set construction discards whole before the
// expansion sees the source.

#[test]
fn test_port26_a_member_written_with_a_value_merges_with_the_null_value_standing_behind_it() {
    // The written value cell at the direct seat.
    assert_eq!(reads("{<<: !!set {a: 7}}"), Some("{'a': None}".to_string()));
    // The written value cell in block dress, a written
    // member standing beside a bare member in the one
    // source.
    assert_eq!(
        reads("<<: !!set\n  ? a\n  : 7\n  ? b\nc: 3\n"),
        Some("{'a': None, 'b': None, 'c': 3}".to_string())
    );
    // The written value cell behind an alias, the set
    // itself reading as the set it is at its own
    // standing.
    assert_eq!(
        reads("base: &s !!set {a: 7}\nderived:\n  <<: *s\n"),
        Some("{'base': {'a'}, 'derived': {'a': None}}".to_string())
    );
    // The written value cell inside a list of sources.
    assert_eq!(
        reads("{<<: [!!set {a: 7}, {b: 2}]}"),
        Some("{'b': 2, 'a': None}".to_string())
    );
}

// PORT26-2, a set standing among a list of sources.

#[test]
fn test_port26_a_set_merges_inside_a_list_of_sources() {
    // The set first cell.
    assert_eq!(
        reads("{<<: [!!set {a}, {b: 2}]}"),
        Some("{'b': 2, 'a': None}".to_string())
    );
    // The set behind a mapping cell.
    assert_eq!(
        reads("{<<: [{b: 2}, !!set {a}]}"),
        Some("{'a': None, 'b': 2}".to_string())
    );
    // The two sets cell.
    assert_eq!(
        reads("{<<: [!!set {a}, !!set {b}]}"),
        Some("{'b': None, 'a': None}".to_string())
    );
    // The block list cell, the list standing at a block
    // mapping's merge key.
    assert_eq!(
        reads("derived:\n  <<:\n    - !!set {a}\n    - b: 2\n"),
        Some("{'derived': {'b': 2, 'a': None}}".to_string())
    );
}

// PORT26-3, the carrying standings over a merged set.

#[test]
fn test_port26_the_carrying_standings_hold_over_a_merged_set() {
    // The explicit override cell.
    assert_eq!(reads("{<<: !!set {a}, a: 1}"), Some("{'a': 1}".to_string()));
    // The repeated member cell, the member standing read
    // once.
    assert_eq!(
        reads("{<<: !!set {a, a}, b: 1}"),
        Some("{'a': None, 'b': 1}".to_string())
    );
    // The empty set cell, an empty source merging
    // nothing.
    assert_eq!(reads("{<<: !!set {}, a: 1}"), Some("{'a': 1}".to_string()));
}

// PORT26-4, the borders around a merged set.

#[test]
fn test_port26_the_borders_around_a_merged_set_stand() {
    // The set alone cell.
    assert_eq!(reads("!!set {a, b}"), Some("{'a', 'b'}".to_string()));
    // The set as key cell.
    assert_eq!(reads("{!!set {a}: 1}"), None);
    // The scalar source cell.
    assert_eq!(reads("{<<: foo}"), None);
    // The scalar list source cell.
    assert_eq!(reads("{<<: [a, b]}"), None);
    // The mapping source cell.
    assert_eq!(
        reads("{<<: {a: 1}, b: 2}"),
        Some("{'a': 1, 'b': 2}".to_string())
    );
    // The aliased set cell, an anchored set bound and
    // aliased as a plain value.
    assert_eq!(
        reads("a: &s !!set {x}\nb: *s\n"),
        Some("{'a': {'x'}, 'b': {'x'}}".to_string())
    );
    // The container member cell, a set carrying a
    // container member standing as a source.
    assert_eq!(reads("{<<: !!set {[a]: 1}}"), None);
    // The omap source cell, its refusal standing moved
    // by PORT27, the slice that takes the seat this
    // border named as standing outside this slice, the
    // merged reading standing as PORT27-1 restates it.
    assert_eq!(reads("{<<: !!omap [a: 1]}"), Some("{'a': 1}".to_string()));
    // The pairs source cell, moved by the same slice
    // the same way.
    assert_eq!(reads("{<<: !!pairs [a: 1]}"), Some("{'a': 1}".to_string()));
}

// PORT26-5 at the charge, a set source standing charged
// at the expansion bound as a mapping source is charged.

#[test]
fn test_port26_a_set_source_stands_charged_at_the_expansion_bound() {
    // The cell beneath the bound, the anchored set merged
    // at twelve hundred single merge mappings and reading
    // whole at every one of them.
    let mut beneath = String::from("base: &s !!set {a, b}\n");
    let mut expected = String::from("{'base': {'a', 'b'}");
    for i in 0..1200 {
        beneath += &format!("d{}:\n  <<: *s\n", i);
        expected += &format!(", 'd{}': {{'a': None, 'b': None}}", i);
    }
    expected += "}";
    assert_eq!(reads(&beneath), Some(expected));
    // The bound cell, the same set merged at fifteen
    // hundred single merge mappings and refusing on the
    // charge the set arm carries.
    let mut at_bound = String::from("base: &s !!set {a, b}\n");
    for i in 0..1500 {
        at_bound += &format!("d{}:\n  <<: *s\n", i);
    }
    assert_eq!(reads(&at_bound), None);
}
