use serde::{Deserialize, Serialize};
use reqwest::Client;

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
    let client = Client::new();
    let url = if drug_name.is_empty() {
        format!("{}/event.json?count=patient.reaction.reactionmeddrapt.exact", BASE_URL)
    } else {
        format!("{}/event.json?search=patient.drug.medicinalproduct:\"{}\"&count=patient.reaction.reactionmeddrapt.exact", BASE_URL, drug_name)
    };

    let resp = client.get(&url).send().await.map_err(|e| e.to_string())?;
    
    if !resp.status().is_success() {
        if resp.status().as_u16() == 404 {
            return Ok(vec![]); // Not found means no data for this drug
        }
        return Err(format!("Error de API: {}", resp.status()));
    }

    let data: FdaCountResponse = resp.json().await.map_err(|e| e.to_string())?;
    Ok(data.results.into_iter().take(10).collect())
}

pub async fn fetch_recent_recalls() -> Result<Vec<FdaRecallResult>, String> {
    let client = Client::new();
    let url = format!("{}/enforcement.json?search=status:\"Ongoing\"&sort=recall_initiation_date:desc&limit=5", BASE_URL);
    
    let resp = client.get(&url).send().await.map_err(|e| e.to_string())?;
    
    if !resp.status().is_success() {
        return Err(format!("Error de API: {}", resp.status()));
    }

    let data: FdaRecallResponse = resp.json().await.map_err(|e| e.to_string())?;
    Ok(data.results)
}
