use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+ScreenModeSO")]
cordl_type! {
    #[il2cpp("HMUI", "ScreenModeSO", feature = "HMUI+ScreenModeSO")]
    class ScreenModeSO: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub _data: __il::Gc<crate::HMUI::ScreenModeData>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_data() -> __il::Gc<crate::HMUI::ScreenModeData>;
        }
    }
}
