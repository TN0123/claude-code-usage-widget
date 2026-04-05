use serde::{Deserialize, Serialize};

use crate::cookies;

#[derive(Deserialize)]
struct ApiResponse {
    five_hour: Option<UsageBucket>,
    seven_day: Option<UsageBucket>,
    seven_day_sonnet: Option<UsageBucket>,
}

#[derive(Deserialize)]
struct UsageBucket {
    utilization: f64,
    resets_at: Option<String>,
}

#[derive(Serialize)]
struct WidgetUsage {
    models: Vec<UsageModel>,
}

#[derive(Serialize)]
struct UsageModel {
    name: String,
    percent: u32,
    resets_in: String,
}

#[derive(Deserialize)]
struct OrgInfo {
    uuid: Option<String>,
    id: Option<String>,
}

fn format_reset_time(iso: &str) -> String {
    let Ok(reset) = chrono::DateTime::parse_from_rfc3339(iso) else {
        return String::new();
    };
    let now = chrono::Utc::now();
    let diff = reset.signed_duration_since(now);

    if diff.num_seconds() <= 0 {
        return "now".to_string();
    }

    let hours = diff.num_hours();
    let mins = diff.num_minutes() % 60;

    if hours > 24 {
        let day = reset.format("%a %-I:%M %p");
        return format!("Resets {}", day);
    }
    if hours > 0 {
        return format!("Resets in {}h {}m", hours, mins);
    }
    format!("Resets in {}m", mins)
}

#[tauri::command]
pub async fn fetch_usage() -> Result<String, String> {
    let cookies = cookies::get_claude_cookies()?;

    let session_key = cookies
        .get("sessionKey")
        .ok_or("No sessionKey cookie found. Log into claude.ai in Chrome.")?;

    // Get org ID from lastActiveOrg cookie, or fetch from API
    let org_id = if let Some(org) = cookies.get("lastActiveOrg") {
        org.clone()
    } else {
        let client = reqwest::Client::new();
        let resp = client
            .get("https://claude.ai/api/organizations")
            .header("Cookie", format!("sessionKey={}", session_key))
            .header(
                "User-Agent",
                "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36",
            )
            .send()
            .await
            .map_err(|e| format!("Failed to fetch orgs: {}", e))?;

        let orgs: Vec<OrgInfo> = resp
            .json()
            .await
            .map_err(|e| format!("Invalid orgs response: {}", e))?;
        orgs.first()
            .and_then(|o| o.uuid.clone().or_else(|| o.id.clone()))
            .ok_or("Could not determine organization ID")?
    };

    let url = format!("https://claude.ai/api/organizations/{}/usage", org_id);

    // Build cookie header from all claude.ai cookies
    let cookie_header: String = cookies
        .iter()
        .map(|(k, v)| format!("{}={}", k, v))
        .collect::<Vec<_>>()
        .join("; ");

    let client = reqwest::Client::new();
    let resp = client
        .get(&url)
        .header("Cookie", cookie_header)
        .header("anthropic-client-platform", "web_claude_ai")
        .header(
            "User-Agent",
            "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 \
             (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36",
        )
        .header("Referer", "https://claude.ai/settings/usage")
        .header("Origin", "https://claude.ai")
        .send()
        .await
        .map_err(|e| format!("Request failed: {}", e))?;

    if !resp.status().is_success() {
        let body = resp.text().await.unwrap_or_default();
        if body.contains("Just a moment") || body.contains("challenge") {
            return Err("Cloudflare blocked the request. Try again shortly.".to_string());
        }
        return Err(format!("API error: {}", body));
    }

    let api: ApiResponse = resp
        .json()
        .await
        .map_err(|e| format!("Invalid API response: {}", e))?;

    let mut models = Vec::new();

    if let Some(ref bucket) = api.five_hour {
        models.push(UsageModel {
            name: "Current session".to_string(),
            percent: bucket.utilization as u32,
            resets_in: bucket
                .resets_at
                .as_deref()
                .map(format_reset_time)
                .unwrap_or_default(),
        });
    }

    if let Some(ref bucket) = api.seven_day {
        models.push(UsageModel {
            name: "All models".to_string(),
            percent: bucket.utilization as u32,
            resets_in: bucket
                .resets_at
                .as_deref()
                .map(format_reset_time)
                .unwrap_or_default(),
        });
    }

    if let Some(ref bucket) = api.seven_day_sonnet {
        models.push(UsageModel {
            name: "Sonnet only".to_string(),
            percent: bucket.utilization as u32,
            resets_in: bucket
                .resets_at
                .as_deref()
                .map(format_reset_time)
                .unwrap_or_default(),
        });
    }

    let result = WidgetUsage { models };
    serde_json::to_string(&result).map_err(|e| e.to_string())
}
