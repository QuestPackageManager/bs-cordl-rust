use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ScreenOverlayPanelPicker")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ScreenOverlayPanelPicker", feature = "UnityEngine+UIElements+ScreenOverlayPanelPicker")]
    class ScreenOverlayPanelPicker: __il::Il2CppObject {
        methods {
            inst fn GetCapturingPanel(pointerId: i32, capturingPanel: __il::ByRefMut<__il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>>) -> bool;
            ctor fn New();
            inst fn TryPick(panel: __il::Gc<crate::UnityEngine::UIElements::BaseRuntimePanel>, pointerId: i32, screenPosition: crate::UnityEngine::Vector2, delta: crate::UnityEngine::Vector2, targetDisplay: crate::System::Nullable_1<i32>, captured: __il::ByRefMut<bool>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
