// Pesidée pour Windows et Mac : une fenêtre, des menus, et les réponses dans un fichier local.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{fs, io::ErrorKind, path::PathBuf, sync::Mutex};
use tauri::{
    menu::{AboutMetadata, Menu, MenuItem, PredefinedMenuItem, Submenu},
    webview::NewWindowResponse,
    AppHandle, Manager, WebviewUrl, WebviewWindowBuilder,
};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};
use tauri_plugin_opener::OpenerExt;

const SITE: &str = "https://mailtomehome-stack.github.io/40-questions/";
const TAILLE_MAX: u64 = 5_000_000;

struct Zoom(Mutex<f64>);
struct Ecriture(Mutex<()>);

fn dossier(app: &AppHandle) -> Result<PathBuf, String> {
    app.path().app_data_dir().map_err(|e| e.to_string())
}

/// Les réponses gardées. Un fichier abîmé est mis de côté, jamais effacé.
#[tauri::command]
fn lire(app: AppHandle) -> Result<Option<String>, String> {
    let d = dossier(&app)?;
    let f = d.join("reponses.json");
    let octets = match fs::read(&f) {
        Ok(o) => o,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.to_string()),
    };
    if serde_json::from_slice::<serde_json::Value>(&octets).is_ok_and(|v| v.is_object()) {
        return String::from_utf8(octets).map(Some).map_err(|e| e.to_string());
    }
    fs::rename(&f, d.join("reponses-illisibles.json")).map_err(|e| e.to_string())?;
    Ok(None)
}

/// Écrit à côté puis remplace : une coupure ne laisse pas un fichier à moitié écrit.
#[tauri::command]
fn garder(app: AppHandle, verrou: tauri::State<Ecriture>, texte: Option<String>) -> Result<(), String> {
    let _v = verrou.0.lock().map_err(|e| e.to_string())?;
    let d = dossier(&app)?;
    let f = d.join("reponses.json");
    match texte {
        Some(t) => {
            fs::create_dir_all(&d).map_err(|e| e.to_string())?;
            let neuf = d.join("reponses.json.neuf");
            fs::write(&neuf, t).map_err(|e| e.to_string())?;
            fs::rename(&neuf, &f).map_err(|e| e.to_string())
        }
        None => match fs::remove_file(&f) {
            Err(e) if e.kind() != ErrorKind::NotFound => Err(e.to_string()),
            _ => Ok(()),
        },
    }
}

#[tauri::command]
async fn enregistrer(app: AppHandle, nom: String, texte: String) -> Result<bool, String> {
    let ext = if nom.ends_with(".json") { ("Sauvegarde Pesidée", "json") } else { ("Texte", "txt") };
    let mut boite = app.dialog().file().set_file_name(&nom).add_filter(ext.0, &[ext.1]);
    if let Ok(d) = app.path().document_dir() {
        boite = boite.set_directory(d);
    }
    let Some(choix) = boite.blocking_save_file() else {
        return Ok(false);
    };
    let chemin = choix.into_path().map_err(|e| e.to_string())?;
    // La marque d'ordre des octets aide le Bloc-notes à reconnaître les accents du rapport.
    let contenu = if ext.1 == "txt" { format!("\u{feff}{}", texte.replace('\n', if cfg!(windows) { "\r\n" } else { "\n" })) } else { texte };
    fs::write(chemin, contenu).map(|_| true).map_err(|e| format!("Enregistrement impossible : {e}"))
}

#[tauri::command]
async fn ouvrir(app: AppHandle) -> Result<Option<String>, String> {
    let Some(choix) = app.dialog().file().add_filter("Sauvegarde Pesidée", &["json", "txt"]).blocking_pick_file() else {
        return Ok(None);
    };
    let chemin = choix.into_path().map_err(|e| e.to_string())?;
    let illisible = |e: std::io::Error| format!("Lecture impossible : {e}");
    if fs::metadata(&chemin).map_err(illisible)?.len() > TAILLE_MAX {
        return Err("Fichier trop volumineux pour une sauvegarde de Pesidée.".into());
    }
    let octets = fs::read(&chemin).map_err(illisible)?;
    Ok(Some(String::from_utf8_lossy(&octets).trim_start_matches('\u{feff}').to_string()))
}

#[tauri::command]
async fn confirmer(app: AppHandle, texte: String, oui: String) -> bool {
    app.dialog()
        .message(texte)
        .title("Pesidée")
        .kind(MessageDialogKind::Warning)
        .buttons(MessageDialogButtons::OkCancelCustom(oui, "Annuler".into()))
        .blocking_show()
}

/// Sources et contact : dans le navigateur ou la messagerie, jamais dans la fenêtre.
#[tauri::command]
fn lien(app: AppHandle, adresse: String) -> Result<(), String> {
    if !(adresse.starts_with("https://") || adresse.starts_with("mailto:")) {
        return Err("Lien refusé.".into());
    }
    app.opener().open_url(adresse, None::<&str>).map_err(|e| format!("Ouverture du lien impossible : {e}"))
}

