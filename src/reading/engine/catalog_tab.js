// Read an accessible chapter tab. No site scripts or selectors from the source
// file are evaluated. Return null while the page is still populating its list.
(() => {
    const tabs = document.querySelectorAll('[role="tab"][aria-controls]');
    for (const tab of tabs) {
        const label = tab.textContent.replace(/[\s,，]/g, '');
        const match = /^(?:章节目录|章節目錄|目录|目錄|chapters?)[:：\(（]?(\d+)(?:章|节|節|chapters?)?[)）]?$/i.exec(label);
        if (!match || !tab.getClientRects().length) continue;
        const count = Number(match[1]);
        if (!count || count > 20000) continue;
        const panel = document.getElementById(tab.getAttribute('aria-controls'));
        if (!panel || panel.getAttribute('role') !== 'tabpanel') continue;
        if (tab.getAttribute('aria-selected') !== 'true' && !panel.getClientRects().length) {
            if (!tab.closest('a,form') && !tab.dataset.readerOpened) {
                tab.dataset.readerOpened = '1';
                tab.click();
            }
            return null;
        }
        const links = panel.querySelectorAll('a[href]');
        if (links.length !== count) return null;
        const rows = [];
        for (const link of links) {
            const title = link.textContent.replace(/\s+/g, ' ').trim();
            if (!title || title.length > 512 || link.href.length > 2048) return null;
            const markers = [link, ...link.querySelectorAll('[class],[title],[aria-label]')];
            const locked = markers.some(el => /(?:^|[-_\s])(vip|lock(?:ed)?|paid|paywall)(?:$|[-_\s])|付费|付費|订阅|訂閱|🔒/i
                .test([el.getAttribute('class'),el.title,el.getAttribute('aria-label')].join(' ')));
            rows.push({title, url:link.href, locked});
        }
        const result = {count, rows};
        return JSON.stringify(result).length <= 4000000 ? result : null;
    }
    return null;
})()
