(function () {
    let theme = 'light';
    try {
        if (localStorage.getItem('portfolio-theme') === 'dark') theme = 'dark';
    } catch {}
    document.documentElement.dataset.theme = theme;
    const color = document.querySelector('meta[name="theme-color"]');
    if (color) color.content = theme === 'dark' ? '#0a0a0a' : '#faf9f6';
})();
