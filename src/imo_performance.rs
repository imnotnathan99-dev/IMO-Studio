// Shared by first-run setup, Home and the touch editor. Estimated budgets,
// not measured device performance. UI zoom never changes the scene budget.
use egui::{Color32, Context, Id, RichText, Ui};
use rustudio_core::rustudio_settings as rs;
use crate::android_bridge as bridge;

const KEYS: [&str; 8] = ["quality","resolution","detail","shadows","grass","ssao","bloom","fps"];
const PROFILES: [(&str,[&str;8]);3] = [
    ("LOW", ["manual","25","low","off","off","off","off","30"]),
    ("MEDIUM", ["automatic","50","medium","reduced","reduced","off","off","60"]),
    ("HIGH", ["manual","100","high","full","full","on","on","60"]),
];

fn set(key:&str,value:&str) {
    let rs::OptKind::Choice(items) = rs::opt(key).kind else {return};
    rs::set_choice(key,value,items[0].0);
}
pub fn current() -> Option<usize> {
    PROFILES.iter().position(|(_,values)| KEYS.iter().zip(values).all(|(k,v)|rs::performance_value(k)==*v))
}
pub fn apply(i:usize) {
    for (k,v) in KEYS.into_iter().zip(PROFILES[i].1) {set(k,v);}
    rs::flush();
}
fn key() -> Id {Id::new("imo.graphics")}
pub fn dismiss(ctx:&Context) {ctx.data_mut(|d|d.insert_temp(key(),false));}
pub fn open(ctx:&Context) {ctx.data_mut(|d|d.insert_temp(key(),true));}

fn button(ui:&mut Ui,label:&str,active:bool,width:f32,height:f32)->bool {
    let (bg,fg) = if active {(Color32::WHITE,Color32::BLACK)} else {(Color32::from_gray(37),Color32::WHITE)};
    ui.add_sized([width,height],egui::Button::new(RichText::new(label).color(fg).size(13.).strong())
        .fill(bg).corner_radius(9.0)).clicked()
}

fn columns(width:f32,count:usize)->usize {
    (((width+6.)/78.).floor().max(1.) as usize).min(count)
}

pub fn show(ctx:&Context,editor:&mut crate::app::Editor,home:bool) {
    #[cfg(target_os="android")]
    if rustudio_core::android_ffi::is_test_loop() {return;}
    if !ctx.data(|d|d.get_temp::<bool>(key()).unwrap_or(home && !cfg!(test))) {return;}
    let zoom=&mut editor.ui.zoom;
    let layout=&mut editor.mobile_ui.layout;
    let screen=ctx.content_rect();
    let [l,t,r,b]=bridge::safe_insets_for(ctx);
    let w=(screen.width()-2.*l.max(r)-44.).clamp(92.,410.);
    let height=(screen.height()-2.*t.max(b)-106.).max(52.);
    let mut done=false;
    let modal=egui::Modal::new(key()).frame(egui::Frame::new()
        .fill(Color32::from_gray(13)).inner_margin(14.0).corner_radius(15.0)
        .stroke(egui::Stroke::new(1.,Color32::from_gray(63))))
        .show(ctx,|ui|{
            ui.set_width(w);
            ui.visuals_mut().override_text_color=Some(Color32::from_gray(225));
            ui.spacing_mut().item_spacing=egui::vec2(6.,6.);
            ui.horizontal(|ui|{
                if w>=200. {ui.label(RichText::new("Performance").size(17.).strong());}
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                    done=button(ui,"Done",true,72.,42.);
                });
            });
            egui::ScrollArea::vertical().max_height(height)
                .scroll_source(egui::scroll_area::ScrollSource::ALL).show(ui,|ui|{
                let width=(ui.available_width()-10.).max(74.);
                let active=current();
                let labels=["LOW\nFast","MEDIUM\nNormal","HIGH\nUltra"];
                let n=if width>=234. {3} else {1};
                for (row,chunk) in labels.chunks(n).enumerate() {
                    ui.horizontal(|ui|{
                        for (col,label) in chunk.iter().enumerate() {
                            let i=row*n+col;
                            if button(ui,label,active==Some(i),(width+6.)/n as f32-6.,56.) {
                                apply(i);
                                bridge::haptic(bridge::HapticKind::Tick);
                            }
                        }
                    });
                }
                ui.label(RichText::new(match current() {
                    Some(0)=>"25% 3D · 30 FPS limit · No shadows, grass or screen effects",
                    Some(1)=>"50% 3D · 60 FPS limit · Automatic detail",
                    Some(2)=>"100% 3D · 60 FPS limit · Full effects, higher battery use",
                    _=>"Custom settings · Pick a preset or keep your current setup",
                }).size(12.));
                ui.separator();
                ui.label(RichText::new(format!("UI scale   {:.0}%",*zoom*100.)).strong());
                let n=if width>=158. {3} else {1};
                for chunk in ["−","Fit","+"].chunks(n) {
                    ui.horizontal(|ui|{
                        for label in chunk {
                            if button(ui,label,false,(width+6.)/n as f32-6.,44.) {
                                let dp=screen.width().min(screen.height())*ctx.zoom_factor();
                                *zoom=match *label {
                                    "−" => (*zoom-0.05).clamp(0.60,1.50),
                                    "+" => (*zoom+0.05).clamp(0.60,1.50),
                                    _ => crate::studio_ui::default_ui_zoom_for_sw_dp(dp),
                                };
                                ctx.set_zoom_factor(*zoom);
                            }
                        }
                    });
                }
                if rs::mobile_ui() || cfg!(any(target_os="android",target_os="ios")) {
                    let h=layout.haptics_enabled;
                    if button(ui,if h {"Touch feedback   On"}else{"Touch feedback   Off"},false,width,44.) {
                        layout.haptics_enabled=!h;
                        bridge::set_haptics_enabled(!h);
                        bridge::save_mobile_layout(layout);
                        bridge::haptic(bridge::HapticKind::Tick);
                    }
                }
                ui.collapsing("Advanced",|ui|{
                    let width=ui.available_width();
                    for k in ["fps","resolution","quality","detail","shadows","grass","ssao","bloom"] {
                        let opt=rs::opt(k);
                        let rs::OptKind::Choice(choices)=opt.kind else {continue};
                        let choices=if k=="fps" {&[("30","30"),("60","60"),("90","90"),("120","120"),("display","Auto")][..]} else {choices};
                        ui.label(if k=="fps" {"FPS limit"} else {opt.label});
                        let current=rs::performance_value(k);
                        let n=columns(width,choices.len());
                        for row in choices.chunks(n) {
                            ui.horizontal(|ui|{
                                for &(v,label) in row {
                                    if button(ui,label,current==v,(width+6.)/n as f32-6.,42.) {
                                        set(k,v);
                                        if matches!(k,"detail"|"shadows"|"grass"|"ssao"|"bloom") {set("quality","manual");}
                                        rs::flush();
                                    }
                                }
                            });
                        }
                    }
                });
            });
        });
    if done || modal.should_close() {ctx.data_mut(|d|d.insert_temp(key(),false));}
}

#[test]
fn valid_presets_and_narrow_layout() {
    for (_,values) in PROFILES {
        for (key,value) in KEYS.into_iter().zip(values) {
            let rs::OptKind::Choice(items)=rs::opt(key).kind else {panic!()};
            assert!(items.iter().any(|item|item.0==value),"{key}: {value}");
        }
    }
    assert_eq!(columns(118.,5),1);
    assert_eq!(columns(240.,5),3);
    assert_eq!(columns(400.,2),2);
}
