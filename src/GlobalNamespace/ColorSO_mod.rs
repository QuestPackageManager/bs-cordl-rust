use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ColorSO")]
cordl_type! {
    #[il2cpp("", "ColorSO", feature = "ColorSO")]
    class ColorSO: crate::GlobalNamespace::PersistentScriptableObject, contract = ColorSO_Methods, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            abstract(5) fn get_color() -> crate::UnityEngine::Color;
            static fn op_Implicit(c: __il::Gc<crate::GlobalNamespace::ColorSO>) -> crate::UnityEngine::Color;
        }
    }
}
