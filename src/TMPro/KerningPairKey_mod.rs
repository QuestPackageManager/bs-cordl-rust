use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+KerningPairKey")]
cordl_type! {
    #[il2cpp("TMPro", "KerningPairKey", feature = "TMPro+KerningPairKey")]
    struct KerningPairKey {
        fields {
            pub ascii_Left: u32,
            pub ascii_Right: u32,
            pub key: u32,
        }
        methods {
            inst fn _ctor(ascii_left: u32, ascii_right: u32) = ".ctor";
        }
    }
}
