mod gui;
pub mod merge_style;
mod theme;

pub static EDIT_HANDLE: aviutl2::generic::GlobalEditHandle =
    aviutl2::generic::GlobalEditHandle::new();

#[aviutl2::plugin(GenericPlugin)]
struct TintedAviutl2 {
    window: aviutl2_eframe::EframeWindow,
}

impl aviutl2::generic::GenericPlugin for TintedAviutl2 {
    fn new(_info: aviutl2::AviUtl2Info) -> aviutl2::AnyResult<Self> {
        let window = aviutl2_eframe::EframeWindow::new("Tinted AviUtl2", |cc, _| {
            Ok(Box::new(gui::TintedAviutl2App::new(cc)))
        })?;
        Ok(Self { window })
    }

    fn plugin_info(&self) -> aviutl2::generic::GenericPluginTable {
        aviutl2::generic::GenericPluginTable {
            name: "tinted_aviutl2.aux2".to_string(),
            information: format!(
                "tinted-theming for AviUtl2 / v{} / https://github.com/sevenc-nanashi/tinted-aviutl2",
                env!("CARGO_PKG_VERSION")
            ),
        }
    }

    fn register(&mut self, registry: &mut aviutl2::generic::HostAppHandle) {
        registry.register_menus::<Self>();
        EDIT_HANDLE.init(registry.create_edit_handle());
    }
}

#[aviutl2::generic::menus]
impl TintedAviutl2 {
    #[config(name = "Tinted AviUtl2")]
    fn show_config(&self, _hwnd: aviutl2::Win32WindowHandle) -> aviutl2::AnyResult<()> {
        use aviutl2_eframe::egui::ViewportCommand;

        let ctx = self.window.egui_ctx()?;
        ctx.send_viewport_cmd(ViewportCommand::Decorations(true));
        ctx.send_viewport_cmd(ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(ViewportCommand::Focus);
        Ok(())
    }
}

aviutl2::register_generic_plugin!(TintedAviutl2);
