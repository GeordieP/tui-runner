use serde::Deserialize;

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct FormInput {
    pub name: String,
    pub description: Option<String>,
    #[serde(default = "default_true")]
    pub required: bool,
    #[serde(skip)]
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(untagged)]
pub enum Node {
    Form {
        #[serde(rename = "type")]
        _type: FormType, // We use a dummy enum to force matching type = "form"
        name: String,
        executable: String,
        #[serde(default)]
        args: Vec<String>,
        #[serde(default)]
        description: String,
        #[serde(default)]
        inputs: Vec<FormInput>,
    },
    Group {
        name: String,
        children: Vec<Node>,
    },
    Command {
        name: String,
        executable: String,
        #[serde(default)]
        args: Vec<String>,
        #[serde(default)]
        description: String,
    },
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub enum FormType {
    #[serde(rename = "form")]
    Form,
}

impl Node {
    pub fn name(&self) -> &str {
        match self {
            Node::Group { name, .. } => name,
            Node::Command { name, .. } => name,
            Node::Form { name, .. } => name,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Tree {
    pub nodes: Vec<Node>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tree_construction() {
        let tree = Tree {
            nodes: vec![
                Node::Group {
                    name: "mix".to_string(),
                    children: vec![Node::Command {
                        name: "test".to_string(),
                        executable: "mix".to_string(),
                        args: vec!["test".to_string()],
                        description: "Run Elixir tests".to_string(),
                    }],
                },
                Node::Command {
                    name: "npm start".to_string(),
                    executable: "npm".to_string(),
                    args: vec!["run".to_string(), "start".to_string()],
                    description: "Start JS dev server".to_string(),
                },
            ],
        };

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
}
