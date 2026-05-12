use serde::{Deserialize, Serialize};
use ron;

#[derive(Debug, Deserialize, Serialize)]
#[serde(untagged)]
enum UntaggedEnum {
    Group { name: String },
    Command { name: String, exe: String },
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "type")]
enum InternallyTaggedEnum {
    Group { name: String },
    Command { name: String, exe: String },
}

fn main() {
    let u1 = UntaggedEnum::Group { name: "foo".to_string() };
    println!("Untagged: {:?}", ron::to_string(&u1));
    
    let u_ron = r#"{ "name": "foo" }"#;
    let res: Result<UntaggedEnum, _> = ron::from_str(u_ron);
    println!("Untagged parse: {:?}", res);

    let i1 = InternallyTaggedEnum::Group { name: "foo".to_string() };
    println!("Internally tagged: {:?}", ron::to_string(&i1));

    let i_ron = r#"{ "type": "Group", "name": "foo" }"#;
    let res: Result<InternallyTaggedEnum, _> = ron::from_str(i_ron);
    println!("Internally tagged parse: {:?}", res);
}
