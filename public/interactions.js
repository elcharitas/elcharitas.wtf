(function () {
    const body = document.body;
    const root = document.documentElement;
    const themeButton = document.querySelector('[data-theme-toggle]');

    function setTheme(theme) {
        const dark = theme === 'dark';
        root.dataset.theme = dark ? 'dark' : 'light';
        const color = document.querySelector('meta[name="theme-color"]');
        if (color) color.content = dark ? '#0a0a0a' : '#faf9f6';
        if (themeButton) {
            themeButton.setAttribute('aria-pressed', String(dark));
            themeButton.setAttribute('aria-label', dark ? 'Switch to light theme' : 'Switch to dark theme');
            themeButton.querySelector('[data-theme-label]').textContent = dark ? 'Light' : 'Dark';
            themeButton.querySelector('[data-theme-icon]').textContent = dark ? '☼' : '◐';
        }
    }
    setTheme(root.dataset.theme);
    if (themeButton) themeButton.addEventListener('click', function () {
        setTheme(root.dataset.theme === 'dark' ? 'light' : 'dark');
        try {
            localStorage.setItem('portfolio-theme', root.dataset.theme);
        } catch {}
    });
    const preference = window.matchMedia('(prefers-reduced-motion: reduce)');
    const motionButton = document.querySelector('[data-motion-toggle]');
    let paused = preference.matches;

    function setMotion() {
        body.classList.toggle('motion-paused', paused);
        if (motionButton) {
            motionButton.setAttribute('aria-pressed', String(paused));
            motionButton.setAttribute('aria-label', paused ? 'Play animations' : 'Pause animations');
            motionButton.firstElementChild.textContent = paused ? '▷' : 'Ⅱ';
        }
    }
    setMotion();
    if (motionButton) motionButton.addEventListener('click', function () {
        paused = !paused;
        setMotion();
    });
    preference.addEventListener('change', function (event) {
        paused = event.matches;
        setMotion();
    });

    document.querySelectorAll('[data-nav-href]').forEach(function (link) {
        const href = link.getAttribute('data-nav-href');
        if (location.pathname === href || (href !== '/' && location.pathname.startsWith(href + '/'))) {
            link.classList.add('active');
            link.setAttribute('aria-current', 'page');
        }
    });

    const toggle = document.querySelector('[data-menu-toggle]');
    const panel = document.querySelector('[data-menu-panel]');
    if (toggle && panel) {
        toggle.setAttribute('aria-controls', panel.id);
        toggle.setAttribute('aria-expanded', 'false');
        function closeMenu() {
            panel.classList.remove('is-open');
            toggle.setAttribute('aria-expanded', 'false');
            toggle.setAttribute('aria-label', 'Open navigation');
            toggle.textContent = 'Menu +';
        }
        toggle.addEventListener('click', function () {
            const open = panel.classList.toggle('is-open');
            toggle.setAttribute('aria-expanded', String(open));
            toggle.setAttribute('aria-label', open ? 'Close navigation' : 'Open navigation');
            toggle.textContent = open ? 'Close −' : 'Menu +';
        });
        panel.querySelectorAll('a').forEach(function (link) {
            link.addEventListener('click', closeMenu);
        });
        document.addEventListener('click', function (event) {
            if (!toggle.closest('.mobile-menu').contains(event.target)) closeMenu();
        });
        document.addEventListener('keydown', function (event) {
            if (event.key === 'Escape' && panel.classList.contains('is-open')) {
                closeMenu();
                toggle.focus();
            }
        });
        window.matchMedia('(min-width: 800px)').addEventListener('change', closeMenu);
    }

    const diagramButton = document.querySelector('[data-diagram-toggle]');
    if (diagramButton) diagramButton.setAttribute('aria-pressed', 'false');
    if (diagramButton) diagramButton.addEventListener('click', function () {
        const research = document.querySelector('[data-signal-lab]').classList.toggle('research-signal');
        diagramButton.setAttribute('aria-pressed', String(research));
    });

    if ('IntersectionObserver' in window) {
        const observer = new IntersectionObserver(function (entries) {
            entries.forEach(function (entry) {
                if (entry.isIntersecting) {
                    entry.target.classList.add('is-visible');
                    observer.unobserve(entry.target);
                }
            });
        }, { threshold: 0.08 });
        document.querySelectorAll('[data-reveal]').forEach(function (element) {
            if (element.getBoundingClientRect().top >= window.innerHeight) element.classList.add('will-reveal');
            observer.observe(element);
        });
    }
})();
