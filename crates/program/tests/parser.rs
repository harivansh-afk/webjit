use serde_json::{json, Value};
use webjit_core::{Stmt, Target};
use webjit_program::parse;

fn statement(source: &str, expected: Value) {
    let p = parse(source).unwrap();
    assert_eq!(p.steps.len(), 1);
    // Check provided fields and defaults via a full serde round trip.
    let actual = serde_json::to_value(&p.steps[0]).unwrap();
    for (k, v) in expected.as_object().unwrap() {
        assert_eq!(&actual[k], v, "{source}: {k}");
    }
    assert_eq!(serde_json::from_value::<Stmt>(actual).unwrap(), p.steps[0]);
}
macro_rules! forms { ($($name:ident: $src:expr => $expected:expr;)*) => { $(#[test] fn $name() { statement($src, $expected); })* }; }
forms! {
    navigate: "navigate https://example.com/login" => json!({"op":"navigate","url":"https://example.com/login"});
    navigate_quoted: "navigate \"https://example.com/login\"" => json!({"url":"https://example.com/login"});
    click: "click button \"Save\"" => json!({"op":"click","target":{"role":"button","name":"Save","index":0,"ref":null}});
    fill: "fill textbox \"Email\" = \"a@b.c\"" => json!({"op":"fill","text":"a@b.c","submit":false});
    submit: "fill textbox \"Email\" = \"a@b.c\" submit" => json!({"submit":true,"text":"a@b.c"});
    select: "select combobox \"Country\" = \"United States\"" => json!({"op":"select","value":"United States"});
    key: "key Control+Enter" => json!({"op":"key","keys":"Control+Enter"});
    scroll_default: "scroll" => json!({"op":"scroll","dy":800});
    scroll_negative: "scroll -240" => json!({"dy":-240});
    expect_url: "expect url **/dashboard*" => json!({"op":"expect","url":"**/dashboard*","absent":false});
    expect_text: "expect text \"Welcome back\"" => json!({"text":"Welcome back"});
    absent_text: "expect !text \"Error\"" => json!({"text":"Error","absent":true});
    expect_target: "expect button \"Save\"" => json!({"target":{"role":"button","name":"Save","index":0,"ref":null}});
    absent_target: "expect !button \"Delete\"" => json!({"absent":true,"target":{"role":"button","name":"Delete","index":0,"ref":null}});
    read: "read title = heading \"Welcome\"" => json!({"op":"read","var":"title","all":false,"pattern":null});
    read_all: "read all titles = heading \"Welcome\"" => json!({"var":"titles","all":true});
    read_regex: r"read total = /Total: (\d+)/" => json!({"var":"total","pattern":r"Total: (\d+)","target":null});
    return_template: "return Done: {total}" => json!({"op":"return","answer":"Done: {total}"});
    escapes: r#"fill textbox "Say \"hello\"" = 'It\'s #1' submit"# => json!({"text":"It's #1","submit":true,"target":{"role":"textbox","name":"Say \"hello\"","index":0,"ref":null}});
    arbitrary_escape: r#"fill textbox = "a\nb\\c""# => json!({"text":"anb\\c"});
    uppercase_op: "SCROLL 50" => json!({"op":"scroll","dy":50});
    return_multiline: "return First {title}\n  Second line\n\n# Answer comment\nclick is prose\n" => json!({"answer":"First {title}\n  Second line\n\n# Answer comment\nclick is prose"});
    absent_url: "expect !url '**/dashboard*'" => json!({"url":"**/dashboard*","absent":true});
    all_regex: "read all n = /foo/" => json!({"pattern":"foo","all":false});
}
macro_rules! targets { ($($name:ident: $src:expr => $t:expr;)*) => { $(#[test] fn $name() { assert_eq!(parse(&format!("click {}", $src)).unwrap().steps, vec![Stmt::Click { target: $t }]); })* }; }
targets! {
    role_name: "button \"Save\"" => Target { role:"button".into(), name:"Save".into(), ..Default::default() };
    indexed: "button \"Save\" @3" => Target { role:"button".into(), name:"Save".into(), index:2, ..Default::default() };
    name_only: "\"Save\"" => Target { name:"Save".into(), ..Default::default() };
    role_only: "button" => Target { role:"button".into(), ..Default::default() };
    ref_only: "e12" => Target { r#ref:Some(12), ..Default::default() };
    quoted_ref: "\"e12\"" => Target { name:"e12".into(), ..Default::default() };
    quoted_index: "button \"@2\"" => Target { role:"button".into(), name:"@2".into(), ..Default::default() };
}
macro_rules! errors { ($($name:ident: $src:expr => $msg:expr;)*) => { $(#[test] fn $name() { assert!(parse($src).unwrap_err().to_string().contains($msg)); })* }; }
errors! {
    unknown: "dance now" => "unknown statement 'dance'";
    fill_no_equal: "fill textbox \"Email\" \"value\"" => "fill needs `target = \"text\"`";
    select_no_equal: "select combobox \"Country\"" => "select needs `target = \"text\"`";
    read_no_equal: "read total" => "read needs `var = target|/regex/`";
    click_no_target: "click" => "missing target";
    fill_no_target: "fill = \"value\"" => "missing target";
    expect_no_target: "expect !" => "missing target";
    read_no_target: "read title =" => "missing target";
    empty: "" => "empty program";
    only_comments: "\n # Only a comment\n" => "empty program";
    invalid_scroll: "scroll abc" => "invalid scroll";
    overflowing_ref: "click e99999999999999999999999999" => "ref out of range";
}
#[test]
fn comments_and_order() {
    let p = parse("\n # Start\n\n navigate https://example.com\n# Read\n scroll\nreturn done\n")
        .unwrap();
    assert_eq!(
        p.steps.iter().map(Stmt::op).collect::<Vec<_>>(),
        ["navigate", "scroll", "return"]
    );
}
#[test]
fn statement_limit() {
    assert!(parse(&"scroll\n".repeat(61))
        .unwrap_err()
        .to_string()
        .contains("60"));
}

#[test]
fn variable_targets_round_trip_in_every_target_position() {
    let source = "click {next_button}\nfill {field} = value\nselect {menu} = Option\nexpect {next_button}\nread x = {next_button}";
    let p = parse(source).unwrap();
    assert_eq!(
        webjit_program::parse_target("{next_button}")
            .unwrap()
            .variable
            .as_deref(),
        Some("next_button")
    );
    assert_eq!(parse(&webjit_program::unparse(&p)).unwrap(), p);
    assert_eq!(
        webjit_program::parse_target("\"{literal}\"")
            .unwrap()
            .variable,
        None
    );
}

#[test]
fn screenshot_roundtrip_and_arguments() {
    let p = parse("screenshot").unwrap();
    assert_eq!(p.steps, [Stmt::Screenshot]);
    assert_eq!(webjit_program::unparse(&p), "screenshot");
    assert!(parse("screenshot extra").is_err());
}

#[test]
fn requirements_and_proofs_roundtrip() {
    let src = "require filter \"GORE-TEX\"\nrequire price 100-199.99\nrequire rating >= 4\nread price = heading\nreturn Price: {price} proved r1=g1, r2=price, r3=g2";
    let p = parse(src).unwrap();
    assert_eq!(webjit_program::unparse(&p), src);
    assert!(parse("require").is_err());
}
