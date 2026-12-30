// Create and Edit stay painted while they are shut, so they open
// without a stall (main.css). A painted drawer can still be reached, so while
// it is shut this hides it from VoiceOver and takes its controls out of the
// Tab order. `inert` would do both, but WebKit repaints the whole drawer when
// it comes off, which is the stall again.
(function () {
    var DRAWER = ".sheet-form-drawer > .bottom-sheet:has(.counter-form)";
    var CONTROL = "button, a[href], [tabindex]";
    // The slide away (main.css), with a frame or two to spare.
    var AWAY_MS = 220;
    // Each control taken out, with the tabindex it had.
    var taken = new WeakMap();

    function shut(drawer) {
        drawer.setAttribute("aria-hidden", "true");
        drawer.querySelectorAll(CONTROL).forEach(function (el) {
            if (taken.has(el)) return;
            taken.set(el, el.getAttribute("tabindex"));
            el.setAttribute("tabindex", "-1");
        });
        setTimeout(function () {
            var held = document.activeElement;
            if (!drawer.classList.contains("show") && drawer.contains(held)) held.blur();
        }, AWAY_MS);
    }

    function open(drawer) {
        drawer.removeAttribute("aria-hidden");
        drawer.querySelectorAll(CONTROL).forEach(function (el) {
            if (!taken.has(el)) return;
            var was = taken.get(el);
            taken.delete(el);
            if (was === null) el.removeAttribute("tabindex");
            else el.setAttribute("tabindex", was);
        });
    }

    function settle(drawer) {
        if (drawer.classList.contains("show")) open(drawer);
        else shut(drawer);
    }

    // A drawer opens and shuts by its class, and one that is shut can still
    // be given new controls.
    new MutationObserver(function (changes) {
        var touched = new Set();
        changes.forEach(function (change) {
            var drawer = change.target.closest(DRAWER);
            if (drawer) touched.add(drawer);
            change.addedNodes.forEach(function (node) {
                if (node.nodeType !== 1) return;
                if (node.matches(DRAWER)) touched.add(node);
                node.querySelectorAll(DRAWER).forEach(function (one) { touched.add(one); });
            });
        });
        touched.forEach(settle);
    }).observe(document.documentElement, {
        subtree: true,
        childList: true,
        attributes: true,
        attributeFilter: ["class"],
    });
    document.querySelectorAll(DRAWER).forEach(settle);
})();
