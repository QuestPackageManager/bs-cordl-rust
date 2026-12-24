use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultipliedColorSO")]
cordl_type! {
    #[il2cpp("", "MultipliedColorSO", feature = "MultipliedColorSO")]
    class MultipliedColorSO: crate::GlobalNamespace::ColorSO, marker = UnityObject {
        fields {
            pub _baseColor: __il::Gc<crate::GlobalNamespace::SimpleColorSO>,
            pub _multiplierColor: crate::UnityEngine::Color,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(5) fn get_color() -> crate::UnityEngine::Color;
        }
    }
}
