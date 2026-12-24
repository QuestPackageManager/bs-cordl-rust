use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IDebugPanelChangeReceiver")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IDebugPanelChangeReceiver", feature = "UnityEngine+UIElements+IDebugPanelChangeReceiver")]
    interface IDebugPanelChangeReceiver, contract = IDebugPanelChangeReceiver_Methods {
        methods {
            virtual(0) fn OnVisualElementChange(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, changeType: crate::UnityEngine::UIElements::VersionChangeType);
        }
    }
}
