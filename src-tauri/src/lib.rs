// Reserva Labs no computador: uma janela que abre o site (https://reservaslab049.com.br/app/),
// fica na bandeja ao fechar, pode iniciar com o Windows e mostra os avisos como notificação do
// Windows. Todo o app vem do site e se atualiza sozinho; aqui é só a "casca", que se atualiza pelo
// GitHub Releases (tauri-plugin-updater).

use std::time::Duration;

use tauri::menu::{CheckMenuItem, Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_autostart::ManagerExt as _;
use tauri_plugin_opener::OpenerExt as _;
use tauri_plugin_updater::UpdaterExt as _;

const SITE: &str = "reservaslab049.com.br";
// Iniciar com o Windows abre escondido, direto na bandeja.
const OCULTO: &str = "--oculto";
const SEIS_HORAS: Duration = Duration::from_secs(6 * 60 * 60);

fn janela(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window("main")
}

// Ao mostrar, avisa a página para conferir os avisos na hora (app/src/lib/avisos.jsx).
fn mostrar(app: &AppHandle) {
    if let Some(j) = janela(app) {
        let _ = j.unminimize();
        let _ = j.show();
        let _ = j.set_focus();
        let _ = j.eval("window.dispatchEvent(new Event('rl-mostrou'))");
    }
}

// O único comando que a página do site alcança (capabilities/site.json): nada de arquivos, programas
// ou atualização. A página chama para todo aviso novo; com a janela à frente não precisa (o aviso já
// aparece na tela), então só mostra quando ela está escondida ou em segundo plano. A página não sabe
// disso sozinha: esconder a janela não muda o document.visibilityState do WebView2.
#[tauri::command]
fn notificar(app: AppHandle, titulo: String, texto: String) {
    if let Some(j) = janela(&app) {
        if j.is_visible().unwrap_or(false) && j.is_focused().unwrap_or(false) {
            return;
        }
    }
    let titulo: String = titulo.chars().take(80).collect();
    let texto: String = texto.chars().take(200).collect();
    #[cfg(windows)]
    {
        use tauri_winrt_notification::Toast;
        // Instalado, o atalho do Menu Iniciar leva este id (o instalador do Tauri faz isso).
        let id = app.config().identifier.clone();
        let app2 = app.clone();
        let _ = Toast::new(&id)
            .title(&titulo)
            .text1(&texto)
            .on_activated(move |_| {
                // Clique na notificação: mostra a janela e abre a aba Avisos (app/src/lib/push-desktop.js).
                let app3 = app2.clone();
                let _ = app2.run_on_main_thread(move || {
                    mostrar(&app3);
                    if let Some(j) = janela(&app3) {
                        let _ = j.eval("window.dispatchEvent(new CustomEvent('rl-abrir-avisos'))");
                    }
                });
                Ok(())
            })
            .show();
    }
    #[cfg(not(windows))]
    let _ = (app, titulo, texto);
}

fn bandeja(app: &AppHandle) -> tauri::Result<()> {
    let abrir = MenuItem::with_id(app, "abrir", "Abrir", true, None::<&str>)?;
    let ligado = app.autolaunch().is_enabled().unwrap_or(false);
    let iniciar = CheckMenuItem::with_id(app, "iniciar", "Iniciar com o Windows", true, ligado, None::<&str>)?;
    let sair = MenuItem::with_id(app, "sair", "Sair", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&abrir, &iniciar, &sair])?;
    let iniciar2 = iniciar.clone();
    TrayIconBuilder::with_id("bandeja")
        .icon(app.default_window_icon().cloned().expect("ícone do programa"))
        .tooltip("Reserva Labs")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(move |app, ev| match ev.id().as_ref() {
            "abrir" => mostrar(app),
            "iniciar" => {
                let auto = app.autolaunch();
                let agora = auto.is_enabled().unwrap_or(false);
                let _ = if agora { auto.disable() } else { auto.enable() };
                let _ = iniciar2.set_checked(auto.is_enabled().unwrap_or(!agora));
            }
            "sair" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, ev| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = ev {
                mostrar(tray.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}

// A janela começa na tela local "Abrindo…" (dist/index.html), que confere a internet e vai para o
// site; sem conexão, ela mostra "Sem conexão" com "Tentar de novo". Link de fora do site (https,
// http, mailto) abre no navegador ou no e-mail; qualquer outro esquema é só bloqueado, para uma
// página comprometida não conseguir abrir programas do Windows (ms-msdt:, search-ms: etc.).
fn criar_janela(app: &AppHandle, oculto: bool) -> tauri::Result<()> {
    let app2 = app.clone();
    WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
        .title("Reserva Labs")
        .inner_size(1100.0, 760.0)
        .min_inner_size(380.0, 560.0)
        .visible(!oculto)
        .on_navigation(move |url| {
            let local = url.scheme() == "tauri" || url.host_str() == Some("tauri.localhost");
            let do_site = url.scheme() == "https" && url.host_str() == Some(SITE);
            if !local && !do_site && matches!(url.scheme(), "https" | "http" | "mailto") {
                let _ = app2.opener().open_url(url.as_str(), None::<&str>);
            }
            local || do_site
        })
        .build()?;
    Ok(())
}

// Confere atualização da casca 30 s depois de abrir e a cada 6 horas. No Windows o
// download_and_install abre o instalador em silêncio (por usuário, sem pedir administrador) e fecha o
// programa; o instalador reabre a versão nova com os mesmos argumentos (escondido continua escondido).
fn atualizar(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_secs(30)).await;
        loop {
            let nova = match app.updater() {
                Ok(u) => u.check().await.ok().flatten(),
                Err(_) => None,
            };
            if let Some(versao) = nova {
                let _ = versao.download_and_install(|_, _| {}, || {}).await;
            }
            tokio::time::sleep(SEIS_HORAS).await;
        }
    });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Primeiro: abrir de novo com o programa já aberto só mostra a janela que existe.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| mostrar(app)))
        .plugin(tauri_plugin_autostart::Builder::new().args([OCULTO]).build())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![notificar])
        .setup(|app| {
            let oculto = std::env::args().any(|a| a == OCULTO);
            criar_janela(app.handle(), oculto)?;
            bandeja(app.handle())?;
            atualizar(app.handle().clone());
            Ok(())
        })
        // Fechar no X esconde na bandeja; sair é pelo menu da bandeja.
        .on_window_event(|janela, ev| {
            if let WindowEvent::CloseRequested { api, .. } = ev {
                api.prevent_close();
                let _ = janela.hide();
            }
        })
        .run(tauri::generate_context!())
        .expect("erro ao abrir o Reserva Labs");
}
