// Independent orthographic model inspection. Reuse the editor's mesh-aware
// picker, yielding between batches so phone input stays responsive.
use super::*;
use glam::Vec3;
use std::collections::HashSet;
use rustudio_core::math::Ray;

// Estimated mobile budget. No second GPU surface or idle rendering.
const SIDE: usize = 384;
pub(crate) struct Scan {
    doc: u64,
    own: HashSet<Ref>,
    eye: Vec3,
    center: Vec3,
    right: Vec3,
    up: Vec3,
    scale: f32,
    pixels: Vec<u8>,
    hits: usize,
}

impl Editor {
    pub(crate) fn observe(&mut self, a: &J) -> R<Step> {
        if flag(a,"hide",false) {
            self.mcp.drone = None;
            return Ok(ToolResult::text("Observer hidden").into());
        }
        if self.game.is_playing() { return Err("Observer available in Edit only".into()); }
        if self.mcp.pending.iter().any(|p| matches!(p.op, Op::Observer(_))) {
            return Err("Wait for the current observer view to finish".into());
        }
        let doc = &self.game.doc;
        let roots = match s(a,"target") {
            Some(p) => vec![self.mcp_resolve(p)?],
            None => doc.selection.to_vec(),
        };
        if roots.is_empty() { return Err("Select parts or provide target, e.g. Workspace.Car".into()); }
        let (lo,hi) = crate::toolbox::insert::aabb(&doc.dom,&roots).ok_or("No parts in target")?;
        let center = (hi+lo)*0.5;
        let half = (hi-lo)*0.5;
        let radius = half.length().max(0.05);
        if !center.is_finite() || !radius.is_finite() { return Err("Invalid bounds".into()); }
        let mut own = HashSet::new();
        let mut stack = roots;
        while let Some(r) = stack.pop() {
            if own.insert(r) {
                if let Some(i) = doc.dom.get_by_ref(r) { stack.extend_from_slice(i.children()); }
            }
        }
        let (az,el) = match s(a,"view").unwrap_or("orbit") {
            "front" => (0.,0.), "back" => (180.,0.), "top" => (0.,90.),
            "bottom" => (0.,-90.), "left" => (-90.,0.), "right" => (90.,0.),
            "orbit" => (num(a,"azimuth").unwrap_or(35.)%360.,num(a,"elevation").unwrap_or(25.).clamp(-90.,90.)),
            _ => return Err("Unknown observer view".into()),
        };
        let (sy,cy) = (az as f32).to_radians().sin_cos();
        let (sp,cp) = (el as f32).to_radians().sin_cos();
        let out = Vec3::new(sy*cp,sp,cy*cp);
        let right = Vec3::new(cy,0.,-sy);
        let up = out.cross(right);
        let eye = center + out*radius*1.65;
        let extent = half.dot(right.abs()).max(half.dot(up.abs())).max(0.01);
        let scale = extent*2.18 / SIDE as f32 / num(a,"zoom").unwrap_or(1.).clamp(0.5,4.) as f32;
        let doc = self.game.scene.doc_id;
        self.mcp.drone = Some((doc,eye,Instant::now()));
        Ok(Step::Wait(Op::Observer(Box::new(Scan {
            doc,own,eye,center,right,up,scale,pixels:Vec::with_capacity(SIDE*SIDE*4),hits:0,
        })),Duration::from_secs(30)))
    }

    pub(crate) fn scan_observer(&self, scan: &mut Scan, ctx:&egui::Context) -> Option<ToolResult> {
        if self.game.is_playing() || self.game.scene.doc_id != scan.doc {
            return Some(ToolResult::error("Edit scene changed. Request a new view."));
        }
        let start = Instant::now();
        let dir = scan.up.cross(scan.right);
        let light = (scan.up*0.7-scan.right*0.45-dir).normalize();
        for i in scan.pixels.len()/4..SIDE*SIDE {
            let x = (i%SIDE) as f32 + 0.5 - SIDE as f32*0.5;
            let y = SIDE as f32*0.5 - (i/SIDE) as f32 - 0.5;
            let origin = scan.eye+(scan.right*x+scan.up*y)*scan.scale;
            let ray = Ray {origin,dir};
            let mut rgb = [37,40,49];
            let mut hit = false;
            self.game.scene.raycast_candidates(origin,dir,scan.eye.distance(scan.center)*2.1,|_,part,max| {
                if part.draw.alpha > 0.02 && scan.own.contains(&part.r) {
                    if let Some((t,n)) = self.ray_part(&ray,part) {
                        if t>0. && t<max {
                            let shade = 0.34+0.66*n.dot(light).max(0.);
                            rgb = part.draw.color.map(|c| (255.*(c*shade).max(0.).powf(1./2.2)) as u8);
                            hit=true;
                            return t;
                        }
                    }
                }
                max
            });
            scan.hits += hit as usize;
            scan.pixels.extend_from_slice(&[rgb[0],rgb[1],rgb[2],255]);
            if i%128==127 && start.elapsed()>=Duration::from_millis(4) {
                ctx.request_repaint();
                return None;
            }
        }
        if scan.hits==0 { return Some(ToolResult::error("No visible geometry. Check target, loading and zoom.")); }
        let mut result=shot_result(SIDE as u32,SIDE as u32,std::mem::take(&mut scan.pixels),None,true);
        let info=json!({"eye":scan.eye.to_array(),"center":scan.center.to_array(),"widthStuds":scan.scale*SIDE as f32,"projection":"isolated orthographic geometry, base colors only; unresolved meshes may appear as boxes"});
        result.content.push(json!({"type":"text","text":info.to_string()}));
        Some(result)
    }
}
