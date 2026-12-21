use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+Utils")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface", "Utils", feature = "Meta+XR+ImmersiveDebugger+UserInterface+Utils")]
    class Utils: __il::Il2CppObject {
        consts {
            CursorSortOrder: i32 = 31000i32;
            DropDownMenuSortOrder: i32 = 5i32;
            MaxLetterCountForMethod: i32 = 64i32;
            MaxLetterCountForTitle: i32 = 22i32;
        }
        methods {
            static fn ClampText(text: __il::Gc<__il::Il2CppString>, limit: i32) -> __il::Gc<__il::Il2CppString>;
            static fn LerpPosition(current: crate::UnityEngine::Vector3, target: crate::UnityEngine::Vector3, lerpSpeed: f32) -> crate::UnityEngine::Vector3;
            static fn ToDisplayText(input: __il::Gc<__il::Il2CppString>, characterLimit: i32) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
