use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+NameAndParameters")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "NameAndParameters", feature = "UnityEngine+InputSystem+Utilities+NameAndParameters")]
    struct NameAndParameters {
        fields {
            pub _name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _parameters_k__BackingField: crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<crate::UnityEngine::InputSystem::Utilities::NamedValue>,
        }
        methods {
            static fn Create(name: __il::Gc<__il::Il2CppString>, parameters: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::InputSystem::Utilities::NamedValue>>) -> crate::UnityEngine::InputSystem::Utilities::NameAndParameters;
            static fn Parse(text: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::Utilities::NameAndParameters;
            static fn ParseMultiple_ByRefMut1(text: __il::Gc<__il::Il2CppString>, list: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::InputSystem::Utilities::NameAndParameters>>>) -> bool = "ParseMultiple";
            static fn ParseMultiple_Il2CppString0(text: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::InputSystem::Utilities::NameAndParameters>> = "ParseMultiple";
            static fn ParseName(text: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn ParseNameAndParameters(text: __il::Gc<__il::Il2CppString>, index: __il::ByRefMut<i32>, nameOnly: bool) -> crate::UnityEngine::InputSystem::Utilities::NameAndParameters;
            static fn ToSerializableString(list: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::InputSystem::Utilities::NameAndParameters>>) -> __il::Gc<__il::Il2CppString>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_parameters() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<crate::UnityEngine::InputSystem::Utilities::NamedValue>;
            inst fn set_name(value: __il::Gc<__il::Il2CppString>);
            inst fn set_parameters(value: crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<crate::UnityEngine::InputSystem::Utilities::NamedValue>);
        }
    }
}
