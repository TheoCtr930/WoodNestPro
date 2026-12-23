wit_bindgen::generate!({ path: "wit", world: "command-plugin" });
use craft::plugin::types::{FieldFailure, PluginError};
use exports::craft::plugin::entry::Guest;
use serde::Deserialize;
use serde_json::{json, Value};

struct Plugin;

#[derive(Clone, Deserialize)]
struct Part { ref_id: String, length: f64, width: f64, #[serde(default="one")] qty: usize, #[serde(default)] grain: bool }
fn one()->usize{1}
#[derive(Clone, serde::Serialize)]
struct Placement { reference:String, panel:usize, x:f64, y:f64, length:f64, width:f64, rotated:bool }
#[derive(Clone, Copy)]
struct Rect{x:f64,y:f64,w:f64,h:f64}
fn bad(field:&str, reason:impl ToString)->PluginError{
    PluginError::InvalidInput(FieldFailure{field:field.into(),reason:reason.to_string()})
}
fn optimize(parts:Vec<Part>, sw:f64, sh:f64, margin:f64, kerf:f64, rotate:bool, respect_grain:bool)->Result<Value,PluginError>{
    if sw<=0.0||sh<=0.0||margin<0.0||kerf<0.0||2.0*margin>=sw||2.0*margin>=sh {
        return Err(bad("panel_width","Dimensions panneau, marge ou trait de scie invalides"));
    }
    let mut items:Vec<(String,f64,f64,bool)>=Vec::new();
    for p in parts {
        if !p.length.is_finite()||!p.width.is_finite()||p.length<=0.0||p.width<=0.0||p.qty==0||p.qty>10000 {
            return Err(bad("pieces_csv",format!("Dimensions ou quantité invalides pour {}",p.ref_id)));
        }
        for _ in 0..p.qty { items.push((p.ref_id.clone(),p.length,p.width,p.grain)); }
    }
    if items.is_empty(){return Err(bad("pieces_csv","Aucune pièce fournie"));}
    items.sort_by(|a,b|(b.1*b.2).total_cmp(&(a.1*a.2)));
    let usable=Rect{x:margin,y:margin,w:sw-2.0*margin,h:sh-2.0*margin};
    let mut free:Vec<Vec<Rect>>=Vec::new();
    let mut placed:Vec<Placement>=Vec::new();
    for (reference,l,w,grain) in items {
        let mut best:Option<(f64,usize,usize,bool,f64,f64)>=None;
        for (pi,rects) in free.iter().enumerate(){
            for (ri,r) in rects.iter().enumerate(){
                for rot in [false,true] {
                    if rot && (!rotate || (respect_grain && grain)){continue;}
                    let (pw,ph)=if rot{(w,l)}else{(l,w)};
                    if pw>r.w+1e-8||ph>r.h+1e-8{continue;}
                    let score=(r.w-pw).min(r.h-ph)*1e6+(r.w-pw).max(r.h-ph);
                    if best.map(|b|score<b.0).unwrap_or(true){best=Some((score,pi,ri,rot,pw,ph));}
                }
            }
        }
        let (pi,ri,rot,pw,ph)=if let Some((_,pi,ri,rot,pw,ph))=best{(pi,ri,rot,pw,ph)}else{
            let pi=free.len(); free.push(vec![usable]);
            let mut choice=None;
            for rot in [false,true] {
                if rot && (!rotate || (respect_grain && grain)){continue;}
                let (pw,ph)=if rot{(w,l)}else{(l,w)};
                if pw<=usable.w&&ph<=usable.h{choice=Some((rot,pw,ph));break;}
            }
            let Some((rot,pw,ph))=choice else{return Err(bad("pieces_csv",format!("La pièce {reference} ({l} × {w} mm) ne tient pas dans le panneau utile")));};
            (pi,0,rot,pw,ph)
        };
        let r=free[pi].remove(ri);
        placed.push(Placement{reference,panel:pi+1,x:r.x,y:r.y,length:pw,width:ph,rotated:rot});
        let right=Rect{x:r.x+pw+kerf,y:r.y,w:r.w-pw-kerf,h:r.h};
        let top=Rect{x:r.x,y:r.y+ph+kerf,w:pw,h:r.h-ph-kerf};
        if right.w>0.01&&right.h>0.01{free[pi].push(right);}
        if top.w>0.01&&top.h>0.01{free[pi].push(top);}
    }
    let area:f64=placed.iter().map(|p|p.length*p.width).sum();
    let gross=sw*sh*free.len() as f64;
    Ok(json!({"algorithm":"guillotine-best-short-side-fit","panel_mm":[sw,sh],"margin_mm":margin,"kerf_mm":kerf,
      "panel_count":free.len(),"piece_count":placed.len(),"placed_area_mm2":area,
      "gross_area_mm2":gross,"yield_percent":if gross>0.0{area/gross*100.0}else{0.0},
      "placements":placed,"remaining_rectangles":free.iter().map(|v|v.iter().map(|r|json!({"x":r.x,"y":r.y,"width":r.w,"height":r.h})).collect::<Vec<_>>()).collect::<Vec<_>>()}))
}
impl Guest for Plugin {
 fn execute(entry:String, params:String)->Result<String,PluginError>{
  let p:Value=serde_json::from_str(&params).map_err(|e|bad("params",e))?;
  if entry!="optimiser_debit"{return Err(bad("entry","Entrée inconnue"));}
  let csv=p["pieces_csv"].as_str().ok_or_else(||bad("pieces_csv","CSV requis"))?;
  let mut lines=csv.lines();
  let header=lines.next().unwrap_or("").split(',').map(str::trim).collect::<Vec<_>>();
  let idx=|name:&str|header.iter().position(|h|*h==name);
  let (Some(ir),Some(il),Some(iw))=(idx("ref"),idx("length"),idx("width")) else{return Err(bad("pieces_csv","En-têtes requis: ref,length,width,qty,grain"));};
  let mut parts=Vec::new();
  for (n,line) in lines.enumerate(){
   if line.trim().is_empty(){continue;}
   let c=line.split(',').map(str::trim).collect::<Vec<_>>();
   let get=|i:usize|c.get(i).copied().unwrap_or("");
   let parse=|i:usize|get(i).parse::<f64>().map_err(|e|bad("pieces_csv",format!("Ligne {}: {}",n+2,e)));
   let length=parse(il)?;let width=parse(iw)?;
   let qty=idx("qty").map(|i|get(i).parse::<usize>().unwrap_or(1)).unwrap_or(1);
   let grain=idx("grain").map(|i|matches!(get(i).to_lowercase().as_str(),"true"|"1"|"oui"|"yes")).unwrap_or(false);
   parts.push(Part{ref_id:get(ir).to_string(),length,width,qty,grain});
  }
  let result=optimize(parts,p["panel_width"].as_f64().unwrap_or(2440.0),p["panel_height"].as_f64().unwrap_or(1220.0),
    p["margin"].as_f64().unwrap_or(10.0),p["kerf"].as_f64().unwrap_or(3.2),
    p["allow_rotate"].as_bool().unwrap_or(true),p["respect_grain"].as_bool().unwrap_or(true))?;
  Ok(result.to_string())
 }
}
export!(Plugin);
