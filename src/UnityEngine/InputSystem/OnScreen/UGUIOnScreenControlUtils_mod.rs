use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+OnScreen+UGUIOnScreenControlUtils")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.OnScreen", "UGUIOnScreenControlUtils", feature = "UnityEngine+InputSystem+OnScreen+UGUIOnScreenControlUtils")]
    class UGUIOnScreenControlUtils: __il::Il2CppObject {
        methods {
            static fn GetCanvasRectTransform(transform: __il::Gc<crate::UnityEngine::Transform>) -> __il::Gc<crate::UnityEngine::RectTransform>;
        }
    }
}
