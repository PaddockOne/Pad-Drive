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
try {
  const response = await fetch('/api/auth/me', {cache:'no-store'});
  if (!response.ok) {
    const main=document.createElement('main');main.className='pad-login';
    main.innerHTML='<img src="/logo.svg" alt="" width="40" height="40"><h1>Bienvenue sur PadDrive</h1><pad-app-switcher current="drive"></pad-app-switcher><p>Connectez-vous avec votre compte GitHub pour accéder aux fichiers de l’équipe.</p><p role="status"></p><a href="/api/auth/github">Se connecter avec GitHub</a>';
    main.querySelector('[role=status]').textContent=new URLSearchParams(location.search).has('auth')?'Connexion refusée ou expirée. Vérifiez votre accès au dépôt PaddockOne/Paddock-one puis réessayez.':response.status===503?'La GitHub App doit être configurée sur le serveur.':'';
    document.body.append(main);
  } else {
    const user=await response.json();
    const { default: init } = await import('/pkg/glassftp_web.js');
    await init();
    document.querySelector('#pad-user').textContent=user.login;
    document.querySelector('#pad-logout').addEventListener('click',async()=>{
      if (document.querySelector('.code-editor') && !confirm('Quitter PadDrive ? Vérifiez que vos modifications ont été enregistrées.')) return;
      try {const response=await fetch('/api/auth/logout',{method:'POST',headers:{'X-GlassFTP':'1'}});if(!response.ok)throw Error();location.assign('/');}
      catch {document.querySelector('#pad-logout').textContent='Réessayer la déconnexion';}
    });
  }
} catch {
  const message=document.createElement('div');message.className='boot-error';message.textContent='Impossible de démarrer PadDrive. Vérifiez la connexion et les assets puis rechargez la page.';document.body.append(message);
}
