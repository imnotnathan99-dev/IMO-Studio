// One set of controls for Home and the editor. Use the renderer's existing
// settings store, including device-specific defaults and thermal limits.
use egui::{Color32, Context, Id, RichText, Ui};
use rustudio_core::rustudio_settings as rs;
use rustudio_engine::theme;

const KEYS: [&str; 8] = ["quality","resolution","detail","shadows","grass","ssao","bloom","fps"];
const PROFILES: [(&str,[&str;8]);3] = [
    ("Lite", ["manual","33","low","off","off","off","off","30"]),
    ("Balanced", ["automatic","50","medium","reduced","reduced","off","off","60"]),
    ("Quality", ["manual","75","high","full","full","on","on","60"]),
];

fn set(key:&str,value:&str) {
    let rs::OptKind::Choice(items) = rs::opt(key).kind else {return};
    rs::set_choice(key,value,items[0].0);
}
fn key() -> Id {Id::new("imo.graphics")}
pub fn open(ctx:&Context) {ctx.data_mut(|d|d.insert_temp(key(),true));}

fn button(ui:&mut Ui,label:&str,active:bool,width:f32)->bool {
    let bg = if active {theme::accent()} else {Color32::from_rgb(43,42,48)};
    ui.add_sized([width,34.0],egui::Button::new(RichText::new(label).color(Color32::WHITE).size(12.0))
        .fill(bg).corner_radius(7.0)).clicked()
}

pub fn show(ctx:&Context) {
    if !ctx.data(|d|d.get_temp::<bool>(key()).unwrap_or(false)) {return;}
    let screen=ctx.content_rect();
    let w=(screen.width()-52.0).clamp(210.,406.);
    let mut done=false;
    let modal=egui::Modal::new(key()).frame(egui::Frame::new()
        .fill(Color32::from_rgb(19,18,23)).inner_margin(14.0).corner_radius(14.0)
        .stroke(egui::Stroke::new(1.,Color32::from_rgb(82,48,56))))
        .show(ctx,|ui|{
            ui.set_width(w);
            ui.horizontal(|ui|{
                ui.label(RichText::new("Performance").strong().size(18.).color(Color32::WHITE));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                    done=button(ui,"Done",true,64.);
                });
            });
            ui.add_space(6.);
            egui::ScrollArea::vertical().max_height((screen.height()-108.).max(80.))
                .scroll_source(egui::scroll_area::ScrollSource::ALL).show(ui,|ui|{
                ui.spacing_mut().item_spacing=egui::vec2(4.,5.);
                ui.visuals_mut().override_text_color=Some(Color32::from_gray(225));
                let width=ui.available_width()-5.;
                ui.horizontal(|ui|{
                    for (label,values) in PROFILES {
                        let active=KEYS.iter().zip(values).all(|(k,v)|rs::performance_value(k)==v);
                        if button(ui,label,active,(width-8.)/3.) {
                            for (k,v) in KEYS.into_iter().zip(values) {set(k,v);}
                            rs::flush();
                        }
                    }
                });
                ui.label(RichText::new("Lite saves power. Balanced adjusts detail during Play. Changes save automatically.").size(12.));
                for k in ["fps","resolution","quality","detail","shadows","grass","ssao","bloom"] {
                    let opt=rs::opt(k);
                    let rs::OptKind::Choice(choices)=opt.kind else {continue};
                    let choices=if k=="fps" {&[("30","30"),("60","60"),("90","90"),("120","120"),("display","Auto")][..]} else {choices};
                    ui.add_space(4.);
                    ui.label(RichText::new(if k=="fps" {"Frame limit (FPS)"} else {opt.label}).strong());
                    let current=rs::performance_value(k);
                    let n=choices.len() as f32;
                    ui.horizontal(|ui|{
                        for &(v,label) in choices {
                            if button(ui,label,current==v,(width+4.)/n-4.) {
                                set(k,v);
                                if matches!(k,"detail"|"shadows"|"grass"|"ssao"|"bloom") {set("quality","manual");}
                                rs::flush();
                            }
                        }
                    });
                }
                ui.label(RichText::new("Changing detail, shadows, grass or effects switches to Manual. The phone may lower FPS to manage heat.").size(12.));
                ui.add_space(6.);
            });
        });
    if done || modal.should_close() {ctx.data_mut(|d|d.insert_temp(key(),false));}
}
