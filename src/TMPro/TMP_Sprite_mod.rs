use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_Sprite")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_Sprite", feature = "TMPro+TMP_Sprite")]
    class TMP_Sprite: crate::TMPro::TMP_TextElement_Legacy {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub hashCode: i32,
            pub unicode: i32,
            pub pivot: crate::UnityEngine::Vector2,
            pub sprite: __il::Gc<crate::UnityEngine::Sprite>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
