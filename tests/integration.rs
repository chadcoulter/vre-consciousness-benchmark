use vre_consciousness_benchmark::{run, Study};

#[test]
fn tokenization_graph_and_activation_are_exposed() {
    let study: Study = serde_json::from_str(r#"{"seed":42,"operations":[{"op":"tokenize","text":"amber fox"},{"op":"add","text":"amber fox"},{"op":"add","text":"blue moon"},{"op":"relate","from":"amber fox","to":"blue moon","relation":"Similarity","weight":0.8},{"op":"activate","text":"amber fox","initial":1.0,"depth":2},{"op":"query","text":"amber fox"},{"op":"snapshot"}]}"#).unwrap();
    let result = run(&study).unwrap();
    assert_eq!(result.events.len(), 7);
    assert!(result.events[0]["result"]["qminsky_params"]["first_tokens"].as_array().unwrap().len() > 0);
    assert_eq!(result.graph["nodes"].as_array().unwrap().len(), 2);
    assert!(result.graph["edges"].as_array().unwrap().iter().any(|e| e["relation"] == "Similarity"));
    assert!(!result.events[4]["activated"].as_array().unwrap().is_empty());
    assert!(!result.events[5]["result"]["matches"].as_array().unwrap().is_empty());
}

#[test]
fn invalid_relation_target_fails() {
    let study: Study = serde_json::from_str(r#"{"operations":[{"op":"relate","from":"missing","to":"also missing","relation":"Causes","weight":0.5}]}"#).unwrap();
    assert!(run(&study).unwrap_err().contains("unknown concept"));
}
