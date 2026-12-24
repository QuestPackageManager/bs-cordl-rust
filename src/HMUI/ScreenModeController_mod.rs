use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+ScreenModeController")]
cordl_type! {
    #[il2cpp("HMUI", "ScreenModeController", feature = "HMUI+ScreenModeController")]
    class ScreenModeController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _curvedCanvases: __il::Gc<__il::Il2CppArray<__il::Gc<crate::HMUI::CurvedCanvasSettings>>>,
            pub _vrPlatformHelper: __il::Gc<crate::GlobalNamespace::IVRPlatformHelper>,
            pub _defaultModeData: __il::Gc<crate::HMUI::ScreenModeData>,
            pub _transform: __il::Gc<crate::UnityEngine::Transform>,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn SetDefaultMode();
            inst fn SetMode(screenModeData: __il::Gc<crate::HMUI::ScreenModeData>);
            inst fn _ctor() = ".ctor";
        }
    }
}
