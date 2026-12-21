use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Internal+InputUnsafeUtility")]
cordl_type! {
    #[il2cpp("UnityEngine.Internal", "InputUnsafeUtility", feature = "UnityEngine+Internal+InputUnsafeUtility")]
    class InputUnsafeUtility: __il::Il2CppObject {
        methods {
            static fn GetAxis(axisName: __il::Gc<__il::Il2CppString>) -> f32;
            static fn GetAxisRaw(axisName: __il::Gc<__il::Il2CppString>) -> f32;
            static fn GetAxisRaw_Injected(axisName: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> f32;
            static fn GetAxisRaw__Unmanaged(axisName: __il::Gc<__il::Il2CppObject>, axisNameLen: i32) -> f32;
            static fn GetAxis_Injected(axisName: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> f32;
            static fn GetAxis__Unmanaged(axisName: __il::Gc<__il::Il2CppObject>, axisNameLen: i32) -> f32;
            static fn GetButton(buttonName: __il::Gc<__il::Il2CppString>) -> bool;
            static fn GetButtonDown(buttonName: __il::Gc<__il::Il2CppString>) -> bool;
            static fn GetButtonDown_Injected(buttonName: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> bool;
            static fn GetButtonDown__Unmanaged(buttonName: __il::Gc<__il::Il2CppObject>, buttonNameLen: i32) -> u8;
            static fn GetButtonUp__Unmanaged(buttonName: __il::Gc<__il::Il2CppObject>, buttonNameLen: i32) -> bool;
            static fn GetButton_Injected(buttonName: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> bool;
            static fn GetButton__Unmanaged(buttonName: __il::Gc<__il::Il2CppObject>, buttonNameLen: i32) -> bool;
            static fn GetKeyDownString__Unmanaged(name: __il::Gc<__il::Il2CppObject>, nameLen: i32) -> bool;
            static fn GetKeyString__Unmanaged(name: __il::Gc<__il::Il2CppObject>, nameLen: i32) -> bool;
            static fn GetKeyUpString__Unmanaged(name: __il::Gc<__il::Il2CppObject>, nameLen: i32) -> bool;
        }
    }
}
