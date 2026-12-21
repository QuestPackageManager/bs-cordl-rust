use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Layouts+InputDeviceFindControlLayoutDelegate")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Layouts", "InputDeviceFindControlLayoutDelegate", feature = "UnityEngine+InputSystem+Layouts+InputDeviceFindControlLayoutDelegate")]
    class InputDeviceFindControlLayoutDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(description: __il::ByRefMut<crate::UnityEngine::InputSystem::Layouts::InputDeviceDescription>, matchedLayout: __il::Gc<__il::Il2CppString>, executeDeviceCommand: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputDeviceExecuteCommandDelegate>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(description: __il::ByRefMut<crate::UnityEngine::InputSystem::Layouts::InputDeviceDescription>, result: __il::Gc<crate::System::IAsyncResult>) -> __il::Gc<__il::Il2CppString>;
            virtual(13) fn Invoke(description: __il::ByRefMut<crate::UnityEngine::InputSystem::Layouts::InputDeviceDescription>, matchedLayout: __il::Gc<__il::Il2CppString>, executeDeviceCommand: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputDeviceExecuteCommandDelegate>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
