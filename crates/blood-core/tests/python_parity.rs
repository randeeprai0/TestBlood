use blood_core::Interpreter;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

const PYTHON_REFERENCE: &str = r#"
import sys
from blood import BloodError, run
try:
    run(sys.stdin.read())
except BloodError as error:
    print("Error:", error)
"#;

#[test]
fn matches_python_reference_for_supported_programs() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    let cases = [
        include_str!("../../../example.rakt"),
        "let x = 2\nx = x * 3\nprint(x)",
        "if (10 >= 10) { print(\"yes\") }",
        "let x = 0 - 5\nprint(x / 2)\nprint(x % 2)",
        "print(123456789012345678901234567890)",
        "print(missing)",
        "print(\"oops)",
    ];

    for source in cases {
        let mut rust_output = Vec::new();
        let rust_result = Interpreter::new().execute_source(source, &mut rust_output);
        let rust_output = match rust_result {
            Ok(()) => String::from_utf8(rust_output).expect("Raktic output must be UTF-8"),
            Err(error) => format!("Error: {error}\n"),
        };

        let python = std::env::var_os("PYTHON").unwrap_or_else(|| "python".into());
        let mut reference = Command::new(python)
            .arg("-c")
            .arg(PYTHON_REFERENCE)
            .current_dir(&root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("Python is required while the reference implementation is retained");
        reference
            .stdin
            .as_mut()
            .expect("Python stdin is piped")
            .write_all(source.as_bytes())
            .expect("write Raktic source to Python reference");
        let reference = reference
            .wait_with_output()
            .expect("wait for Python reference");
        assert!(
            reference.status.success(),
            "Python reference failed: {}",
            String::from_utf8_lossy(&reference.stderr)
        );
        let python_output = String::from_utf8(reference.stdout)
            .expect("Python output must be UTF-8")
            .replace("\r\n", "\n");

        assert_eq!(rust_output, python_output, "source:\n{source}");
    }
}
