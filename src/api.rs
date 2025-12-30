use crate::model::Cotizacion;
use reqwest::Client;

const DEFAULT_URL: &str = "https://dolarapi.com/v1/dolares";

pub async fn fetch_cotizaciones(url: Option<String>) -> Result<Vec<Cotizacion>, reqwest::Error> {
    let client = Client::builder()
        .user_agent("dolar-cli/0.1")
        .build()?;

    let endpoint = url.unwrap_or_else(|| DEFAULT_URL.to_string());

    let resp = client.get(&endpoint).send().await?;
    resp.json::<Vec<Cotizacion>>().await
}
