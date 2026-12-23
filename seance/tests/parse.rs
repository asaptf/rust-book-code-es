use seance::{ErrorKind, ParseError, parse_schedule};

#[test]
fn parses_sessions_and_skips_comments() {
    let text = "# diciembre\n2026-12-19 19:30;Dune;1;155\n\n2026-12-19 21:00; Hermano ;2;96\n";
    let sessions = parse_schedule(text).unwrap();
    assert_eq!(sessions.len(), 2);
    assert_eq!(sessions[1].film, "Hermano");
    assert_eq!(sessions[1].date(), "2026-12-19");
}

#[test]
fn reports_the_line_of_a_bad_session() {
    let error = parse_schedule("2026-12-19 19:30;Dune;1;155\nmañana;Hermano;2;96\n").unwrap_err();
    assert_eq!(error, ParseError { line: 2, kind: ErrorKind::Start });
    assert_eq!(error.to_string(), "línea 2: el inicio debe tener la forma 2026-12-19 19:30");
}
