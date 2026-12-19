use vre_consciousness_benchmark::{run, Case, Report};

#[test]
fn pipeline_and_baselines_return_ranked_results() {
    let cases = vec![Case { concept: "amber fox".into(), query: "amber fox".into(), relevant: vec!["amber fox".into()] }, Case { concept: "blue moon".into(), query: "blue".into(), relevant: vec!["blue moon".into()] }];
    let report: Report = run(&cases, 42).unwrap();
    assert_eq!(report.cases.len(), 2);
    assert_eq!(report.cases[0].exact, vec!["amber fox"]);
    assert_eq!(report.cases[1].substring, vec!["blue moon"]);
    assert!(!report.cases[0].vre.is_empty());
    assert_eq!(report.cases[0].relevant, vec!["amber fox"]);
}

#[test]
fn empty_input_is_rejected() {
    assert!(run(&[], 42).is_err());
}
