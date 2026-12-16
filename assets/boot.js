try {
  const saved = localStorage.getItem("glassftp.theme");
  document.documentElement.dataset.theme =
    saved === "light" || saved === "dark"
      ? saved
      : matchMedia("(prefers-color-scheme: dark)").matches
        ? "dark"
        : "light";
} catch {
  // The light theme remains usable when local preferences are unavailable.
}

const returnKey = 'paddrive.sso.return';

function rememberPage() {
  try {
    sessionStorage.setItem(returnKey, location.href);
  } catch {
    // A browser without session storage can still return to the Drive home page.
  }
}

function restorePage() {
  let target = new URL('/', location.origin);
  try {
    const saved = new URL(sessionStorage.getItem(returnKey) || '/', location.origin);
    sessionStorage.removeItem(returnKey);
    if (saved.origin === location.origin && ['/', '/index.html'].includes(saved.pathname)) {
      target = saved;
    }
  } catch {
    // Ignore unavailable storage and invalid links.
  }
  history.replaceState(null, '', target);
}

function showLogin(sso, status, result) {
  const main = document.createElement('main');
  main.className = 'pad-login';
  main.innerHTML = '<img src="/logo.svg" alt="" width="40" height="40"><h1>Bienvenue sur PadDrive</h1><pad-app-switcher current="drive"></pad-app-switcher><p>Connectez-vous avec votre compte GitHub pour accéder aux fichiers de l’équipe.</p><p role="status"></p><a href="/api/auth/github">Se connecter avec GitHub</a>';
  const message = main.querySelector('[role=status]');
  if (sso) {
    main.querySelector('p').textContent = 'Connectez-vous une fois avec GitHub dans PadHub pour accéder aux fichiers de l’équipe et aux applications reliées.';
    const link = main.querySelector('a');
    link.textContent = 'Se connecter avec PadHub';
    link.addEventListener('click', rememberPage);
  }
  if (sso && (result === 'unavailable' || status >= 500)) {
    message.textContent = 'PadHub est indisponible. Réessayez dans un instant.';
  } else if (result === 'signed_out') {
    message.textContent = 'Vous êtes déconnecté de la Pad Suite.';
  } else if (result && result !== 'login_required') {
    message.textContent = 'Connexion refusée ou expirée. Vérifiez votre accès au dépôt PaddockOne/Paddock-one puis réessayez.';
  } else if (status === 503) {
    message.textContent = 'La GitHub App doit être configurée sur le serveur.';
  }
  document.body.append(main);
}

async function boot() {
  const response = await fetch('/api/auth/me', { cache: 'no-store' });
  const sso = response.headers.get('x-pad-sso') === '1';
  const result = new URLSearchParams(location.search).get('auth');
  if (sso) {
    // Never restart the silent flow after a callback, even when cookies are blocked.
    if (result) {
      restorePage();
    } else if (response.status === 401) {
      rememberPage();
      location.replace('/api/auth/github?prompt=none');
      return;
    }
    window.addEventListener('pageshow', event => {
      if (event.persisted) location.reload();
    });
  }
  if (!response.ok) return showLogin(sso, response.status, result);

  const user = await response.json();
  const { default: init } = await import('/pkg/glassftp_web.js');
  await init();
  document.querySelector('#pad-user').textContent = user.login;
  const logout = document.querySelector('#pad-logout');
  if (sso) {
    logout.closest('.pad-account').classList.add('pad-sso');
    logout.textContent = 'Se déconnecter de la Pad Suite';
  }
  logout.addEventListener('click', async () => {
    const editorOpen = document.querySelector('.code-editor');
    const question = sso ? 'Fermer la session PadHub dans toutes les applications reliées ?' : 'Quitter PadDrive ?';
    const warning = editorOpen ? ' Vérifiez que vos modifications ont été enregistrées.' : '';
    if ((sso || editorOpen) && !confirm(question + warning)) return;
    logout.disabled = true;
    try {
      const result = await fetch('/api/auth/logout', { method: 'POST', headers: { 'X-GlassFTP': '1' } });
      if (!result.ok) throw Error();
      location.replace(sso ? '/?auth=signed_out' : '/');
    } catch {
      logout.disabled = false;
      logout.textContent = 'Réessayer la déconnexion';
      if (sso) alert('Déconnexion non confirmée. Réessayez ou déconnectez-vous directement dans PadHub.');
    }
  });
}

try {
  await boot();
} catch {
  const message = document.createElement('div');
  message.className = 'boot-error';
  message.textContent = 'Impossible de démarrer PadDrive. Vérifiez la connexion et les assets puis rechargez la page.';
  document.body.append(message);
}
