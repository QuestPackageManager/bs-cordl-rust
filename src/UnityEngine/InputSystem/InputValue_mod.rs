use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputValue")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputValue", feature = "UnityEngine+InputSystem+InputValue")]
    class InputValue: __il::Il2CppObject {
        fields {
            pub m_Context: crate::System::Nullable_1<crate::UnityEngine::InputSystem::InputAction_CallbackContext>,
        }
        methods {
            inst fn Get_0() -> __il::Gc<__il::Il2CppObject> = "Get";
            inst fn Get_1<TValue>() -> TValue = "Get";
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_isPressed() -> bool;
        }
    }
}
