use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+CanvasGroup")]
cordl_type! {
    #[il2cpp("UnityEngine", "CanvasGroup", feature = "UnityEngine+CanvasGroup")]
    class CanvasGroup: crate::UnityEngine::Behaviour, marker = UnityObject {
        implements {
            crate::UnityEngine::ICanvasRaycastFilter,
        }
        methods {
            inst fn IsRaycastLocationValid(sp: crate::UnityEngine::Vector2, eventCamera: __il::Gc<crate::UnityEngine::Camera>) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_alpha() -> f32;
            static fn get_alpha_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_blocksRaycasts() -> bool;
            static fn get_blocksRaycasts_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_ignoreParentGroups() -> bool;
            static fn get_ignoreParentGroups_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_interactable() -> bool;
            static fn get_interactable_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn set_alpha(value: f32);
            static fn set_alpha_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_blocksRaycasts(value: bool);
            static fn set_blocksRaycasts_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_ignoreParentGroups(value: bool);
            static fn set_ignoreParentGroups_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_interactable(value: bool);
            static fn set_interactable_Injected(_unity_self: crate::System::IntPtr, value: bool);
        }
    }
}
