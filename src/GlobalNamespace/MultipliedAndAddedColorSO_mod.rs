use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultipliedAndAddedColorSO")]
cordl_type! {
    #[il2cpp("", "MultipliedAndAddedColorSO", feature = "MultipliedAndAddedColorSO")]
    class MultipliedAndAddedColorSO: crate::GlobalNamespace::ColorSO, marker = UnityObject {
        fields {
            pub _baseColor: __il::Gc<crate::GlobalNamespace::SimpleColorSO>,
            pub _multiplierColor: crate::UnityEngine::Color,
            pub _addColor: crate::UnityEngine::Color,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(5) fn get_color() -> crate::UnityEngine::Color;
        }
    }
}
