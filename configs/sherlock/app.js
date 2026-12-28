"use strict";

const form = document.querySelector("#search-form");
const submit = document.querySelector("#submit");
const error = document.querySelector("#error");
const history = document.querySelector("#history");
const status = document.querySelector("#status");
const summary = document.querySelector("#summary");
const downloads = document.querySelector("#downloads");
const table = document.querySelector("#results");
const tbody = table.querySelector("tbody");
const output = document.querySelector("#output");
let selected = null;
let refreshing = false;

function showError(message) {
  error.textContent = message;
  error.hidden = !message;
}

async function request(path, options) {
  const response = await fetch(path, options);
  const data = await response.json();
  if (!response.ok) throw new Error(data.error || `Request failed (${response.status}).`);
  return data;
}

function renderHistory(jobs) {
  history.replaceChildren();
  if (!jobs.length) {
    history.textContent = "No web searches yet.";
    return;
  }
  for (const job of jobs) {
    const button = document.createElement("button");
    const name = document.createElement("span");
    const detail = document.createElement("small");
    button.type = "button";
    button.setAttribute("aria-current", String(job.id === selected));
    name.textContent = job.username;
    detail.textContent = job.status;
    button.append(name, detail);
    button.addEventListener("click", () => { selected = job.id; refresh(); });
    history.append(button);
  }
}

function renderJob(job) {
  status.textContent = job.status;
  summary.textContent = job.error || (
    job.status === "completed"
      ? `${job.results.length} possible matches for ${job.username}.`
      : `Searching for ${job.username}. This can take several minutes.`
  );
  output.textContent = job.output || "No output yet.";
  downloads.hidden = job.status !== "completed";
  if (!downloads.hidden) {
    document.querySelector("#download-txt").href = `/api/jobs/${job.id}/report/txt`;
    document.querySelector("#download-csv").href = `/api/jobs/${job.id}/report/csv`;
  }
  tbody.replaceChildren();
  for (const result of job.results) {
    const row = document.createElement("tr");
    const site = document.createElement("td");
    const profile = document.createElement("td");
    site.textContent = result.site;
    try {
      const url = new URL(result.url);
      if (!["http:", "https:"].includes(url.protocol)) throw new Error("Unsupported URL");
      const link = document.createElement("a");
      link.href = url.href;
      link.textContent = result.url;
      link.target = "_blank";
      link.rel = "noopener noreferrer";
      profile.append(link);
    } catch {
      profile.textContent = result.url;
    }
    row.append(site, profile);
    tbody.append(row);
  }
  table.hidden = job.results.length === 0;
}

async function refresh() {
  if (refreshing) return;
  refreshing = true;
  try {
    const { jobs } = await request("/api/jobs");
    if (!selected && jobs.length) selected = jobs[0].id;
    renderHistory(jobs);
    submit.disabled = jobs.some((job) => job.status === "running");
    if (selected) renderJob(await request(`/api/jobs/${selected}`));
  } catch (problem) {
    showError(problem.message);
  } finally {
    refreshing = false;
  }
}

form.addEventListener("submit", async (event) => {
  event.preventDefault();
  showError("");
  submit.disabled = true;
  try {
    const sites = document.querySelector("#sites").value.split(",").map((site) => site.trim()).filter(Boolean);
    const result = await request("/api/search", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ username: document.querySelector("#username").value.trim(), sites }),
    });
    selected = result.id;
    await refresh();
  } catch (problem) {
    showError(problem.message);
    submit.disabled = false;
  }
});

refresh();
setInterval(refresh, 3000);
