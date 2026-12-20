use std::fs;
use std::io;
use std::path::Path;

/// Sets `name` in the env file at `path`: in place when the file already
/// names it, and at the end otherwise. A file that doesn't exist is created
/// only when `create` is set. A name the file already has is left alone when
/// `value` is empty.
pub(crate) fn set(path: &Path, name: &str, value: &str, create: bool) -> io::Result<()> {
    let content = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(error) if error.kind() == io::ErrorKind::NotFound && create => String::new(),
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };

    let prefix = format!("{name}=");
    let mut found = false;
    let mut lines: Vec<String> = content
        .lines()
        .map(|line| {
            if !line.starts_with(&prefix) {
                return line.to_owned();
            }
            found = true;
            if value.is_empty() {
                line.to_owned()
            } else {
                format!("{prefix}{value}")
            }
        })
        .collect();
    if !found {
        lines.push(format!("{prefix}{value}"));
    }

    fs::write(path, lines.join("\n") + "\n")
}

#[cfg(test)]
mod tests {
    use super::set;

    const NAME: &str = "EKLUNDLABS_MONITORING_KEY";

    fn after(before: Option<&str>, value: &str, create: bool) -> Option<String> {
        let dir = std::env::temp_dir().join(format!(
            "monitoring-env-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(".env");
        if let Some(before) = before {
            std::fs::write(&path, before).unwrap();
        }

        set(&path, NAME, value, create).unwrap();

        let after = std::fs::read_to_string(&path).ok();
        let _ = std::fs::remove_dir_all(&dir);
        after
    }

    #[test]
    fn replaces_the_value_in_place() {
        assert_eq!(
            after(
                Some("A=1\nEKLUNDLABS_MONITORING_KEY=old\nB=2\n"),
                "new",
                true
            )
            .as_deref(),
            Some("A=1\nEKLUNDLABS_MONITORING_KEY=new\nB=2\n")
        );
    }

    #[test]
    fn adds_the_name_at_the_end() {
        assert_eq!(
            after(Some("A=1"), "new", true).as_deref(),
            Some("A=1\nEKLUNDLABS_MONITORING_KEY=new\n")
        );
    }

    #[test]
    fn creates_the_file_only_when_asked() {
        assert_eq!(
            after(None, "new", true).as_deref(),
            Some("EKLUNDLABS_MONITORING_KEY=new\n")
        );
        assert_eq!(after(None, "", false), None);
    }

    #[test]
    fn names_the_variable_without_a_value_and_keeps_one_already_there() {
        assert_eq!(
            after(Some("A=1\n"), "", false).as_deref(),
            Some("A=1\nEKLUNDLABS_MONITORING_KEY=\n")
        );
        assert_eq!(
            after(Some("EKLUNDLABS_MONITORING_KEY=kept\n"), "", false).as_deref(),
            Some("EKLUNDLABS_MONITORING_KEY=kept\n")
        );
    }

    #[test]
    fn does_not_touch_a_longer_name() {
        assert_eq!(
            after(Some("EKLUNDLABS_MONITORING_KEY_OLD=x\n"), "new", true).as_deref(),
            Some("EKLUNDLABS_MONITORING_KEY_OLD=x\nEKLUNDLABS_MONITORING_KEY=new\n")
        );
    }
}
