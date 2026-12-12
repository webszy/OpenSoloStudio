const image = document.querySelector('img');
await image.decode();
document.querySelector('#increment').click();
const input = document.querySelector('#note');
input.focus();
const inserted = document.execCommand('insertText', false, '中文🙂');
scrollTo(0, document.documentElement.scrollHeight);
const scroll = scrollY;
const sheet = document.styleSheets[0];
sheet.insertRule('@keyframes benchFade { from {opacity:1} to {opacity:.7} }');
sheet.insertRule('.benchFade { animation: benchFade 250ms linear infinite alternate }');
image.classList.add('benchFade');
const intervals = [];
let previous;
let stopped = false;
await new Promise(resolve => {
    const timeout = setTimeout(() => { stopped = true; resolve(); }, 650);
    function frame(now) {
        if (stopped) return;
        if (previous !== undefined) intervals.push(now - previous);
        previous = now;
        if (intervals.length < 16) requestAnimationFrame(frame);
        else { clearTimeout(timeout); resolve(); }
    }
    requestAnimationFrame(frame);
});
return JSON.stringify({
    script: document.querySelector('#runtime').textContent, count: document.querySelector('#count').value,
    input: input.value, inserted, scroll, svgWidth: image.naturalWidth,
    css: getComputedStyle(image).animationName, raf_ms: intervals, dpr: devicePixelRatio,
    ordinary: !window.webkit?.messageHandlers?.studio
});
