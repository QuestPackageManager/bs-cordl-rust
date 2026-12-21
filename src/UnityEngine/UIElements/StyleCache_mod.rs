use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleCache")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleCache", feature = "UnityEngine+UIElements+StyleCache")]
    class StyleCache: __il::Il2CppObject {
        methods {
            static fn ClearStyleCache();
            static fn SetValue_i32_Il2CppArray2(hash: i32, data: __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::ComputedTransitionProperty>>) = "SetValue";
            static fn SetValue_i32_StyleVariableContext1(hash: i32, data: __il::Gc<crate::UnityEngine::UIElements::StyleVariableContext>) = "SetValue";
            static fn SetValue_i64_ByRefMut0(hash: i64, data: __il::ByRefMut<crate::UnityEngine::UIElements::ComputedStyle>) = "SetValue";
            static fn TryGetValue_i32_1(hash: i32, data: __il::ByRefMut<__il::Gc<crate::UnityEngine::UIElements::StyleVariableContext>>) -> bool = "TryGetValue";
            static fn TryGetValue_i32_2(hash: i32, data: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::ComputedTransitionProperty>>>) -> bool = "TryGetValue";
            static fn TryGetValue_i64_0(hash: i64, data: __il::ByRefMut<crate::UnityEngine::UIElements::ComputedStyle>) -> bool = "TryGetValue";
        }
    }
}
