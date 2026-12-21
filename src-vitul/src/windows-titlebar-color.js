(() => {
  if (!document.documentElement || !document.body) return null;
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = 1;
  const ctx = canvas.getContext("2d", { willReadFrequently: true });
  if (!ctx) return null;

  const root = document.documentElement;
  const scheme = getComputedStyle(root).colorScheme.split(/\s+/);
  const dark = scheme.includes("dark") && (!scheme.includes("light") || matchMedia("(prefers-color-scheme: dark)").matches);
  ctx.fillStyle = dark ? "#000" : "#fff";
  ctx.fillRect(0, 0, 1, 1);

  // Composite the content surfaces at the top of the page, as on macOS.
  const surfaces = [root, document.body];
  for (const element of document.elementsFromPoint(innerWidth * 0.65, 1).reverse()) {
    if (element !== root && element !== document.body && element.getBoundingClientRect().height >= innerHeight * 0.8) {
      surfaces.push(element);
    }
  }
  for (const element of surfaces) {
    ctx.fillStyle = getComputedStyle(element).backgroundColor;
    ctx.fillRect(0, 0, 1, 1);
  }
  const [red, green, blue] = ctx.getImageData(0, 0, 1, 1).data;
  return red | (green << 8) | (blue << 16);
})()
