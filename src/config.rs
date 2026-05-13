use crate::models::Tree;
use std::fs;
use std::path::Path;
use ron::Options;
use ron::extensions::Extensions;

#[derive(Debug)]
pub enum ConfigError {
    Io(std::io::Error),
    Parse(ron::error::SpannedError),
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConfigError::Io(err) => write!(f, "Failed to read config file: {}", err),
            ConfigError::Parse(err) => write!(f, "Failed to parse config file: {}", err),
        }
    }
}

impl std::error::Error for ConfigError {}

impl From<std::io::Error> for ConfigError {
    fn from(err: std::io::Error) -> Self {
        ConfigError::Io(err)
    }
}

pub fn get_ron_parser() -> Options {
    Options::default()
        // INFO: Configure parser to enable implicit_some by default.
        //       This allows users to drop the `Some()` from `my_key: Some("my string")` in their ron files,
        //       instead just writing `my_key: "my string"; The bare string will deserialize as Some("my string").
        //       Omitting the key/value pair entirely will deserialize as None.
        .with_default_extension(Extensions::IMPLICIT_SOME)
}

pub fn load_config<P: AsRef<Path>>(path: P) -> Result<Tree, ConfigError> {
    let content = fs::read_to_string(path).map_err(ConfigError::Io)?;
    let ron_parser = get_ron_parser();
    let tree: Tree = ron_parser.from_str(&content).map_err(ConfigError::Parse)?;
    Ok(tree)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Node;

    #[test]
    fn test_valid_config() {
        let ron_str = r#"
        Tree(nodes: [
            Group(
                name: "mix",
                children: [
                    Command(
                        name: "test",
                        executable: "mix",
                        args: ["test"],
                        description: "Run Elixir tests"
                    )
                ]
            ),
            Command(
                name: "npm start",
                executable: "npm",
                args: ["run", "start"],
                description: "Start JS dev server"
            )
        ])
        "#;

        let ron_parser = get_ron_parser();
        let tree: Tree = ron_parser.from_str(ron_str).unwrap();

        assert_eq!(tree.nodes.len(), 2);
        assert_eq!(tree.nodes[0].name(), "mix");
        assert_eq!(tree.nodes[1].name(), "npm start");

        if let Node::Group { children, .. } = &tree.nodes[0] {
            assert_eq!(children.len(), 1);
            assert_eq!(children[0].name(), "test");
        } else {
            panic!("Expected first node to be a Group");
        }
    }
    
    #[test]
    fn test_config_missing_description_and_args() {
        let ron_str = r#"
        Tree(nodes: [
            Command(
                name: "pwd",
                executable: "pwd",
            )
        ])
        "#;

        let ron_parser = get_ron_parser();
        let tree: Tree = ron_parser.from_str(ron_str).unwrap();

        assert_eq!(tree.nodes.len(), 1);

        if let Node::Command { name, executable, args, description } = &tree.nodes[0] {
            assert_eq!(name, "pwd");
            assert_eq!(executable, "pwd");
            assert!(args.is_empty());
            assert!(description.is_empty());
        } else {
            panic!("Expected Command node");
        }
    }

    #[test]
    fn test_config_form_node() {
        let ron_str = r#"
        Tree(nodes: [
            Form(
                name: "Run Specific Test",
                executable: "mix",
                args: ["test", "{{test_path}}"],
                description: "Runs a single ExUnit test file",
                inputs: [
                    (
                        name: "test_path",
                        description: Some("Path to the test file"),
                    ),
                    (
                        name: "optional_arg",
                        required: false,
                    )
                ]
            )
        ])
        "#;

        let ron_parser = get_ron_parser();
        let tree: Tree = ron_parser.from_str(ron_str).unwrap();

        assert_eq!(tree.nodes.len(), 1);

        if let Node::Form { name, executable, args, description, inputs, .. } = &tree.nodes[0] {
            assert_eq!(name, "Run Specific Test");
            assert_eq!(executable, "mix");
            assert_eq!(args, &["test".to_string(), "{{test_path}}".to_string()]);
            assert_eq!(description, "Runs a single ExUnit test file");

            assert_eq!(inputs.len(), 2);

            assert_eq!(inputs[0].name, "test_path");
            assert_eq!(inputs[0].description, Some("Path to the test file".to_string()));
            assert_eq!(inputs[0].required, true); // default
            assert_eq!(inputs[0].value, ""); // skipped/default

            assert_eq!(inputs[1].name, "optional_arg");
            assert_eq!(inputs[1].description, None);
            assert_eq!(inputs[1].required, false);
            assert_eq!(inputs[1].value, "");

        } else {
            panic!("Expected Form node");
        }
    }

    #[test]
    fn test_implicit_some_behaviour() {
        let ron_str = r#"
        Tree(nodes: [
            Form(
                name: "Form Example using echo",
                executable: "echo",
                args: ["{{your_name}},", "{{user_notes}}", "{{app_name}}", "{{current_date}}"],
                description: "echo some strings",
                inputs: [
                    (
                        name: "your_name",                                // NOTE: omitted description should successfully deser as None
                    ),
                    (
                        name: "user_notes",
                        description: None,                                // NOTE: explicit None should successfully deser as None
                    ),
                    (
                        name: "app_name",
                        description: Some("Name of the app"),             // NOTE: explicit Some(String) should successfully deser as Some(String)
                    ),
                    (
                        name: "current_date",
                        description: "Not sure why we would need a date", // NOTE: bare string should successfully deser as Some(String)
                    ),
                ]
            ),
        ])
        "#;

        let ron_parser = get_ron_parser();
        let tree: Tree = ron_parser.from_str(ron_str).unwrap();

        assert_eq!(tree.nodes.len(), 1);

        if let Node::Form { name, executable, args, description, inputs, .. } = &tree.nodes[0] {
            assert_eq!(inputs.len(), 4);

            assert_eq!(inputs[0].name, "your_name");
            assert_eq!(inputs[0].description, None);

            assert_eq!(inputs[1].name, "user_notes");
            assert_eq!(inputs[1].description, None);

            assert_eq!(inputs[2].name, "app_name");
            assert_eq!(inputs[2].description, Some("Name of the app".to_string()));

            assert_eq!(inputs[3].name, "current_date");
            assert_eq!(inputs[3].description, Some("Not sure why we would need a date".to_string()));
        } else {
            panic!("Expected Form node");
        }
    }
}
