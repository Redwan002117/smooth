//! Which output a program plays through: how Windows writes it down, and how the helper that asks Windows tells us.

const START: &str = r"\\?\SWD#MMDEVAPI#";
const END: &str = "#{e6327cad-dcec-4949-ae8a-991e976a79d2}";
/// Stands before the answer, so that nothing at all is not taken for one.
const SAYS: &str = "output=";

/// The name Windows wants for an output, empty for none in particular.
pub fn path(id: &str) -> String {
    if id.is_empty() {
        String::new()
    } else {
        format!("{START}{id}{END}")
    }
}
/// The id of the output with that name.
pub fn id(path: &str) -> &str {
    let id = path.strip_prefix(START).unwrap_or(path);
    id.strip_suffix(END).unwrap_or(id)
}

pub fn say(id: &str) -> String {
    format!("{SAYS}{id}")
}
/// The id of the chosen output, empty if none was chosen. `None`: the helper did not get that far.
pub fn heard(text: &str) -> Option<String> {
    text.lines().find_map(|l| l.strip_prefix(SAYS)).map(|id| id.trim().into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn an_output_keeps_its_id_on_the_way_to_windows_and_back() {
        let speakers = "{0.0.0.00000000}.{6f1d3e2a-0000-4000-8000-000000000001}";
        assert_eq!(path(speakers), format!(r"\\?\SWD#MMDEVAPI#{speakers}#{{e6327cad-dcec-4949-ae8a-991e976a79d2}}"));
        assert_eq!(id(&path(speakers)), speakers);
        assert_eq!((path("").as_str(), id("")), ("", ""));
    }
    #[test]
    fn a_helper_that_ended_early_is_not_an_answer() {
        assert_eq!(heard(&say("a")), Some("a".into()));
        assert_eq!(heard("output=\r\n"), Some(String::new()), "no output of its own");
        assert_eq!(heard(""), None);
        assert_eq!(heard("something else\n"), None);
    }
}
