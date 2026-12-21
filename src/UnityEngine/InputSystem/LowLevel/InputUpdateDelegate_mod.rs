use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+InputUpdateDelegate")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "InputUpdateDelegate", feature = "UnityEngine+InputSystem+LowLevel+InputUpdateDelegate")]
    class InputUpdateDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(updateType: crate::UnityEngine::InputSystem::LowLevel::InputUpdateType, eventBuffer: __il::ByRefMut<crate::UnityEngine::InputSystem::LowLevel::InputEventBuffer>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(eventBuffer: __il::ByRefMut<crate::UnityEngine::InputSystem::LowLevel::InputEventBuffer>, result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(updateType: crate::UnityEngine::InputSystem::LowLevel::InputUpdateType, eventBuffer: __il::ByRefMut<crate::UnityEngine::InputSystem::LowLevel::InputEventBuffer>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
