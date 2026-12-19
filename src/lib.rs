use photonic_qminsky::consciousness::{ConsciousQminskyInterface, RelationType};
use photonic_vre::VREGematriaInterface;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;

#[derive(Debug, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Operation {
    Tokenize { text: String },
    Add { text: String },
    Relate { from: String, to: String, relation: RelationType, weight: f64 },
    Activate { text: String, initial: f64, depth: usize },
    Query { text: String },
    Dream { cycles: usize },
    Snapshot,
}

#[derive(Debug, Deserialize)]
pub struct Study {
    #[serde(default = "default_seed")]
    pub seed: u64,
    #[serde(default = "default_capacity")]
    pub max_concepts: usize,
    pub operations: Vec<Operation>,
}
fn default_seed() -> u64 { 42 }
fn default_capacity() -> usize { 5000 }

#[derive(Debug, Serialize)]
pub struct StudyResult {
    pub seed: u64,
    pub events: Vec<Value>,
    pub graph: Value,
}

fn graph(machine: &ConsciousQminskyInterface) -> Value {
    let mut nodes: Vec<_> = machine.consciousness.nodes.values().cloned().collect();
    nodes.sort_by_key(|node| node.id);
    let mut edges: Vec<_> = machine.consciousness.edges.values().cloned().collect();
    edges.sort_by_key(|edge| (edge.source, edge.target, format!("{:?}", edge.relation)));
    json!({"nodes": nodes, "edges": edges, "patterns": machine.consciousness.patterns,
           "metrics": machine.consciousness.metrics()})
}

pub fn run(study: &Study) -> Result<StudyResult, String> {
    if study.max_concepts == 0 { return Err("max_concepts must be positive".into()); }
    let mut machine = ConsciousQminskyInterface::new(256, 8, study.max_concepts, study.seed);
    let tokenizer = VREGematriaInterface::new(false);
    let mut labels = BTreeMap::new();
    let mut events = Vec::new();
    for operation in &study.operations {
        let event = match operation {
            Operation::Tokenize { text } => {
                json!({"op":"tokenize", "text":text, "result":tokenizer.proactive_tokenize(text)})
            }
            Operation::Add { text } => {
                if labels.contains_key(text) { return Err(format!("duplicate concept: {text}")); }
                let result = machine.process_concept(text).map_err(|e| e.to_string())?;
                labels.insert(text.clone(), result.concept_id);
                json!({"op":"add", "text":text, "result":result})
            }
            Operation::Relate { from, to, relation, weight } => {
                if !weight.is_finite() || !(0.0..=1.0).contains(weight) { return Err("weight must be finite and between 0 and 1".into()); }
                let source = *labels.get(from).ok_or_else(|| format!("unknown concept: {from}"))?;
                let target = *labels.get(to).ok_or_else(|| format!("unknown concept: {to}"))?;
                machine.consciousness.relate(source, target, *relation, *weight).map_err(|e| e.to_string())?;
                json!({"op":"relate", "from":from, "to":to, "relation":relation, "weight":weight})
            }
            Operation::Activate { text, initial, depth } => {
                if !initial.is_finite() || *initial < 0.0 { return Err("initial must be finite and nonnegative".into()); }
                let id = *labels.get(text).ok_or_else(|| format!("unknown concept: {text}"))?;
                let activated = machine.consciousness.activate_concept(id, *initial, *depth).map_err(|e| e.to_string())?;
                json!({"op":"activate", "text":text, "activated":activated})
            }
            Operation::Query { text } => {
                let mut result = machine.query(text).map_err(|e| e.to_string())?;
                result.matches.sort_by(|a,b| b.1.cmp(&a.1).then_with(|| a.2.label.cmp(&b.2.label)));
                result.subgraph_nodes.sort_by_key(|node| node.id);
                result.subgraph_edges.sort_by_key(|edge| (edge.source, edge.target));
                json!({"op":"query", "result":result})
            }
            Operation::Dream { cycles } => json!({"op":"dream", "traces":machine.dream_cycle(*cycles)}),
            Operation::Snapshot => json!({"op":"snapshot", "graph":graph(&machine)}),
        };
        events.push(event);
    }
    Ok(StudyResult { seed:study.seed, events, graph:graph(&machine) })
}
