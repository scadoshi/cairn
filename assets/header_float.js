// The header sits on the page color at the top of a screen and floats once
// content scrolls under it: one capture-phase listener (scroll events do not
// bubble) marks the screen's bar `floating` while its scroll area is off the
// top, and a new screen's bar starts flat. It guards itself so a second load
// does nothing.
(() => {
    if (window.__cairnHeaderFloat) return;
    window.__cairnHeaderFloat = true;

    const mark = (area) => {
        const bar = area.parentElement && area.parentElement.querySelector(":scope > .bar");
        if (bar) bar.classList.toggle("floating", area.scrollTop > 0);
    };

    document.addEventListener(
        "scroll",
        (event) => {
            if (event.target instanceof Element && event.target.classList.contains("screen-content")) mark(event.target);
        },
        { capture: true, passive: true },
    );

    // A new screen's scroll area starts flat; other DOM changes (a typed
    // letter, a figure rolling) are not looked at.
    new MutationObserver((records) => {
        for (const record of records) {
            for (const node of record.addedNodes) {
                if (!(node instanceof Element)) continue;
                const area = node.matches(".screen-content") ? node : node.querySelector(".screen-content");
                if (area) mark(area);
            }
        }
    }).observe(document.documentElement, { childList: true, subtree: true });
})();
