use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+SpriteGlyph")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "SpriteGlyph", feature = "UnityEngine+TextCore+Text+SpriteGlyph")]
    class SpriteGlyph: crate::UnityEngine::TextCore::Glyph {
        fields {
            pub sprite: __il::Gc<crate::UnityEngine::Sprite>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
