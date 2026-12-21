use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleSheets+StyleSheetColor")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.StyleSheets", "StyleSheetColor", feature = "UnityEngine+UIElements+StyleSheets+StyleSheetColor")]
    class StyleSheetColor: __il::Il2CppObject {
        methods {
            static fn HexToColor32(color: u32) -> crate::UnityEngine::Color32;
            static fn TryGetColor(name: __il::Gc<__il::Il2CppString>, color: __il::ByRefMut<crate::UnityEngine::Color>) -> bool;
        }
    }
}
