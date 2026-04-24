use serde::{Deserialize, Serialize};
use gloo_net::http::Request;

const BASE_URL: &str = "https://api.fda.gov/drug";

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct FdaCountResult {
    pub term: String,
    pub count: u32,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct FdaCountResponse {
    pub results: Vec<FdaCountResult>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct FdaRecallResult {
    #[serde(default)]
    pub recalling_firm: String,
    #[serde(default)]
    pub product_description: String,
    #[serde(default)]
    pub reason_for_recall: String,
    #[serde(default)]
    pub recall_initiation_date: String,
    #[serde(default)]
    pub status: String,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct FdaRecallResponse {
    pub results: Vec<FdaRecallResult>,
}

pub async fn fetch_adverse_reactions(drug_name: &str) -> Result<Vec<FdaCountResult>, String> {
    if drug_name.is_empty() {
        return Ok(vec![]);
    }
    
    let url = format!("{}/event.json?search=patient.drug.medicinalproduct:\"{}\"&count=patient.reaction.reactionmeddrapt.exact", BASE_URL, drug_name);

    let resp = Request::get(&url)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    
    if !resp.ok() {
        if resp.status() == 404 {
            return Ok(vec![]);
        }
        return Err(format!("Error de API: {}", resp.status()));
    }

    let data: FdaCountResponse = resp.json().await.map_err(|e| e.to_string())?;
    Ok(data.results.into_iter().take(10).collect())
}

pub async fn fetch_recent_recalls(drug_name: &str) -> Result<Vec<FdaRecallResult>, String> {
    if drug_name.is_empty() {
        return Ok(vec![]);
    }

    let url = format!("{}/enforcement.json?search=status:\"Ongoing\"+AND+product_description:\"{}\"&sort=recall_initiation_date:desc&limit=5", BASE_URL, drug_name);
    
    let resp = Request::get(&url)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    
    if !resp.ok() {
        if resp.status() == 404 {
            return Ok(vec![]);
        }
        return Err(format!("Error de API: {}", resp.status()));
    }

    let data: FdaRecallResponse = resp.json().await.map_err(|e| e.to_string())?;
    Ok(data.results)
}

pub async fn fetch_drug_suggestions(prefix: &str) -> Vec<String> {
    if prefix.len() < 2 {
        return vec![];
    }

    let url = format!("{}/event.json?search=patient.drug.medicinalproduct:{}&count=patient.drug.medicinalproduct.exact&limit=5", BASE_URL, prefix);
    
    let Ok(resp) = Request::get(&url).send().await else {
        return vec![];
    };

    if !resp.ok() {
        return vec![];
    }

    let Ok(data) = resp.json::<FdaCountResponse>().await else {
        return vec![];
    };

    data.results.into_iter()
        .map(|r| r.term)
        .collect()
}
