use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoAlphaColorSO")]
cordl_type! {
    #[il2cpp("", "NoAlphaColorSO", feature = "NoAlphaColorSO")]
    class NoAlphaColorSO: crate::GlobalNamespace::ColorSO, marker = UnityObject {
        fields {
            pub _color: crate::UnityEngine::Color,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(5) fn get_color() -> crate::UnityEngine::Color;
        }
    }
}
