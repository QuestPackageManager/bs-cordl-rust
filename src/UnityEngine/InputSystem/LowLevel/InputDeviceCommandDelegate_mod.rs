use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+InputDeviceCommandDelegate")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "InputDeviceCommandDelegate", feature = "UnityEngine+InputSystem+LowLevel+InputDeviceCommandDelegate")]
    class InputDeviceCommandDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, command: __il::Gc<__il::Il2CppObject>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::System::Nullable_1<i64>;
            virtual(13) fn Invoke(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, command: __il::Gc<__il::Il2CppObject>) -> crate::System::Nullable_1<i64>;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
