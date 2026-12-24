use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputBindingComposite")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputBindingComposite", feature = "UnityEngine+InputSystem+InputBindingComposite")]
    class InputBindingComposite: __il::Il2CppObject, contract = InputBindingComposite_Methods {
        methods {
            inst fn CallFinishSetup(context: __il::ByRefMut<crate::UnityEngine::InputSystem::InputBindingCompositeContext>);
            virtual(8) fn EvaluateMagnitude(context: __il::ByRefMut<crate::UnityEngine::InputSystem::InputBindingCompositeContext>) -> f32;
            virtual(9) fn FinishSetup(context: __il::ByRefMut<crate::UnityEngine::InputSystem::InputBindingCompositeContext>);
            static fn GetDisplayFormatString(composite: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetExpectedControlLayoutName(composite: __il::Gc<__il::Il2CppString>, part: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetPartNames(composite: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>;
            static fn GetValueType(composite: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Type>;
            ctor fn New();
            abstract(6) fn ReadValue(context: __il::ByRefMut<crate::UnityEngine::InputSystem::InputBindingCompositeContext>, buffer: __il::Gc<__il::Il2CppObject>, bufferSize: i32);
            abstract(7) fn ReadValueAsObject(context: __il::ByRefMut<crate::UnityEngine::InputSystem::InputBindingCompositeContext>) -> __il::Gc<__il::Il2CppObject>;
            inst fn _ctor() = ".ctor";
            abstract(5) fn get_valueSizeInBytes() -> i32;
            abstract(4) fn get_valueType() -> __il::Gc<crate::System::Type>;
        }
    }
}
