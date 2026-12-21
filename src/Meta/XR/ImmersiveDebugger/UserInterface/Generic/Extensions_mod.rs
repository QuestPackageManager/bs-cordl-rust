use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+Generic+Extensions")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface.Generic", "Extensions", feature = "Meta+XR+ImmersiveDebugger+UserInterface+Generic+Extensions")]
    class Extensions: __il::Il2CppObject {
        methods {
            static fn SetSizeOptimized(rectTransform: __il::Gc<crate::UnityEngine::RectTransform>, offsetMin: crate::UnityEngine::Vector2, offsetMax: crate::UnityEngine::Vector2, fixedDimensions: crate::UnityEngine::Vector2, setAnchoredPosition: bool);
        }
    }
}