fn menus(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let art = |id: &str, t: &str, r: Option<&str>| MenuItem::with_id(app, id, t, true, r);
    let trait_ = || PredefinedMenuItem::separator(app);
    let infos = AboutMetadata {
        name: Some("Pesidée".into()),
        version: Some(app.package_info().version.to_string()),
        copyright: Some("© 2026 Dominique Casoni. Tous droits réservés.".into()),
        icon: app.default_window_icon().cloned(),
        ..Default::default()
    };
    let a_propos = PredefinedMenuItem::about(app, Some("À propos de Pesidée"), Some(infos))?;
    let menu = Menu::new(app)?;

    #[cfg(target_os = "macos")]
    menu.append(&Submenu::with_items(app, "Pesidée", true, &[
        &a_propos,
        &trait_()?,
        &PredefinedMenuItem::hide(app, Some("Masquer Pesidée"))?,
        &PredefinedMenuItem::hide_others(app, Some("Masquer les autres"))?,
        &PredefinedMenuItem::show_all(app, Some("Tout afficher"))?,
        &trait_()?,
        &PredefinedMenuItem::quit(app, Some("Quitter Pesidée"))?,
    ])?)?;

    let fichier = Submenu::with_items(app, "Fichier", true, &[
        &art("ouvrir", "Ouvrir une sauvegarde…", Some("CmdOrCtrl+O"))?,
        &art("sauver", "Enregistrer une sauvegarde…", Some("CmdOrCtrl+S"))?,
        &art("rapport", "Enregistrer le rapport…", Some("CmdOrCtrl+Shift+S"))?,
    ])?;
    #[cfg(not(target_os = "macos"))]
    fichier.append_items(&[&trait_()?, &art("quitter", "Quitter", None)?])?;
    menu.append(&fichier)?;

    // Sur Mac, copier et coller au clavier passent par ce menu.
    #[cfg(target_os = "macos")]
    menu.append(&Submenu::with_items(app, "Édition", true, &[
        &PredefinedMenuItem::undo(app, Some("Annuler"))?,
        &PredefinedMenuItem::redo(app, Some("Rétablir"))?,
        &trait_()?,
        &PredefinedMenuItem::cut(app, Some("Couper"))?,
        &PredefinedMenuItem::copy(app, Some("Copier"))?,
        &PredefinedMenuItem::paste(app, Some("Coller"))?,
        &PredefinedMenuItem::select_all(app, Some("Tout sélectionner"))?,
    ])?)?;

    menu.append(&Submenu::with_items(app, "Présentation", true, &[
        &art("plus", "Agrandir", Some("CmdOrCtrl+="))?,
        &art("moins", "Réduire", Some("CmdOrCtrl+-"))?,
        &art("reel", "Taille réelle", Some("CmdOrCtrl+0"))?,
    ])?)?;

    #[cfg(target_os = "macos")]
    menu.append(&Submenu::with_items(app, "Fenêtre", true, &[
        &PredefinedMenuItem::minimize(app, Some("Placer dans le Dock"))?,
        &PredefinedMenuItem::fullscreen(app, Some("Plein écran"))?,
    ])?)?;

    let aide = Submenu::with_items(app, "Aide", true, &[&art("site", "Pesidée en ligne", None)?, &art("principe", "Le principe et l'auteur", None)?])?;
    #[cfg(not(target_os = "macos"))]
    aide.append_items(&[&trait_()?, &a_propos])?;
    menu.append(&aide)?;
    Ok(menu)
}

fn au_menu(app: &AppHandle, id: &str) {
    let Some(f) = app.get_webview_window("main") else { return };
    match id {
        "ouvrir" | "sauver" | "rapport" => {
            let _ = f.eval(format!("dispatchEvent(new CustomEvent('pesidee-menu',{{detail:'{id}'}}))"));
        }
        "plus" | "moins" | "reel" => {
            let etat = app.state::<Zoom>();
            let mut z = etat.0.lock().unwrap_or_else(|e| e.into_inner());
            *z = match id { "plus" => (*z + 0.1).min(2.5), "moins" => (*z - 0.1).max(0.5), _ => 1.0 };
            let _ = f.set_zoom(*z);
        }
        "site" => { let _ = lien(app.clone(), SITE.into()); }
        "principe" => { let _ = lien(app.clone(), format!("{SITE}a-propos/")); }
        "quitter" => app.exit(0),
        _ => {}
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(f) = app.get_webview_window("main") {
                let _ = f.unminimize();
                let _ = f.set_focus();
            }
        }))
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::Builder::new().open_js_links_on_click(false).build())
        .manage(Zoom(Mutex::new(1.0)))
        .manage(Ecriture(Mutex::new(())))
        .invoke_handler(tauri::generate_handler![lire, garder, enregistrer, ouvrir, confirmer, lien])
        .menu(menus)
        .on_menu_event(|app, e| au_menu(app, e.id().as_ref()))
        .setup(|app| {
            WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .title("Pesidée")
                .inner_size(1180.0, 820.0)
                .min_inner_size(420.0, 480.0)
                // Rien d'autre que la page embarquée ne peut s'afficher ici.
                .on_navigation(|u| u.scheme() == "tauri" || u.host_str() == Some("tauri.localhost"))
                .on_new_window(|_, _| NewWindowResponse::Deny)
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("Pesidée n'a pas pu démarrer");
}
