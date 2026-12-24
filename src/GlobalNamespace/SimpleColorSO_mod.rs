use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SimpleColorSO")]
cordl_type! {
    #[il2cpp("", "SimpleColorSO", feature = "SimpleColorSO")]
    class SimpleColorSO: crate::GlobalNamespace::ColorSO, marker = UnityObject {
        fields {
            pub _color: crate::UnityEngine::Color,
        }
        methods {
            ctor fn New();
            inst fn SetColor(c: crate::UnityEngine::Color);
            inst fn _ctor() = ".ctor";
            virtual(5) fn get_color() -> crate::UnityEngine::Color;
        }
    }
}
