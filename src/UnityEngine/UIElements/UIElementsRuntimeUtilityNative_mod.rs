use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIElementsRuntimeUtilityNative")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UIElementsRuntimeUtilityNative", feature = "UnityEngine+UIElements+UIElementsRuntimeUtilityNative")]
    class UIElementsRuntimeUtilityNative: __il::Il2CppObject {
        methods {
            static fn RegisterRenderingCallbacks();
            static fn RenderOffscreenPanels();
            static fn RepaintPanels(onlyOffscreen: bool);
            static fn SetRenderingCallbacks(repaintPanels: __il::Gc<crate::System::Action_1<bool>>, renderOffscreenPanels: __il::Gc<crate::System::Action>);
            static fn SetUpdateCallback(callback: __il::Gc<crate::System::Action>);
            static fn UnregisterRenderingCallbacks();
            static fn UnsetRenderingCallbacks();
            static fn UpdatePanels();
            static fn VisualElementCreation();
        }
    }
}
