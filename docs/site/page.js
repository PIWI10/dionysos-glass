// Page de présentation : commande selon le système, et le même calcul de couleur que l'appli (src-tauri/src/glass.rs).
const { root, copied, bad } = document.body.dataset;
const $ = s => document.querySelector(s);
const $$ = s => [...document.querySelectorAll(s)];

// ---------------------------------------------------------------- installation

const tabs = $$('.systems button');
const command = $('.command');
const note = $('.install .note');

function choose(tab, focus) {
  for (const t of tabs) {
    t.setAttribute('aria-selected', t === tab);
    t.tabIndex = t === tab ? 0 : -1;
  }
  command.querySelector('code').textContent = tab.dataset.cmd;
  command.setAttribute('aria-labelledby', tab.id);
  note.textContent = tab.dataset.note;
  if (focus) tab.focus();
}

tabs.forEach((tab, i) => {
  tab.addEventListener('click', () => choose(tab));
  tab.addEventListener('keydown', e => {
    const step = { ArrowRight: 1, ArrowLeft: -1 }[e.key];
    if (step) choose(tabs[(i + step + tabs.length) % tabs.length], true);
  });
});
const system = navigator.userAgent;
choose($(/Windows/.test(system) ? '#t-windows' : /Mac OS/.test(system) ? '#t-mac' : '#t-linux'));

const copy = $('.copy');
const copyLabel = copy.textContent;
copy.addEventListener('click', async () => {
  const code = command.querySelector('code');
  try {
    await navigator.clipboard.writeText(code.textContent);
    copy.textContent = copied;
    setTimeout(() => { copy.textContent = copyLabel; }, 1600);
  } catch {
    // Presse-papiers refusé : la commande est sélectionnée, prête à copier.
    getSelection().selectAllChildren(code);
  }
});

// ---------------------------------------------------------------- couleurs

function hsl(r, g, b) {
  const max = Math.max(r, g, b), min = Math.min(r, g, b), l = (max + min) / 2, d = max - min;
  if (d < 1e-6) return [0, 0, l];
  const h = max === r ? ((g - b) / d + 6) % 6 : max === g ? (b - r) / d + 2 : (r - g) / d + 4;
  return [h * 60, Math.min(1, d / Math.max(1e-6, 1 - Math.abs(2 * l - 1))), l];
}

/** Contraste WCAG avec du texte blanc. */
function contrast(h, s, l) {
  const channel = n => {
    const k = (n + h / 30) % 12;
    const c = l - s * Math.min(l, 1 - l) * Math.max(-1, Math.min(k - 3, 9 - k, 1));
    return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  };
  return 1.05 / (0.2126 * channel(0) + 0.7152 * channel(8) + 0.0722 * channel(4) + 0.05);
}

/** Teinte la plus franche de l'image ; violet si elle est grise. */
function accent(image) {
  const canvas = document.createElement('canvas');
  const scale = 96 / Math.max(image.width, image.height);
  canvas.width = Math.max(1, Math.round(image.width * scale));
  canvas.height = Math.max(1, Math.round(image.height * scale));
  const ctx = canvas.getContext('2d', { willReadFrequently: true });
  ctx.drawImage(image, 0, 0, canvas.width, canvas.height);
  const { data } = ctx.getImageData(0, 0, canvas.width, canvas.height);
  const weight = Array(36).fill(0), sat = Array(36).fill(0);
  for (let i = 0; i < data.length; i += 4) {
    const [h, s, l] = hsl(data[i] / 255, data[i + 1] / 255, data[i + 2] / 255);
    if (l < 0.12 || l > 0.88 || s < 0.15) continue;
    const w = s * s * (1 - Math.abs(2 * l - 1)), bin = Math.min(35, Math.floor(h / 10));
    weight[bin] += w;
    sat[bin] += w * s;
  }
  const smooth = weight.map((w, i) => weight[(i + 35) % 36] / 2 + w + weight[(i + 1) % 36] / 2);
  const best = smooth.indexOf(Math.max(...smooth));
  if (smooth[best] / (data.length / 4) < 0.004) return [262, 0.83];
  return [best * 10 + 5, Math.min(0.85, Math.max(0.45, sat[best] / weight[best]))];
}

