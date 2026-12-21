use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+CurvedCanvasSettingsHelper")]
cordl_type! {
    #[il2cpp("HMUI", "CurvedCanvasSettingsHelper", feature = "HMUI+CurvedCanvasSettingsHelper")]
    class CurvedCanvasSettingsHelper: __il::Il2CppObject {
        fields {
            pub _cachedCanvas: __il::Gc<crate::UnityEngine::Canvas>,
            pub _cachedCanvasIsRootCanvas: bool,
            pub _curvedCanvasSettings: __il::Gc<crate::HMUI::CurvedCanvasSettings>,
            pub _hasCachedData: bool,
        }
        methods {
            inst fn GetCurvedCanvasSettings(canvas: __il::Gc<crate::UnityEngine::Canvas>) -> __il::Gc<crate::HMUI::CurvedCanvasSettings>;
            static fn GetCurvedCanvasSettingsForCanvas(canvas: __il::Gc<crate::UnityEngine::Canvas>) -> __il::Gc<crate::HMUI::CurvedCanvasSettings>;
            ctor fn New();
            inst fn Reset();
            inst fn _ctor() = ".ctor";
        }
    }
}
