const { invoke } = window.__TAURI__.core;

const omnibox = document.getElementById("omnibox");
const frame = document.getElementById("content");
const form = document.getElementById("nav-form");
const newTab = document.getElementById("new-tab");

async function navigate(raw) {
  const resolved = await invoke("navigate", { url: raw });
  omnibox.value = resolved;
  frame.src = resolved;
}

form.addEventListener("submit", (e) => {
  e.preventDefault();
  navigate(omnibox.value);
});

newTab.addEventListener("click", async () => {
  const url = await invoke("new_tab", { url: "https://example.com/" });
  omnibox.value = url;
  frame.src = url;
});
