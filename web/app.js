import init, { generate_qr } from "./pkg/cli_qr_generator.js";

const statusEl = document.getElementById("wasmStatus");
const terminalEl = document.getElementById("terminalOut");
const svgPreview = document.getElementById("svgPreview");
const sizeBadge = document.getElementById("sizeBadge");
const dataEl = document.getElementById("dataInput");
const ecEl = document.getElementById("ecSel");
let ready = false;

function run() {
  if (!ready) return;
  const res = JSON.parse(generate_qr(dataEl.value, ecEl.value));
  if (!res.ok) {
    sizeBadge.textContent = "Error";
    svgPreview.textContent = res.error;
    terminalEl.textContent = res.error;
    return;
  }
  sizeBadge.textContent = `${res.modules}×${res.modules} modules`;
  svgPreview.innerHTML = res.svg;
  terminalEl.textContent = res.terminal;
}

dataEl.addEventListener("input", run);
ecEl.addEventListener("change", run);
document.getElementById("runBtn").addEventListener("click", run);

init().then(() => {
  ready = true;
  statusEl.textContent = "Rust WASM Ready";
  statusEl.classList.add("ready");
  run();
}).catch((err) => {
  statusEl.textContent = "WASM Load Error";
  terminalEl.textContent = String(err);
});
