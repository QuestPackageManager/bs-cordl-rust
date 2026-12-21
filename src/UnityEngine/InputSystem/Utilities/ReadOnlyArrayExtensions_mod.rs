use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+ReadOnlyArrayExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "ReadOnlyArrayExtensions", feature = "UnityEngine+InputSystem+Utilities+ReadOnlyArrayExtensions")]
    class ReadOnlyArrayExtensions: __il::Il2CppObject {
        methods {
            static fn Contains<TValue>(array: crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<TValue>, value: TValue) -> bool;
            static fn ContainsReference<TValue>(array: crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<TValue>, value: TValue) -> bool;
            static fn HaveEqualReferences<TValue>(array1: crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<TValue>, array2: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<TValue>>, count: i32) -> bool;
            static fn IndexOfReference<TValue>(array: crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<TValue>, value: TValue) -> i32;
        }
    }
}
