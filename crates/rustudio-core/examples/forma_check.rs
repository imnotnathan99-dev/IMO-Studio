use rustudio_core::{doc::Document,assets,mesh};
fn main(){
 for path in std::env::args().skip(1){
 let data=std::fs::read(&path).unwrap();
 let dom=Document::decode(&data).unwrap();
 for inst in dom.descendants(){
 println!("{} {} {:?}",inst.class,inst.name,inst.properties);
 if inst.class=="MeshPart" {
 let uri=rustudio_core::doc::content_string(inst.properties.get(&"MeshId".into()).cloned().or_else(||inst.properties.get(&"MeshContent".into()).cloned())).unwrap();
 let bytes=assets::generated(&uri).expect("mesh not restored");
 let parsed=mesh::parse(&bytes).unwrap();
 println!("Restored {} vertices", parsed.positions.len());
 }
 assert!(inst.class!="BinaryStringValue");
 }
 }
}
