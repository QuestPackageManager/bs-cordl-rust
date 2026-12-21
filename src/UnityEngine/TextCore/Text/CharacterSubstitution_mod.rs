use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+CharacterSubstitution")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "CharacterSubstitution", feature = "UnityEngine+TextCore+Text+CharacterSubstitution")]
    struct CharacterSubstitution {
        fields {
            pub index: i32,
            pub unicode: u32,
        }
        methods {
            inst fn _ctor(index: i32, unicode: u32) = ".ctor";
        }
    }
}
