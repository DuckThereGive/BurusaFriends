use eframe::egui::{self, Color32, RichText, Vec2, TextureHandle};
use burusa_core::CAST;
use cidade_dorme::{MatchSetup, Mode};
const BG: Color32 = Color32::from_rgb(19, 18, 30);
const PANEL: Color32 = Color32::from_rgb(29, 27, 44);
const ACCENT: Color32 = Color32::from_rgb(192, 165, 250);
const MUTED: Color32 = Color32::from_rgb(165, 159, 185);
const PORTRAITS: [&[u8];6] = [
    include_bytes!("../../../assets/characters/riko.png"), include_bytes!("../../../assets/characters/yuna.png"), include_bytes!("../../../assets/characters/akira.png"), include_bytes!("../../../assets/characters/hina.png"), include_bytes!("../../../assets/characters/reina.png"), include_bytes!("../../../assets/characters/mei.png"),
];
const FULL: [&[u8];6] = [
    include_bytes!("../../../assets/characters/riko_full.png"), include_bytes!("../../../assets/characters/yuna_full.png"), include_bytes!("../../../assets/characters/akira_full.png"), include_bytes!("../../../assets/characters/hina_full.png"), include_bytes!("../../../assets/characters/reina_full.png"), include_bytes!("../../../assets/characters/mei_full.png"),
];
#[derive(Clone, Copy, PartialEq, Eq)]
enum Page { Home, Games, Gallery, Lobby, Settings }
struct Hub { page: Page, portraits: Vec<TextureHandle>, full: Vec<TextureHandle>, selected: usize, mode: Mode, controlled: usize, setup: Option<MatchSetup>, reveal: bool, scale: f32 }
fn texture(ctx: &egui::Context, name: &str, data: &[u8]) -> TextureHandle {
    let rgba = image::load_from_memory(data).expect("PNG incorporado inválido").to_rgba8();
    let size = [rgba.width() as usize,rgba.height() as usize];
    ctx.load_texture(name, egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw()), egui::TextureOptions::NEAREST)
}
fn panel() -> egui::Frame { egui::Frame::new().fill(PANEL).corner_radius(12).inner_margin(14) }
fn color(i: usize) -> Color32 { let [r,g,b]=CAST[i].color; Color32::from_rgb(r,g,b) }
fn title(ui: &mut egui::Ui, s: &str) { ui.label(RichText::new(s).size(28.0).strong()); }
fn muted(ui: &mut egui::Ui, s: &str) { ui.label(RichText::new(s).color(MUTED)); }
impl Hub {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut style=(*cc.egui_ctx.style()).clone();
        style.visuals=egui::Visuals::dark(); style.visuals.panel_fill=BG; style.visuals.window_fill=PANEL;
        style.visuals.widgets.inactive.bg_fill=Color32::from_rgb(47,43,65);
        style.visuals.widgets.hovered.bg_fill=Color32::from_rgb(70,59,96);
        style.visuals.selection.bg_fill=Color32::from_rgb(96,75,139);
        style.spacing.item_spacing=Vec2::new(10.0,10.0);
        cc.egui_ctx.set_style(style);
        let portraits=PORTRAITS.iter().enumerate().map(|(i,b)|texture(&cc.egui_ctx,CAST[i].id,b)).collect();
        let full=FULL.iter().enumerate().map(|(i,b)|texture(&cc.egui_ctx,&format!("{}_full",CAST[i].id),b)).collect();
        Self { page:Page::Home, portraits, full, selected:0, mode:Mode::Spectator,controlled:0,setup:None,reveal:false,scale:1.0 }
    }
    fn go(&mut self,p:Page) { self.page=p; }
    fn portrait(&self,ui:&mut egui::Ui,i:usize,size:f32) { ui.add(egui::Image::new(&self.portraits[i]).fit_to_exact_size(Vec2::splat(size)).corner_radius(8)); }
    fn roster(&mut self,ui:&mut egui::Ui) {
        let cols=if ui.available_width()>780.0 {6} else if ui.available_width()>410.0 {3} else {2};
        let w=((ui.available_width()-(cols-1) as f32*10.0)/cols as f32-28.0).clamp(76.0,142.0);
        for start in (0..6).step_by(cols) { ui.horizontal(|ui| { for i in start..(start+cols).min(6) { panel().show(ui,|ui| { ui.set_width(w); self.portrait(ui,i,w); ui.label(RichText::new(CAST[i].name).color(color(i)).strong().size(17.0)); ui.label(RichText::new(CAST[i].trait_name).small().color(MUTED)); if ui.button("Ver perfil").clicked(){self.selected=i; self.go(Page::Gallery);} }); } }); }
    }
    fn game_card(&mut self,ui:&mut egui::Ui) {
        panel().show(ui,|ui| { ui.label(RichText::new("MINIGAME 01  /  DISPONÍVEL").small().color(ACCENT)); ui.heading("Cidade Dorme"); muted(ui,"Dedução social  •  6 participantes  •  Jogador ou espectador"); ui.label("Uma assassina, um anjo, uma detetive e três cidadãs. Quem está blefando?"); if ui.add_sized([190.0,36.0],egui::Button::new(RichText::new("Abrir sala  >").strong()).fill(Color32::from_rgb(97,75,145))).clicked(){self.go(Page::Lobby);} });
    }
    fn home(&mut self,ui:&mut egui::Ui) {
        ui.label(RichText::new("SEU UNIVERSO DE MINIGAMES").color(ACCENT).small());
        title(ui,"Bem-vindo ao Burusa Friends"); muted(ui,"Seis amigas. Novas histórias a cada partida."); ui.add_space(8.0);
        self.game_card(ui); ui.add_space(8.0); ui.heading("Conheça o elenco"); self.roster(ui);
        ui.add_space(8.0); muted(ui,"Próximas expansões: novos minigames, diálogos, animações e estatísticas.");
    }
    fn games(&mut self,ui:&mut egui::Ui) { title(ui,"Minigames"); muted(ui,"Escolha uma experiência."); self.game_card(ui); panel().show(ui,|ui|{ui.heading("Novos jogos");muted(ui,"Em planejamento. Cada minigame será um módulo independente.");}); }
    fn gallery(&mut self,ui:&mut egui::Ui) {
        title(ui,"Galeria de personagens"); ui.horizontal_wrapped(|ui|{ for (i,c) in CAST.iter().enumerate(){ui.selectable_value(&mut self.selected,i,c.name);} });
        let i=self.selected; panel().show(ui,|ui| {ui.horizontal_top(|ui| {let size=ui.available_width().min(330.0)*0.8; ui.add(egui::Image::new(&self.full[i]).fit_to_exact_size(Vec2::splat(size))); ui.vertical(|ui| {ui.label(RichText::new(CAST[i].name).size(27.0).color(color(i)).strong()); muted(ui,CAST[i].trait_name); ui.label(CAST[i].description); ui.add_space(10.0); muted(ui,"Figurino casual • arte de referência original");});});});
    }
    fn lobby(&mut self,ui:&mut egui::Ui) {
        title(ui,"Cidade Dorme"); muted(ui,"Sala de preparação  /  protótipo de sorteio");
        ui.horizontal(|ui| {if ui.selectable_value(&mut self.mode,Mode::Spectator,"Espectador").changed(){self.setup=None;self.reveal=false;} if ui.selectable_value(&mut self.mode,Mode::Player,"Jogar").changed(){self.setup=None;self.reveal=false;} });
        if self.mode==Mode::Player {ui.label("Escolha quem você controla:"); ui.horizontal_wrapped(|ui| {for (i,c) in CAST.iter().enumerate(){if ui.selectable_value(&mut self.controlled,i,c.name).changed(){self.setup=None;self.reveal=false;}}});}
        let cols=if ui.available_width()>750.0 {6} else {3}; let w=((ui.available_width()-10.0*(cols-1) as f32)/cols as f32-28.0).clamp(65.0,130.0);
        for start in (0..6).step_by(cols) {ui.horizontal(|ui| {for i in start..(start+cols).min(6) {panel().show(ui,|ui|{ui.set_width(w);self.portrait(ui,i,w);ui.label(RichText::new(CAST[i].name).color(color(i)).strong()); if self.mode==Mode::Player&&i==self.controlled{ui.label(RichText::new("VOCÊ").small().color(ACCENT));} let r=self.setup.as_ref().and_then(|s|s.visible_role(i,self.reveal));ui.label(r.map(|x|x.label()).unwrap_or("Papel secreto"));});}});}
        ui.horizontal_wrapped(|ui|{ if ui.button(if self.setup.is_some(){"Sortear novamente"}else{"Sortear papéis"}).clicked(){self.setup=Some(MatchSetup::new(self.mode,self.controlled));self.reveal=false;} if self.mode==Mode::Spectator&&self.setup.is_some(){ui.checkbox(&mut self.reveal,"Revelar papéis");} if ui.button("Voltar").clicked(){self.go(Page::Games);} });
        panel().show(ui,|ui|{ui.heading("Regras previstas"); ui.label("1 assassina • 1 anjo • 1 detetive • 3 cidadãs"); ui.label("Durante a noite: eliminar, proteger e investigar. Com três sobreviventes, a votação decide a partida.");muted(ui,"Nesta versão: somente seleção e distribuição de papéis. Ciclo noturno, diálogos, IA e votação ainda não implementados.");});
    }
}
impl eframe::App for Hub {
    fn update(&mut self,ctx:&egui::Context,_frame:&mut eframe::Frame) {
        egui::SidePanel::left("nav").resizable(false).default_width(210.0).show(ctx,|ui|{
            ui.add_space(20.0); ui.label(RichText::new("BURUSA").size(30.0).strong().color(ACCENT));ui.label(RichText::new("F R I E N D S").size(17.0).strong());ui.add_space(16.0);
            ui.label(RichText::new("NAVEGAÇÃO").small().color(MUTED));
            for (p,s) in [(Page::Home,"Início"),(Page::Games,"Minigames"),(Page::Gallery,"Personagens"),(Page::Settings,"Configurações")] { if ui.add_sized([180.0,36.0],egui::Button::new(s).fill(if self.page==p||(self.page==Page::Lobby&&p==Page::Games){Color32::from_rgb(97,75,145)}else{PANEL})).clicked(){self.go(p);} }
            ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT),|ui|{muted(ui,"v0.1.0  /  Fundação"); ui.separator();});
        });
        egui::CentralPanel::default().show(ctx,|ui|{egui::ScrollArea::vertical().show(ui,|ui|{ui.add_space(12.0); match self.page {Page::Home=>self.home(ui),Page::Games=>self.games(ui),Page::Gallery=>self.gallery(ui),Page::Lobby=>self.lobby(ui),Page::Settings=>{title(ui,"Configurações"); panel().show(ui,|ui|{ui.label("Escala da interface");if ui.add(egui::Slider::new(&mut self.scale,0.8..=1.5).step_by(0.1)).changed(){ctx.set_zoom_factor(self.scale);} if ui.button("Restaurar escala").clicked(){self.scale=1.0;ctx.set_zoom_factor(1.0);} muted(ui,"Preferências valem para esta sessão.");});}}});});
    }
}
fn main() -> eframe::Result<()> {
    let options=eframe::NativeOptions { viewport:egui::ViewportBuilder::default().with_inner_size([1280.0,760.0]).with_min_inner_size([900.0,600.0]), ..Default::default() };
    eframe::run_native("Burusa Friends",options,Box::new(|cc|Ok(Box::new(Hub::new(cc)))))
}
