use crate::{
    api,
    icons::{Glyph, Icon},
    pick_files,
    state::{State, is_text},
};
use glassftp_shared::*;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

#[component]
pub fn Sidebar(state: State) -> impl IntoView {
    let s = state;
    view! {<aside class="sidebar pad-sidebar" id="drive-navigation" aria-label="Navigation principale"><pad-season-garland></pad-season-garland><a class="brand pad-brand" href="/" aria-label="PadDrive, accueil"><img class="pad-brand-mark" src="/logo.svg" alt="" width="40" height="40"/><span>"pad"<span class="pad-brand-label">"drive"</span></span></a>
        <button class="drive-nav-close" aria-label="Fermer la navigation" on:click=move |_|s.sidebar.set(false)><Icon name=Glyph::X/></button><pad-app-switcher current="drive"></pad-app-switcher><div class="pad-workspace"><span class="pad-workspace-avatar" aria-hidden="true">"P1"</span><span><strong>"Paddock-One"</strong><small>"Espace de l’équipe"</small></span></div>
        <span class="nav-label">"Explorer"</span><nav aria-label="Navigation principale">
        <button on:click=move |_|s.navigate(VPath::root())><Icon name=Glyph::House/><span>"Accueil"</span></button>
        {[("files","Tous les fichiers",Glyph::Folder),("recent","Récents",Glyph::Clock),("favorites","Favoris",Glyph::Star),("trash","Corbeille",Glyph::Trash2)].into_iter().map(move |(mode,label,icon)|view!{
            <button class:active=move ||s.mode.get()==mode on:click=move |_|{s.close_mobile_nav();s.mode.set(mode.into());s.page.set(0);s.search.set(String::new());s.reload();}><Icon name=icon/><span>{label}</span>{if mode=="files"{Some(view!{<span class="nav-dot"></span>})}else{None}}</button>
        }).collect_view()}</nav>
        <div class="sidebar-section"><span class="nav-label">"Épinglés"</span><button title="Épingler le dossier courant" on:click=move |_|{let p=s.path.get_untracked();if !p.is_root(){spawn_local(async move{if let Ok(e)=api::get::<Entry>(&format!("/api/v1/files/info?path={}",api::encode(p.as_str()))).await{s.favorite(e);}});}}><Icon name=Glyph::Plus/></button></div>
        <div class="pinned">{move ||s.favorites.get().into_iter().take(6).map(move |path|{let label=path.rsplit('/').next().unwrap_or("").to_string();view!{<button on:click=move |_|{let path=path.clone();spawn_local(async move{match api::get::<Entry>(&format!("/api/v1/files/info?path={}",api::encode(&path))).await{Ok(e)=>s.open(e),Err(e)=>s.error.set(e)}});} ><span class="pin-dot"></span><span>{label}</span></button>}}).collect_view()}</div>
        <div class="sidebar-bottom"><button class="pad-theme-control" aria-label="Changer d’apparence" on:click=move |_|{if let Some(d)=web_sys::window().and_then(|w|w.document()).and_then(|d|d.document_element()){let light=d.get_attribute("data-theme").as_deref()==Some("light");let theme=if light{"dark"}else{"light"};let _=d.set_attribute("data-theme",theme);if let Some(st)=web_sys::window().and_then(|w|w.local_storage().ok().flatten()){let _=st.set_item("glassftp.theme",theme);}}}><Icon name=Glyph::SunMoon/><span>"Apparence"</span></button><div class="pad-account"><span id="pad-user"></span><button id="pad-logout">"Déconnexion"</button></div><p class="pad-suite-caption">"Pad Suite · Paddock-One"</p></div>
    </aside>}
}
#[component]
pub fn Toolbar(state: State) -> impl IntoView {
    let s = state;
    view! {<header class="toolbar"><div class="navigation"><button title="Afficher ou masquer la navigation" aria-label="Afficher ou masquer la navigation" aria-controls="drive-navigation" aria-expanded=move ||s.sidebar.get().to_string() on:click=move |_|s.sidebar.update(|v|*v=!*v)><Icon name=Glyph::PanelLeft/></button><button title="Précédent (Alt+←)" disabled=move ||s.position.get()==0 on:click=move |_|s.back(false)><Icon name=Glyph::ChevronLeft/></button><button title="Suivant (Alt+→)" disabled=move || { s.position.get()+1 >= s.history.get().len() } on:click=move |_|s.back(true)><Icon name=Glyph::ChevronRight/></button></div><nav class="pad-breadcrumb" aria-label="Fil d’Ariane"><ol><li><button on:click=move |_|s.navigate(VPath::root())>"PadDrive"</button></li>{move ||{
          let mode=s.mode.get();let p=s.path.get();
          if mode!="files" {return view!{<li><span aria-current="page">{match mode.as_str(){"favorites"=>"Favoris","recent"=>"Récents",_=>"Corbeille"}}</span></li>}.into_any();}
          let parts:Vec<String>=p.as_str().split('/').filter(|p|!p.is_empty()).map(str::to_owned).collect();
          let count=parts.len();let mut current=String::new();
          view!{<li>{if count==0 {view!{<span aria-current="page">"Tous les fichiers"</span>}.into_any()}else{view!{<button on:click=move |_|s.navigate(VPath::root())>"Tous les fichiers"</button>}.into_any()}}</li>{parts.into_iter().enumerate().map(|(i,part)|{current.push('/');current.push_str(&part);let dest=current.clone();view!{<li>{if i+1==count {view!{<span aria-current="page">{part}</span>}.into_any()}else{view!{<button on:click=move |_|if let Ok(p)=VPath::new(&dest){s.navigate(p);}>{part}</button>}.into_any()}}</li>}}).collect_view()}}.into_any()
        }}</ol></nav>
        <div class="toolbar-actions"><div class="searchbox"><Icon name=Glyph::Search/><input id="search" type="search" placeholder="Filtrer cette page…" aria-label="Filtrer les fichiers affichés" prop:value=move ||s.search.get() on:input=move |e|s.search.set(event_target_value(&e))/><kbd>"⌘ F"</kbd></div><button title="Actualiser" on:click=move |_|s.reload()><Icon name=Glyph::RefreshCw/></button><button class="secondary" title="Créer un dossier" aria-label="Créer un dossier" on:click=move |_|s.ask("folder")><Icon name=Glyph::Plus/><span>"Nouveau"</span></button><Show when=move ||s.clipboard.get().is_some()><button class="secondary" on:click=move |_|s.paste(s.path.get_untracked())>"Coller"</button></Show><button class="primary" aria-label="Importer des fichiers" on:click=move |_|pick_files(s.path.get_untracked().as_str(),false)><Icon name=Glyph::Upload/><span>"Importer"</span></button></div>
    </header>}
}
pub fn date(t: u64) -> String {
    js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(t as f64 * 1000.))
        .to_locale_string("fr-FR", &wasm_bindgen::JsValue::UNDEFINED)
        .as_string()
        .unwrap_or_default()
}
pub fn download_url(p: &VPath, inline: bool) -> String {
    format!(
        "/api/v1/download?path={}&inline={inline}",
        api::encode(p.as_str())
    )
}
#[component]
pub fn FileArt(entry: Entry) -> impl IntoView {
    let e = entry;
    let ext = e.name.rsplit('.').next().unwrap_or("FILE").to_uppercase();
    if e.kind == FileKind::Directory {
        view! {<div class="folder-art"><Icon name=Glyph::Folder/></div>}.into_any()
    } else {
        let (class, icon) = if e.mime.starts_with("image/") {
            ("file-art image-art", Glyph::FileImage)
        } else if e.mime == "application/pdf" {
            ("file-art pdf-art", Glyph::FileText)
        } else if is_text(&e) {
            ("file-art code-art", Glyph::FileCode)
        } else {
            ("file-art", Glyph::FileText)
        };
        view!{<div class=class><Icon name=icon/><span>{ext.chars().take(5).collect::<String>()}</span></div>}.into_any()
    }
}
#[component]
pub fn Files(state: State) -> impl IntoView {
    let s = state;
    let selecting = RwSignal::new(false);
    let download_submitted = RwSignal::new(false);
    let archive_error = RwSignal::new(None::<String>);
    let selected_files = Memo::new(move |_| {
        let selected = s.selected.read();
        s.entries.with(|entries| {
            entries
                .iter()
                .filter(|entry| {
                    entry.kind == FileKind::File
                        && selected.iter().any(|path| path == entry.path.as_str())
                })
                .map(|entry| entry.path.clone())
                .collect::<Vec<_>>()
        })
    });
    view! {<div class="file-tools">
        <span>{move ||if s.search.get().is_empty(){"Fichiers et dossiers".into()}else{format!("{} résultat(s) sur cette page",s.visible().len())}}</span>
        <div class="file-tool-actions">
            <button type="button" class="secondary file-selection-toggle"
                aria-pressed=move || selecting.get().to_string()
                disabled=move || !selecting.get() && s.visible().is_empty()
                on:click=move |_| selecting.update(|value| *value = !*value)
            >
                "Sélection multiple"
            </button>
            <select aria-label="Trier les fichiers" on:change=move |e|s.sort.set(event_target_value(&e))><option value="name">"Nom · A à Z"</option><option value="modified">"Plus récents"</option><option value="size">"Plus volumineux"</option></select>
            <Show when=move || selected_files.with(|files| files.len() > 1)>
                <form id="archive-selection" method="post" action="/api/v1/download/archive" target="archive-download"
                    on:submit=move |_| {
                        archive_error.set(None);
                        download_submitted.set(true);
                    }
                >
                    <input type="hidden" name="paths"
                        prop:value=move || selected_files.with(|files| serde_json::to_string(files).unwrap_or_default())
                    />
                    <button type="submit" class="primary">
                        <Icon name=Glyph::Download/>
                        {move || selected_files.with(|files| format!("Télécharger {} fichiers (ZIP)", files.len()))}
                    </button>
                </form>
            </Show>
        </div>
    </div>
    <iframe name="archive-download" title="Téléchargement de l’archive" hidden
        on:load=move |event| {
            if !download_submitted.get_untracked() {
                return;
            }
            let document = event.current_target()
                .and_then(|target| target.dyn_into::<web_sys::HtmlIFrameElement>().ok())
                .and_then(|frame| frame.content_document());
            if document.as_ref().and_then(|document| document.url().ok()).as_deref() == Some("about:blank") {
                return;
            }
            download_submitted.set(false);
            // A download keeps the frame's document unchanged. A document load is an error response.
            let message = document.and_then(|document| document.body())
                .and_then(|body| body.text_content())
                .and_then(|text| serde_json::from_str::<ApiError>(&text).ok())
                .map(|error| error.message)
                .unwrap_or_else(|| "L’archive n’a pas pu être téléchargée. Réessayez.".into());
            archive_error.set(Some(message));
        }
    />
    {move || archive_error.get().map(|message| view! {
        <div class="error-banner" role="alert">
            <span>{message}</span>
            <button type="button" title="Fermer l’erreur" on:click=move |_| archive_error.set(None)><Icon name=Glyph::X/></button>
        </div>
    })}
    <Show when=move ||!s.visible().is_empty() fallback=move ||view!{<div class="empty-state"><div class="empty-icon"><Icon name=Glyph::Folder/></div><h2>{move ||if s.search.get().is_empty(){"Un peu d’espace pour vos idées"}else{"Aucun résultat"}}</h2><p>"Glissez vos fichiers ici ou importez-les depuis votre ordinateur."</p><button class="primary" aria-label="Importer des fichiers" on:click=move |_|pick_files(s.path.get_untracked().as_str(),false)>"Importer des fichiers"</button><button class="text-button" on:click=move |_|pick_files(s.path.get_untracked().as_str(),true)>"Importer un dossier"</button></div>}>
    <div class="file-list-head" class:hidden=move ||s.grid.get()><button on:click=move |_|s.sort.set("name".into())>"Nom"</button><span>"Type"</span><button on:click=move |_|s.sort.set("size".into())>"Taille"</button><button on:click=move |_|s.sort.set("modified".into())>"Modification"</button></div>
    <div class="files" class:list=move ||!s.grid.get()>{move ||s.visible().into_iter().map(move |e|view!{<FileCard entry=e state=s selecting=selecting/>}).collect_view()}</div></Show>}
}
#[component]
fn FileCard(entry: Entry, state: State, selecting: RwSignal<bool>) -> impl IntoView {
    let s = state;
    let e = entry;
    let click = e.clone();
    let open = e.clone();
    let keyboard = e.clone();
    let menu = e.clone();
    let fav = e.clone();
    let select_path = e.path.as_str().to_string();
    let pressed_path = select_path.clone();
    let star_path = select_path.clone();
    let folder = e.kind == FileKind::Directory;
    view! {<article class="file-card" class:selected=move ||s.selected.with(|paths|paths.contains(&select_path)) tabindex="0" role="button" aria-label=e.name.clone() aria-pressed=move ||s.selected.with(|paths|paths.contains(&pressed_path)).to_string() draggable="true" data-entry=e.path.as_str().to_owned() data-folder=if folder{e.path.as_str().to_string()}else{String::new()}
        on:click=move |event|s.select(&click,selecting.get_untracked()||event.ctrl_key()||event.meta_key(),event.shift_key())
        on:dblclick=move |_|if !selecting.get_untracked(){s.open(open.clone());}
        on:keydown=move |event| {
            if event.target() != event.current_target() {return;}
            match event.key().as_str() {
                " " => s.select(&keyboard,true,event.shift_key()),
                "Enter" if selecting.get_untracked() => s.select(&keyboard,true,event.shift_key()),
                "Enter" => s.open(keyboard.clone()),
                _ => return,
            }
            event.prevent_default();
            event.stop_propagation();
        }
        on:contextmenu=move |event|{event.prevent_default();if !s.selected.get_untracked().iter().any(|p|p==menu.path.as_str()){s.select(&menu,false,false);}s.menu.set(Some((event.client_x(),event.client_y())));}>
        <span class="file-selection-mark" aria-hidden="true"><Icon name=Glyph::Check/></span>
        <div class="art-wrap"><FileArt entry=e.clone()/></div><div class="file-name"><strong title=e.name.clone()>{e.name.clone()}</strong><small>{if folder{"Dossier".into()}else{human_size(e.size)}}</small></div><span class="file-type">{if folder{"Dossier".into()}else{e.name.rsplit('.').next().unwrap_or("Fichier").to_uppercase()}}</span><span class="file-size">{if folder{"—".into()}else{human_size(e.size)}}</span><span class="file-date">{date(e.modified)}</span><button class="favorite-button" class:starred=move ||s.favorites.get().contains(&star_path) title="Ajouter ou retirer des favoris" on:click=move |event|{event.stop_propagation();s.favorite(fav.clone());}><Icon name=Glyph::Star/></button>
    </article>}
}
#[component]
pub fn Inspector(state: State) -> impl IntoView {
    let s = state;
    view! {<aside class="inspector"><div class="inspector-title"><strong>"Détails"</strong><button title="Masquer les détails" on:click=move |_|s.details.set(false)><Icon name=Glyph::X/></button></div>{move ||{
        let ids=s.selected.get();
        let entries=s.entries.get();
        let is_selected=|entry: &&Entry|ids.iter().any(|path|path==entry.path.as_str());
        let selected_files=entries.iter().filter(is_selected).filter(|entry|entry.kind==FileKind::File).collect::<Vec<_>>();
        let download=match selected_files.as_slice(){
            []=>None,
            [file]=>Some(view!{<a href=download_url(&file.path,false)><Icon name=Glyph::Download/>"Télécharger"</a>}.into_any()),
            _=>Some(view!{<button type="submit" form="archive-selection"><Icon name=Glyph::Download/>"Télécharger en ZIP"</button>}.into_any()),
        };
        let e=entries.iter().find(is_selected).cloned();
        if let Some(e)=e{let open=e.clone();let favorite=e.clone();let mime=e.mime.clone();view!{<div class="inspector-art"><FileArt entry=e.clone()/></div><h2>{e.name.clone()}</h2><p class="detail-caption">{if e.kind==FileKind::Directory{"Dossier partagé".into()}else{mime}}</p><div class="detail-actions"><button class="primary" on:click=move |_|s.open(open.clone())>"Ouvrir"</button><button title="Favori" on:click=move |_|s.favorite(favorite.clone())><Icon name=Glyph::Star/></button></div><dl><dt>"Taille"</dt><dd>{human_size(e.size)}</dd><dt>"Créé par"</dt><dd>{e.audit.as_ref().and_then(|a|a.created_by.clone()).unwrap_or_else(||"Auteur inconnu".into())}</dd><dt>"Créé le"</dt><dd>{e.audit.as_ref().and_then(|a|a.created_at).map(date).unwrap_or_else(||"Date inconnue".into())}</dd><dt>"Modifié par"</dt><dd>{e.audit.as_ref().and_then(|a|a.updated_by.clone()).unwrap_or_else(||"Auteur inconnu".into())}</dd><dt>"Modifié le"</dt><dd>{date(e.audit.as_ref().map(|a|a.updated_at).unwrap_or(e.modified))}</dd><dt>"Emplacement"</dt><dd class="detail-path">{e.path.as_str().to_string()}</dd><dt>"Partage"</dt><dd><span class="shared-dot"></span>"Toute l’équipe"</dd></dl><div class="inspector-links">{download}<button on:click=move |_|s.ask("rename")>"Renommer"</button><button class="danger" on:click=move |_|s.ask("trash")><Icon name=Glyph::Trash2/>"Placer dans la corbeille"</button></div>}.into_any()}
        else{view!{<div class="inspector-empty"><div class="orb-file"><Icon name=Glyph::FileText/></div><h3>"Chaque fichier a son histoire"</h3><p>"Sélectionnez un élément pour afficher ses détails et les actions disponibles."</p></div><div class="keyboard-tip"><kbd>"⌘"</kbd><span>"ou Ctrl + clic pour sélectionner plusieurs éléments"</span></div>}.into_any()}
    }}</aside>}
}
// Leptos delegates clicks to the document, so currentTarget isn't the backdrop.
fn clicked_backdrop(event: &web_sys::MouseEvent) -> bool {
    event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
        .is_some_and(|target| target.matches(".modal-scrim").unwrap_or(false))
}
#[component]
pub fn Dialogs(state: State) -> impl IntoView {
    let s = state;
    let dismiss = move |event: web_sys::MouseEvent| {
        if !clicked_backdrop(&event) {
            return;
        }
        let initial = if s.dialog.get_untracked().as_deref() == Some("rename") {
            s.chosen()
                .first()
                .map(|entry| entry.name.clone())
                .unwrap_or_default()
        } else {
            String::new()
        };
        if s.input.get_untracked() == initial {
            s.dialog.set(None);
        }
    };
    view! {<Show when=move ||s.dialog.get().is_some()><div class="modal-scrim" on:click=dismiss><form class="dialog" on:submit=move |e|{e.prevent_default();s.perform();}><div class="dialog-icon"><Icon name=Glyph::Folder/></div><h2>{move ||match s.dialog.get().as_deref(){Some("trash")=>"Placer dans la corbeille ?",Some("rename")=>"Renommer l’élément",_=>"Un nouveau dossier"}}</h2><p>{move ||if s.dialog.get().as_deref()==Some("trash"){format!("{} élément(s) seront déplacés dans la corbeille. Vous pourrez les restaurer.",s.selected.get().len())}else{"Choisissez un nom pour votre espace partagé.".into()}}</p><Show when=move ||s.dialog.get().as_deref()!=Some("trash")><input autofocus required aria-label="Nom" maxlength="255" prop:value=move ||s.input.get() on:input=move |e|s.input.set(event_target_value(&e))/></Show><div class="dialog-actions"><button type="button" class="secondary" on:click=move |_|s.dialog.set(None)>"Annuler"</button><button type="submit" class="primary">"Confirmer"</button></div></form></div></Show>}
}
#[component]
pub fn ContextMenu(state: State) -> impl IntoView {
    let s = state;
    view! {<Show when=move ||s.menu.get().is_some()><div class="menu-dismiss" on:click=move |_|s.menu.set(None)></div><div class="context-menu" role="menu" style=move ||{let (x,y)=s.menu.get().unwrap_or((0,0));format!("left:min({x}px, calc(100vw - 230px));top:min({y}px, calc(100vh - 310px))") }>
        <button on:click=move |_|{s.menu.set(None);if let Some(e)=s.chosen().first(){s.open(e.clone());}}>"Ouvrir"<kbd>"↵"</kbd></button><button on:click=move |_|{s.clipboard.set(Some((s.chosen(),false)));s.menu.set(None);}>"Copier"<kbd>"⌘ C"</kbd></button><button on:click=move |_|{s.clipboard.set(Some((s.chosen(),true)));s.menu.set(None);}>"Couper"<kbd>"⌘ X"</kbd></button><button on:click=move |_|{s.paste(s.path.get_untracked());s.menu.set(None);}>"Coller ici"<kbd>"⌘ V"</kbd></button><hr/><button disabled=move ||s.selected.get().len()!=1 on:click=move |_|s.ask("rename")>"Renommer"<kbd>"F2"</kbd></button><button on:click=move |_|{for e in s.chosen(){s.favorite(e);}s.menu.set(None);}>"Ajouter / retirer des favoris"</button><hr/><button class="danger" on:click=move |_|s.ask("trash")>"Placer dans la corbeille"</button>
    </div></Show>}
}
#[component]
pub fn Trash(state: State) -> impl IntoView {
    let s = state;
    view! {<div class="trash-list">{move ||s.trash.get().into_iter().map(move |item|{let restore=item.clone();let purge=item.clone();view!{<div class="trash-row"><Icon name=Glyph::Trash2/><div><strong>{item.entry.name}</strong><small>{format!("{} · Supprimé le {}",item.original.as_str(),date(item.deleted))}</small></div><button class="secondary" on:click=move |_|{let item=restore.clone();spawn_local(async move{let result=api::send("POST",&format!("/api/v1/trash/{}/restore",item.id),&RestoreRequest{destination:item.original}).await;match result{Ok(_)=>s.reload(),Err(e)=>s.error.set(e)}});}>"Restaurer"</button><button class="danger" on:click=move |_|{if !web_sys::window().is_some_and(|w|w.confirm_with_message("Supprimer définitivement cet élément et son contenu ? Cette action est irréversible.").unwrap_or(false)){return;}let item=purge.clone();spawn_local(async move{match api::send("DELETE",&format!("/api/v1/trash/{}",item.id),&()).await{Ok(_)=>s.reload(),Err(e)=>s.error.set(e)}});}>"Supprimer"</button></div>}}).collect_view()}<Show when=move ||s.trash.get().is_empty()><div class="empty-state"><Icon name=Glyph::Trash2/><h2>"La corbeille est vide"</h2><p>"Les éléments que vous supprimez apparaîtront ici."</p></div></Show></div>}
}
#[component]
pub fn Preview(state: State) -> impl IntoView {
    let s = state;
    let dismiss = move |event: web_sys::MouseEvent| {
        if clicked_backdrop(&event) && !s.saving.get_untracked() {
            s.close_preview();
        }
    };
    view! {<Show when=move ||s.preview.get().is_some()><div class="modal-scrim preview-scrim" on:click=dismiss><section class="preview-modal"><header><div><strong>{move ||s.preview.get().map(|e|e.name).unwrap_or_default()}</strong><small>{move ||s.preview.get().map(|e|human_size(e.size)).unwrap_or_default()}</small></div><div class="preview-actions"><Show when=move ||s.text.get().is_some()><button class="secondary" on:click=move |_|s.editing.update(|v|*v=!*v)>{move ||if s.editing.get(){"Aperçu"}else{"Modifier"}}</button><button class="primary" disabled=move ||s.saving.get() on:click=move |_|s.save()>{move ||if s.saving.get(){"Enregistrement…"}else{"Enregistrer"}}</button></Show><button title="Fermer l’aperçu" on:click=move |_|s.close_preview()><Icon name=Glyph::X/></button></div></header>
    <Show when=move ||!s.error.get().is_empty()><div class="error-banner" role="alert"><span>{move ||s.error.get()}</span><button aria-label="Fermer l’erreur" on:click=move |_|s.error.set(String::new())><Icon name=Glyph::X/></button></div></Show><div class="preview-body">{move ||s.preview.get().map(|e|{
        let src=download_url(&e.path,true);
        if matches!(e.mime.as_str(),"image/png"|"image/jpeg"|"image/gif"|"image/webp"){view!{<div class="image-preview"><img src=src alt=e.name/></div>}.into_any()}
        else if e.mime.starts_with("video/"){view!{<video controls preload="metadata" src=src></video>}.into_any()}
        else if e.mime.starts_with("audio/"){view!{<audio controls preload="metadata" src=src></audio>}.into_any()}
        else if e.mime=="application/pdf"{view!{<iframe title="Aperçu PDF" sandbox="" src=src></iframe>}.into_any()}
        else if is_text(&e){view!{<Show when=move ||s.text.get().is_some() fallback=||view!{<div class="empty-state"><p>"Chargement du texte (limite : 1 Mio)…"</p></div>}><Show when=move ||s.editing.get() fallback=move ||view!{<div class="code-preview">{move ||s.draft.get().lines().enumerate().map(|(i,line)|view!{<div class="code-line"><span class="line-number">{i+1}</span><code>{highlight(line)}</code></div>}).collect_view()}</div>}><textarea class="code-editor" spellcheck="false" aria-label="Éditeur de texte" prop:value=move ||s.draft.get() on:input=move |e|s.draft.set(event_target_value(&e))></textarea></Show></Show>}.into_any()}
        else{view!{<div class="empty-state"><FileArt entry=e.clone()/><h2>"Ce format se découvre ailleurs"</h2><p>"Téléchargez le fichier pour l’ouvrir avec une application de votre ordinateur."</p><a class="primary" href=download_url(&e.path,false)>"Télécharger"</a></div>}.into_any()}
    })}</div><footer><span>{move ||if s.dirty(){"● Modifications non enregistrées"}else{"Aperçu sécurisé"}}</span><div><button class="text-button" on:click=move |_|{if let Some(w)=web_sys::window(){let _=w.alert_with_message("Pour VS Code : téléchargez le fichier, ouvrez-le sur votre poste puis réimportez votre version sous un nouveau nom. L’édition synchronisée est disponible dans Pad-Drive ; aucun helper local n’est installé.");}}>"Ouvrir avec VS Code…"</button><a href=move ||s.preview.get().map(|e|download_url(&e.path,false)).unwrap_or_default()>"Télécharger"</a></div></footer></section></div></Show>}
}
/// Small, escaped lexical highlighter. Never inserts source text as HTML.
fn highlight(line: &str) -> impl IntoView + use<> {
    let mut words = vec![];
    let mut word = String::new();
    for ch in line.chars() {
        if ch.is_alphanumeric() || ch == '_' {
            word.push(ch);
        } else {
            if !word.is_empty() {
                words.push(std::mem::take(&mut word));
            }
            words.push(ch.to_string());
        }
    }
    if !word.is_empty() {
        words.push(word);
    }
    words
        .into_iter()
        .map(|w| {
            let class = if matches!(
                w.as_str(),
                "fn" | "let"
                    | "mut"
                    | "pub"
                    | "use"
                    | "import"
                    | "from"
                    | "def"
                    | "class"
                    | "return"
                    | "const"
                    | "function"
                    | "async"
                    | "await"
                    | "if"
                    | "else"
                    | "for"
                    | "while"
                    | "true"
                    | "false"
                    | "null"
                    | "SELECT"
                    | "FROM"
                    | "WHERE"
            ) {
                "token-keyword"
            } else if w.chars().all(|c| c.is_ascii_digit()) {
                "token-number"
            } else {
                ""
            };
            view! {<span class=class>{w}</span>}
        })
        .collect_view()
}
