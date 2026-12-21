use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+FaceInfo_Legacy")]
cordl_type! {
    #[il2cpp("TMPro", "FaceInfo_Legacy", feature = "TMPro+FaceInfo_Legacy")]
    class FaceInfo_Legacy: __il::Il2CppObject {
        fields {
            pub Name: __il::Gc<__il::Il2CppString>,
            pub PointSize: f32,
            pub Scale: f32,
            pub CharacterCount: i32,
            pub LineHeight: f32,
            pub Baseline: f32,
            pub Ascender: f32,
            pub CapHeight: f32,
            pub Descender: f32,
            pub CenterLine: f32,
            pub SuperscriptOffset: f32,
            pub SubscriptOffset: f32,
            pub SubSize: f32,
            pub Underline: f32,
            pub UnderlineThickness: f32,
            pub strikethrough: f32,
            pub strikethroughThickness: f32,
            pub TabWidth: f32,
            pub Padding: f32,
            pub AtlasWidth: f32,
            pub AtlasHeight: f32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
