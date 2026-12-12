use std::{collections::HashMap, hint::black_box, io::Cursor};

use azalea_codec::Codec;
use simdnbt::{ToNbtTag, owned::NbtTag};

#[derive(Codec, Debug, Clone, PartialEq)]
pub struct Item {
    pub id: i16,
    #[codec(rename = "Damage")]
    pub damage: i16,
    #[codec(rename = "Count")]
    pub count: i8,

    pub tag: ItemTag,
}

#[derive(Codec, Debug, Clone, PartialEq)]
#[codec(allow_unknown_keys)]
pub struct ItemTag {
    #[codec(optional, rename = "SkullOwner")]
    pub skull_owner: Option<SkullOwner>,
    #[codec(rename = "ExtraAttributes")]
    pub extra_attributes: ExtraAttributes,
    pub display: ItemDisplay,
}

#[derive(Codec, Debug, Clone, PartialEq)]
#[codec(allow_unknown_keys)]
pub struct ExtraAttributes {
    #[codec(optional)]
    pub id: Option<String>,
    #[codec(optional)]
    pub modifier: Option<String>,

    #[codec(optional)]
    pub ench: Option<simdnbt::owned::NbtCompound>,
    #[codec(optional)]
    pub enchantments: Option<HashMap<String, i32>>,
    #[codec(optional)]
    pub timestamp: Option<String>,
}

#[derive(Codec, Debug, Clone, PartialEq)]
#[codec(allow_unknown_keys)]
pub struct SkullOwner {
    #[codec(rename = "Properties")]
    pub properties: Properties,
}

#[derive(Codec, Debug, Clone, PartialEq)]
pub struct Properties {
    pub textures: Vec<Texture>,
}

#[derive(Codec, Debug, Clone, PartialEq)]
pub struct Texture {
    #[codec(rename = "Value")]
    pub value: String,
}

#[derive(Codec, Debug, Clone, PartialEq)]
#[codec(allow_unknown_keys)]
pub struct ItemDisplay {
    #[codec(rename = "Name")]
    pub name: String,
    #[codec(rename = "Lore")]
    pub lore: Vec<String>,
    #[codec(optional)]
    pub color: Option<i32>,
}

#[derive(Codec, Debug, Clone, PartialEq)]
pub struct Base {
    #[codec(rename = "i")]
    pub items: Vec<Option<Item>>,
}

fn main() {
    let input = black_box(include_bytes!("../tests/hypixel.nbt"));

    let nbt = simdnbt::owned::read(&mut Cursor::new(input));
    let nbt = black_box(nbt.unwrap().unwrap()).as_compound().to_nbt_tag();

    println!("nbt: {nbt:?}");

    let data = Base::codec_read(&nbt).unwrap();

    // roundtrip
    let mut new_nbt_bytes = Vec::new();
    data.clone()
        .codec_write::<NbtTag>()
        .unwrap()
        .write(&mut new_nbt_bytes);
    let new_nbt = simdnbt::owned::read_tag(&mut Cursor::new(&new_nbt_bytes[..])).unwrap();
    let new_data = Base::codec_read(&new_nbt).unwrap();
    assert_eq!(data, new_data);

    // println!("data: {:?}", data.items);
}
