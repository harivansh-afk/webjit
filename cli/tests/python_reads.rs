//! No-model acceptance against an explicitly configured private headless Chromium.
use std::{
    io::Write,
    process::{Command, Stdio},
};

struct Close;
impl Drop for Close {
    fn drop(&mut self) {
        let _ = Command::new(env!("CARGO_BIN_EXE_webjit"))
            .args(["--session", "py-reads-test", "close"])
            .output();
    }
}

#[test]
#[ignore = "requires private headless Chromium at WEBJIT_CDP"]
fn live_python_control_reads() {
    assert!(std::env::var("WEBJIT_CDP")
        .expect("set WEBJIT_CDP")
        .contains(":19239"));
    let _close = Close;
    let html = r#"<main><form>
<input type=radio name=choice aria-label=Alpha required><input type=radio name=choice aria-label=Beta checked>
<input type=checkbox aria-label=Disabled disabled checked>
<input type=number aria-label=Count value=7 required>
<select aria-label=Choice><option>A</option><option>B</option></select>
<button type=button aria-expanded=true>Details</button>
</form></main>"#;
    let encoded: String = html.bytes().map(|b| format!("%{b:02X}")).collect();
    let source = format!(
        r#"
navigate('https://the-internet.herokuapp.com/checkboxes')
expect('checkbox')
assert 'checked' not in state('checkbox')['states']
assert 'checked' in state('checkbox @2')['states']
click('checkbox')
assert 'checked' in state('checkbox')['states']
assert len([r for r in read_lines('form') if r['role'] == 'checkbox' and 'checked' in r['states']]) == 2
assert 'checked' in read('checkbox')
navigate('https://the-internet.herokuapp.com/inputs')
expect('spinbutton')
fill('spinbutton', '123')
assert state('spinbutton')['value'] == '123'
assert read_lines('spinbutton')[0]['value'] == '123'
navigate('https://the-internet.herokuapp.com/dropdown')
expect('combobox')
select('combobox', 'Option 2')
assert state('combobox')['value'] == 'Option 2'
navigate('data:text/html,{encoded}')
expect('radio Alpha')
assert not exists('button Missing')
assert 'checked' in state('radio Beta')['states']
click('radio Alpha')
assert 'checked' in state('radio Alpha')['states']
assert 'checked' not in state('radio Beta')['states']
assert 'disabled' in state('checkbox Disabled')['states']
assert 'expanded' in state('button Details')['states']
fill('spinbutton Count', '42')
assert state('spinbutton Count')['value'] == '42'
assert 'focused' in state('spinbutton Count')['states']
assert 'required' in state('spinbutton Count')['states']
fill('spinbutton Count', '-3.5')
assert state('spinbutton Count')['value'] == '-3.5'
select('combobox Choice', 'B')
assert state('combobox Choice')['value'] == 'B'
assert 'selected' in state('option B')['states']
done('verified')
"#
    );
    let mut child = Command::new(env!("CARGO_BIN_EXE_webjit"))
        .args([
            "--session",
            "py-reads-test",
            "--json",
            "program",
            "--lang",
            "py",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(source.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["answer"], "verified", "{value}");
}
