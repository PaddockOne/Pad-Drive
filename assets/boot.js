try {
  const saved = localStorage.getItem("glassftp.theme");
  document.documentElement.dataset.theme =
    saved === "light" || saved === "dark"
      ? saved
      : matchMedia("(prefers-color-scheme: dark)").matches
        ? "dark"
        : "light";
} catch {
  // The light theme remains usable when local preferences are unavailable.
}
try {
  const { default: init } = await import("/pkg/glassftp_web.js");
  await init();
} catch (error) {
  const message = document.createElement("div");
  message.className = "boot-error";
  message.textContent =
    "Impossible de démarrer Pad-Drive. Vérifiez les assets WebAssembly et rechargez la page.";
  document.body.append(message);
  console.error(error);
}
