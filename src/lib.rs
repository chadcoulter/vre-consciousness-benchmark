use photonic_qminsky::consciousness::ConsciousQminskyInterface;
use photonic_vre::VREGematriaInterface;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Case {
    pub concept: String,
    pub query: String,
    pub relevant: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CaseResult {
    pub query: String,
    pub relevant: Vec<String>,
    pub exact: Vec<String>,
    pub substring: Vec<String>,
    pub vre: Vec<String>,
    pub tokens: Vec<u32>,
    pub graph_nodes: usize,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Report {
    pub seed: u64,
    pub cases: Vec<CaseResult>,
}

pub fn run(cases: &[Case], seed: u64) -> Result<Report, String> {
    if cases.is_empty() { return Err("at least one case required".into()); }
    let concepts: Vec<String> = cases.iter().map(|c| c.concept.trim().to_string()).collect();
    if cases.iter().any(|c| c.concept.trim().is_empty() || c.query.trim().is_empty()) {
        return Err("concept and query must be nonempty".into());
    }
    let mut machine = ConsciousQminskyInterface::new(256, 8, concepts.len(), seed);
    for concept in &concepts {
        if !machine.consciousness.nodes.values().any(|node| node.label == *concept) {
            machine.process_concept(concept).map_err(|e| e.to_string())?;
        }
    }
    let vre = VREGematriaInterface::new(false);
    let mut results = Vec::new();
    for case in cases {
        let q = case.query.trim().to_lowercase();
        let exact = concepts.iter().filter(|c| c.to_lowercase() == q).cloned().collect();
        let substring = concepts.iter().filter(|c| c.to_lowercase().contains(&q)).cloned().collect();
        let query_result = machine.query(&case.query).map_err(|e| e.to_string())?;
        let mut ranked: Vec<(usize, String)> = query_result.matches.iter().map(|(_, score, node)| (*score, node.label.clone())).collect();
        ranked.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
        results.push(CaseResult {
            query: case.query.clone(), relevant: case.relevant.clone(), exact, substring,
            vre: ranked.into_iter().map(|(_, label)| label).collect(),
            tokens: vre.proactive_tokenize(&case.query).qminsky_params.first_tokens,
            graph_nodes: machine.consciousness.nodes.len(),
        });
    }
    Ok(Report { seed, cases: results })
}