function apply(wall, frost, [h, s]) {
  let l = 0.58;
  while (l > 0.2 && contrast(h, s, l) < 4.5) l -= 0.01;
  const { style } = document.documentElement;
  const css = v => `hsl(${h.toFixed(0)} ${(s * 100).toFixed(0)}% ${(v * 100).toFixed(0)}%)`;
  style.setProperty('--wall', `url("${wall}")`);
  style.setProperty('--frost', `url("${frost}")`);
  style.setProperty('--button', css(l));
  style.setProperty('--light', css(0.81));
  style.setProperty('--night', `${h.toFixed(0)} 42% 5%`);
}

const load = src => new Promise((resolve, reject) => {
  const image = new Image();
  image.onload = () => resolve(image);
  image.onerror = reject;
  image.src = src;
});

function press(button) {
  for (const b of $$('.pic')) b.setAttribute('aria-pressed', b === button);
}

async function usePicture(button) {
  const name = button.dataset.pic;
  const url = file => new URL(`${root}site/${file}`, location.href).href;
  const [image] = await Promise.all([load(url(`${name}.webp`)), load(url(`${name}-frost.webp`))]);
  apply(url(`${name}.webp`), url(`${name}-frost.webp`), accent(image));
  press(button);
}

$$('.pic[data-pic]').forEach(b => b.addEventListener('click', () => usePicture(b)));
usePicture($('.pic[data-pic="nuit"]'));

// ---------------------------------------------------------------- l'image du visiteur

/** Copie floutée et assombrie : réduite à quelques pixels puis agrandie, partout pareil. */
function frosted(image) {
  const draw = (source, width) => {
    const canvas = document.createElement('canvas');
    canvas.width = width;
    canvas.height = Math.max(1, Math.round(width * image.height / image.width));
    const ctx = canvas.getContext('2d');
    ctx.imageSmoothingQuality = 'high';
    ctx.drawImage(source, 0, 0, canvas.width, canvas.height);
    return canvas;
  };
  let step = image;
  for (const width of [960, 480, 240, 120, 60, 30, 60, 120, 240, 480]) step = draw(step, width);
  const ctx = step.getContext('2d');
  ctx.fillStyle = 'rgb(0 0 0 / 30%)';
  ctx.fillRect(0, 0, step.width, step.height);
  return step.toDataURL('image/jpeg', 0.85);
}

const file = $('#file');
const ownNote = $('#own-note');
const ownText = ownNote.textContent;
let current;

async function useOwn(picture) {
  const url = URL.createObjectURL(picture);
  try {
    const image = await load(url);
    apply(url, frosted(image), accent(image));
    if (current) URL.revokeObjectURL(current);
    current = url;
    press($('#own'));
    ownNote.textContent = ownText;
  } catch {
    URL.revokeObjectURL(url);
    ownNote.textContent = bad;
  }
}

$('#own').addEventListener('click', () => file.click());
file.addEventListener('change', () => {
  if (file.files[0]) useOwn(file.files[0]);
  file.value = '';
});
// Déposer une image n'importe où sur la page.
addEventListener('dragover', e => e.preventDefault());
addEventListener('drop', e => {
  e.preventDefault();
  if (e.dataTransfer.files[0]) useOwn(e.dataTransfer.files[0]);
});

// ---------------------------------------------------------------- rubrique en cours

const links = new Map($$('.rail nav a').map(a => [a.hash.slice(1), a]));
const observer = new IntersectionObserver(entries => {
  for (const { target, isIntersecting } of entries) {
    const link = links.get(target.id);
    if (isIntersecting) link?.setAttribute('aria-current', 'true');
    else link?.removeAttribute('aria-current');
  }
}, { rootMargin: '-45% 0px -50%' });
$$('.sheet > section').forEach(s => observer.observe(s));
