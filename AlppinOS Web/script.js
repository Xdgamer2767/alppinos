(() => {
  const site = document.querySelector('.alppin-site');
  const menuButton = document.getElementById('mobile-menu');
  const nav = document.getElementById('main-nav');
  const themeButton = document.getElementById('theme-toggle');
  const modal = document.getElementById('release-modal');
  const closeButton = document.getElementById('modal-close');
  const year = document.getElementById('year');

  if (year) year.textContent = new Date().getFullYear();

  menuButton?.addEventListener('click', () => {
    const open = nav.classList.toggle('nav-open');
    menuButton.setAttribute('aria-expanded', String(open));
  });
  nav?.querySelectorAll('a').forEach(link => link.addEventListener('click', () => {
    nav.classList.remove('nav-open');
    menuButton?.setAttribute('aria-expanded', 'false');
  }));

  themeButton?.addEventListener('click', () => {
    const dark = site.classList.toggle('site-dark');
    themeButton.innerHTML = dark ? '<svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 12.79A9 9 0 0 1 11.21 3 7 7 0 0 0 21 12.79z"></path></svg>' : '<svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="5"></circle><line x1="12" y1="1" x2="12" y2="3"></line><line x1="12" y1="21" x2="12" y2="23"></line><line x1="4.22" y1="4.22" x2="5.64" y2="5.64"></line><line x1="18.36" y1="18.36" x2="19.78" y2="19.78"></line><line x1="1" y1="12" x2="3" y2="12"></line><line x1="21" y1="12" x2="23" y2="12"></line><line x1="4.22" y1="19.78" x2="5.64" y2="18.36"></line><line x1="18.36" y1="5.64" x2="19.78" y2="4.22"></line></svg>';
    themeButton.setAttribute('aria-label', dark ? 'Cambiar a tema claro' : 'Cambiar a tema oscuro');
  });

  const revealItems = document.querySelectorAll('.reveal');
  if ('IntersectionObserver' in window) {
    const observer = new IntersectionObserver(entries => {
      entries.forEach(entry => {
        if (entry.isIntersecting) {
          entry.target.classList.add('is-visible');
          observer.unobserve(entry.target);
        }
      });
    }, { threshold: 0.14 });
    revealItems.forEach(item => observer.observe(item));
  } else {
    revealItems.forEach(item => item.classList.add('is-visible'));
  }

  const releases = {
    standard: {
      name: 'AlppinOS Standard', arch: 'x86_64', size: '3,8 GB', version: '1.0 «Calma» · RC2',
      description: 'La experiencia completa: escritorio, aplicaciones del sistema y ajustes de personalización.',
      requirements: ['CPU de doble núcleo a 2 GHz', '4 GB de memoria RAM', '25 GB de disco libre', 'Arranque UEFI']
    },
    lite: {
      name: 'AlppinOS Lite', arch: 'x86_64', size: '1,9 GB', version: '1.0 «Calma» · RC2',
      description: 'Un núcleo mínimo, sin aplicaciones opcionales, para equipos modestos o instalaciones a medida.',
      requirements: ['CPU de doble núcleo a 1,6 GHz', '2 GB de memoria RAM', '12 GB de disco libre', 'Arranque BIOS o UEFI']
    },
    arm: {
      name: 'AlppinOS ARM', arch: 'aarch64', size: '3,4 GB', version: '1.0 «Calma» · RC1',
      description: 'Compilación para equipos con arquitectura ARM de 64 bits.',
      requirements: ['SoC ARM64 compatible', '4 GB de memoria RAM', '24 GB de disco libre', 'Arranque UEFI']
    }
  };

  function closeModal() {
    modal.classList.remove('is-open');
    modal.setAttribute('aria-hidden', 'true');
    document.body.classList.remove('modal-open');
  }

  document.querySelectorAll('[data-release]').forEach(button => button.addEventListener('click', () => {
    const release = releases[button.dataset.release];
    if (!release) return;
    document.getElementById('modal-title').textContent = release.name;
    document.getElementById('modal-kicker').textContent = `IMAGEN ISO · ${release.arch}`;
    document.getElementById('modal-description').textContent = release.description;
    document.getElementById('modal-version').textContent = release.version;
    document.getElementById('modal-arch').textContent = release.arch;
    document.getElementById('modal-size').textContent = release.size;
    const requirements = document.getElementById('modal-requirements');
    requirements.replaceChildren(...release.requirements.map(text => {
      const li = document.createElement('li'); li.textContent = text; return li;
    }));
    modal.classList.add('is-open');
    modal.setAttribute('aria-hidden', 'false');
    document.body.classList.add('modal-open');
    closeButton.focus();
  }));

  closeButton?.addEventListener('click', closeModal);
  modal?.addEventListener('click', event => { if (event.target === modal) closeModal(); });
  document.addEventListener('keydown', event => { if (event.key === 'Escape' && modal.classList.contains('is-open')) closeModal(); });
})();
