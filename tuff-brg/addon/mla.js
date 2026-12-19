(function () {
  "use strict";
  const MLA_URL_KEY = "MLA_URL";
  const MLA_TOKEN_KEY = "MLA_TOKEN";

  const $ = (id) => document.getElementById(id);
  if (!$("mla-url")) return; // popup without MLA section

  chrome.storage.local.get([MLA_URL_KEY, MLA_TOKEN_KEY], (data) => {
    if (data[MLA_URL_KEY]) $("mla-url").value = data[MLA_URL_KEY];
    if (data[MLA_TOKEN_KEY]) $("mla-token").value = data[MLA_TOKEN_KEY];
  });

  $("mla-save").addEventListener("click", () => {
    chrome.storage.local.set({ [MLA_URL_KEY]: $("mla-url").value, [MLA_TOKEN_KEY]: $("mla-token").value }, () => {
      $("mla-result").textContent = "保存しました";
    });
  });

  async function call(path, method, body) {
    const base = $("mla-url").value.replace(/\/+$/, "");
    const token = $("mla-token").value;
    $("mla-result").textContent = "...";
    try {
      const opts = { method };
      opts.headers = { "Content-Type": "application/json", "Authorization": `Bearer ${token}` };
      if (body !== undefined) opts.body = JSON.stringify(body);
      const res = await fetch(base + path, opts);
      $("mla-result").textContent = `${res.status}\n${await res.text()}`;
    } catch (e) {
      $("mla-result").textContent = `エラー: ${e}`;
    }
  }

  $("mla-health").addEventListener("click", () => call("/health", "GET"));
  $("mla-list").addEventListener("click", () => call("/mla/list_sources", "POST", {}));
  $("mla-search").addEventListener("click", () => call("/mla/search", "POST", { needle: $("mla-arg").value }));
  $("mla-read").addEventListener("click", () => call("/mla/read", "POST", { source_path: $("mla-arg").value, max_chars: 8000 }));
  $("mla-register").addEventListener("click", () => call("/mla/register", "POST", { source_name: $("mla-arg").value.split("\n")[0], content_utf8: $("mla-arg").value }));
})();
