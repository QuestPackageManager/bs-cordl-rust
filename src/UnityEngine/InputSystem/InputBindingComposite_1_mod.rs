use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputBindingComposite_1")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputBindingComposite`1", feature = "UnityEngine+InputSystem+InputBindingComposite_1")]
    class InputBindingComposite_1<TValue>: crate::UnityEngine::InputSystem::InputBindingComposite, contract = InputBindingComposite_1_Methods {
        methods {
            ctor fn New();
            virtual(7) fn ReadValueAsObject(context: __il::ByRefMut<crate::UnityEngine::InputSystem::InputBindingCompositeContext>) -> __il::Gc<__il::Il2CppObject>;
            abstract(10) fn ReadValue_ByRefMut0(context: __il::ByRefMut<crate::UnityEngine::InputSystem::InputBindingCompositeContext>) -> TValue = "ReadValue";
            virtual(6) fn ReadValue_Il2CppObject_i32_1(context: __il::ByRefMut<crate::UnityEngine::InputSystem::InputBindingCompositeContext>, buffer: __il::Gc<__il::Il2CppObject>, bufferSize: i32) = "ReadValue";
            inst fn _ctor() = ".ctor";
            virtual(5) fn get_valueSizeInBytes() -> i32;
            virtual(4) fn get_valueType() -> __il::Gc<crate::System::Type>;
        }
    }
}
