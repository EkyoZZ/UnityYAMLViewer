// Read the site's public, rendered directory. Never request hidden content.
(() => {
    const book = /^\/shuku\/(\d+)(?:-\d+)?\/$/.exec(location.pathname);
    if (!book) return null;
    const pattern = new RegExp('^/shuku/' + book[1] + '-\\d+/$');
    let best = null;
    for (const box of document.querySelectorAll('[class*="catalog"],[class*="directory"],[class*="chapter-list"],[role="dialog"],.qm-pop')) {
        const expected = [...box.textContent.matchAll(/(?:共|目录\s*)\s*(\d+)\s*章/g)].map(m => Number(m[1]));
        if (!expected.length) continue;
        const count = Math.max(...expected);
        if (!(count > 0 && count <= 20000)) continue;
        const rows = [], seen = new Set();
        for (const a of box.querySelectorAll('a[href]')) {
            const url = new URL(a.href, location.href);
            if (url.origin !== location.origin || !pattern.test(url.pathname) || seen.has(url.href)) continue;
            const title = a.textContent.replace(/\s+/g, ' ').trim();
            if (!title) return null;
            const row = a.closest('li') || a.parentElement || a;
            const markers = [a, row, ...row.querySelectorAll('[class],[title],[aria-label],use')];
            const locked = markers.some(el => /vip|locked|crown|icon-lock|icon-vip/i.test(String(el.className) + ' ' + (el.getAttribute('href') || el.getAttribute('xlink:href') || '')) || /会员|订阅|付费|VIP/.test(el.getAttribute('title') || el.getAttribute('aria-label') || ''));
            seen.add(url.href);
            rows.push({title, url: url.href, locked});
        }
        if (rows.length === count && (!best || count > best.count)) best = {count, rows};
    }
    if (best) return best;
    if (!document.documentElement.dataset.readerDirectoryOpened) {
        const button = [...document.querySelectorAll('button,a,li,span,div')].find(el => {
            const label = (el.getAttribute('title') || el.textContent).replace(/\s+/g, '');
            return /^(?:目录|作品目录)(?:\d+章)?$/.test(label) && el.getClientRects().length && !el.closest('form');
        });
        if (button) {
            document.documentElement.dataset.readerDirectoryOpened = '1';
            button.click();
        }
    }
    return null;
})()
