use std::{collections::HashMap, io::Cursor};

use azalea_codec::Codec;
use simdnbt::owned::NbtTag;

#[derive(Debug, Clone, Codec, PartialEq)]
pub struct TrimMaterialElement {
    pub asset_name: String,
    pub item_model_index: f32,
    pub override_armor_materials: HashMap<String, String>,
    pub description: Option<String>,
}

fn main() {
    let original = TrimMaterialElement {
        asset_name: "asset name".to_string(),
        item_model_index: 0.0,
        override_armor_materials: HashMap::from_iter(vec![
            ("asdf".into(), "fdsa".into()),
            ("dsfgdgh".into(), "fgjrtiu".into()),
        ]),
        description: Some("description".to_string()),
    };

    let nbt = original.clone().codec_write::<NbtTag>().unwrap();
    let mut buf = Vec::new();
    nbt.write(&mut buf);

    let nbt = simdnbt::owned::read_tag(&mut Cursor::new(&buf[..])).unwrap();
    let rewritten = TrimMaterialElement::codec_read(&nbt).unwrap();

    assert_eq!(original, rewritten);
}
