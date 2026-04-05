import { invoke } from "@tauri-apps/api/core";

function resizeToFit() {
  const app = document.getElementById("app");
  const height = app.scrollHeight + 2; // +2 for body border
  invoke("resize_window", { height });
}

const usageBars = document.getElementById("usage-bars");
const usageError = document.getElementById("usage-error");
const errorText = document.getElementById("error-text");
const retryBtn = document.getElementById("retry-btn");
const footer = document.getElementById("footer");

const BAR_COLORS = {
  "Current session": "session",
  "All models": "all-models",
  "Sonnet only": "sonnet",
};

function getUsageLevel(percent) {
  if (percent >= 90) return "critical";
  if (percent >= 75) return "high";
  return "";
}

function renderUsage(data) {
  usageBars.innerHTML = "";
  usageError.style.display = "none";

  for (const model of data.models) {
    const bar = document.createElement("div");
    bar.className = "usage-bar";

    const level = getUsageLevel(model.percent);
    const colorClass = level || BAR_COLORS[model.name] || "sonnet";

    bar.innerHTML = `
      <div class="usage-bar-header">
        <span class="usage-bar-label">${model.name}</span>
        <span class="usage-bar-value">${model.percent}%</span>
      </div>
      <div class="usage-bar-track">
        <div class="usage-bar-fill ${colorClass}" style="width: ${model.percent}%"></div>
      </div>
      <div class="usage-bar-reset">${model.resets_in || ""}</div>
    `;
    usageBars.appendChild(bar);
  }

  footer.textContent = "Updated just now";
  resizeToFit();
}

function showUsageError(message) {
  usageBars.innerHTML = "";
  errorText.textContent = message || "Could not fetch usage";
  usageError.style.display = "flex";
  footer.textContent = "";
  resizeToFit();
}

async function fetchUsage() {
  footer.textContent = "Refreshing\u2026";
  usageError.style.display = "none";

  try {
    const json = await invoke("fetch_usage");
    const data = JSON.parse(json);

    if (data.error) {
      showUsageError(data.error);
      return;
    }

    renderUsage(data);
  } catch (err) {
    console.error("usage fetch failed:", err);
    showUsageError(typeof err === "string" ? err : "Could not fetch usage");
  }
}

retryBtn.addEventListener("click", fetchUsage);

// Fetch on load
fetchUsage();

// Re-fetch when panel becomes visible
document.addEventListener("visibilitychange", () => {
  if (document.visibilityState === "visible") {
    fetchUsage();
  }
});
