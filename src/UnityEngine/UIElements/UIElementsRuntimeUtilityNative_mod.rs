use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIElementsRuntimeUtilityNative")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UIElementsRuntimeUtilityNative", feature = "UnityEngine+UIElements+UIElementsRuntimeUtilityNative")]
    class UIElementsRuntimeUtilityNative: __il::Il2CppObject {
        methods {
            static fn RegisterPlayerloopCallback();
            static fn RenderOffscreenPanels();
            static fn RepaintPanels(onlyOffscreen: bool);
            static fn UnregisterPlayerloopCallback();
            static fn UpdatePanels();
            static fn VisualElementCreation();
        }
    }
}
