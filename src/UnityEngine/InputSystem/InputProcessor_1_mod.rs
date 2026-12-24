use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputProcessor_1")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputProcessor`1", feature = "UnityEngine+InputSystem+InputProcessor_1")]
    class InputProcessor_1<TValue>: crate::UnityEngine::InputSystem::InputProcessor, contract = InputProcessor_1_Methods {
        methods {
            ctor fn New();
            virtual(4) fn ProcessAsObject(value: __il::Gc<__il::Il2CppObject>, control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> __il::Gc<__il::Il2CppObject>;
            virtual(5) fn Process_Il2CppObject_i32_InputControl1(buffer: __il::Gc<__il::Il2CppObject>, bufferSize: i32, control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) = "Process";
            abstract(7) fn Process_TValue_InputControl0(value: TValue, control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> TValue = "Process";
            inst fn _ctor() = ".ctor";
        }
    }
}
