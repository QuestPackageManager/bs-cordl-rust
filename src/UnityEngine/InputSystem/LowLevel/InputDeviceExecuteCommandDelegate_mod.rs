use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+InputDeviceExecuteCommandDelegate")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "InputDeviceExecuteCommandDelegate", feature = "UnityEngine+InputSystem+LowLevel+InputDeviceExecuteCommandDelegate")]
    class InputDeviceExecuteCommandDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(command: __il::ByRefMut<crate::UnityEngine::InputSystem::LowLevel::InputDeviceCommand>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(command: __il::ByRefMut<crate::UnityEngine::InputSystem::LowLevel::InputDeviceCommand>, result: __il::Gc<crate::System::IAsyncResult>) -> i64;
            virtual(13) fn Invoke(command: __il::ByRefMut<crate::UnityEngine::InputSystem::LowLevel::InputDeviceCommand>) -> i64;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
