use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+InputArrayExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "InputArrayExtensions", feature = "UnityEngine+InputSystem+Utilities+InputArrayExtensions")]
    class InputArrayExtensions: __il::Il2CppObject {
        methods {
            static fn Contains<TValue>(array: crate::UnityEngine::InputSystem::Utilities::InlinedArray_1<TValue>, value: TValue) -> bool;
            static fn ContainsReference<TValue>(array: crate::UnityEngine::InputSystem::Utilities::InlinedArray_1<TValue>, value: TValue) -> bool;
            static fn IndexOfReference<TValue>(array: crate::UnityEngine::InputSystem::Utilities::InlinedArray_1<TValue>, value: TValue) -> i32;
        }
    }
}
