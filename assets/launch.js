// Holds the page back until it stands where it will stay, called with the
// font-family it is set in and whether the device keeps room for a status
// bar. Three things land after the first paint, and each moves the page:
//
// - The typeface. Until its files load the fallback is drawn, whose lines are
//   shorter. The page can't ask for the files before every linked stylesheet
//   is in, since it knows no faces until then.
// - The status bar's room, which iOS sends once the window is up.
// - The page's full height. iOS lays the page out over the whole screen first
//   and stretches what it shows of it a moment later, so until then whatever
//   is pinned to the bottom stands higher by the room at both ends.
//
// The timeout shows the page anyway if one of them never comes.
((family, statusBar) => {
    const root = document.documentElement;
    root.classList.add("launching");

    const show = () => root.classList.remove("launching");

    const sheets = [...document.querySelectorAll('link[rel="stylesheet"]')]
        .filter((link) => !link.sheet)
        .map(
            (link) =>
                new Promise((done) => {
                    link.addEventListener("load", done, { once: true });
                    link.addEventListener("error", done, { once: true });
                }),
        );
    const faces = Promise.all(sheets).then(() =>
        Promise.all([400, 500, 700].map((weight) => document.fonts.load(`${weight} 1em ${family}`))),
    );

    const inset = new Promise((done) => {
        if (!statusBar) return done();
        const probe = document.createElement("div");
        probe.style.cssText = "position:fixed;visibility:hidden;height:env(safe-area-inset-top,0px)";
        document.body.append(probe);
        const watch = new ResizeObserver(() => {
            if (!probe.offsetHeight) return;
            watch.disconnect();
            probe.remove();
            done();
        });
        watch.observe(probe);
    });

    const full = () =>
        new Promise((done) => {
            const check = () => {
                if (window.innerHeight < root.clientHeight) return;
                window.visualViewport.removeEventListener("resize", check);
                done();
            };
            window.visualViewport.addEventListener("resize", check);
            check();
        });

    Promise.all([faces, inset.then(full)]).then(show, show);
    setTimeout(show, 1000);
})
