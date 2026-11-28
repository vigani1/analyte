//! Checks the documented admin equivalents against the real CLI registry.
use clap::CommandFactory as _;

#[test]
fn documented_admin_commands_exist() {
    let docs = include_str!("../../../docs/operations/commands.md");
    let (_, routes) = docs
        .split_once("## Admin routes and commands")
        .expect("the route table is documented");
    let root = super::Cli::command();
    let mut checked = 0;
    for row in routes.lines().filter(|line| line.starts_with('|')) {
        let Some(commands) = row.split('|').nth(3) else {
            continue;
        };
        for name in commands.split('`').skip(1).step_by(2) {
            if matches!(
                name,
                "Restart-Service Analyte" | "systemctl restart analyte"
            ) {
                continue;
            }
            let mut words = name.split_whitespace();
            assert_eq!(words.next(), Some("analyte"), "{name}");
            let mut command = &root;
            for word in words {
                if word == "--help" {
                    continue;
                }
                if let Some(option) = word.strip_prefix("--") {
                    assert!(
                        command
                            .get_arguments()
                            .chain(root.get_arguments().filter(|arg| arg.is_global_set()))
                            .any(|arg| arg.get_long() == Some(option)),
                        "{name}: unknown option {word}",
                    );
                } else {
                    command = command
                        .find_subcommand(word)
                        .unwrap_or_else(|| panic!("{name}: unknown command {word}"));
                }
            }
            checked += 1;
        }
    }
    assert!(checked > 0, "the route table must list CLI commands");
}
