"use strict";

const count = document.getElementById("count");
let clicks = 0;

document.getElementById("increment").addEventListener("click", () => {
  count.value = String(++clicks);
});
document.getElementById("reset").addEventListener("click", () => {
  clicks = 0;
  count.value = "0";
});
document.getElementById("runtime").textContent = "JavaScript is running";
