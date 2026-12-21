use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+TypeTable")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "TypeTable", feature = "UnityEngine+InputSystem+Utilities+TypeTable")]
    struct TypeTable {
        fields {
            pub table: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::UnityEngine::InputSystem::Utilities::InternedString, __il::Gc<crate::System::Type>>>,
            pub m_Manager: __il::Gc<crate::UnityEngine::InputSystem::InputManager>,
        }
        methods {
            inst fn AddTypeRegistration(name: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>);
            inst fn FindNameForType(_cordl_type: __il::Gc<crate::System::Type>) -> crate::UnityEngine::InputSystem::Utilities::InternedString;
            inst fn Initialize(manager: __il::Gc<crate::UnityEngine::InputSystem::InputManager>);
            inst fn LookupTypeRegistration(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Type>;
            inst fn TryLookupTypeRegistration(internedName: crate::UnityEngine::InputSystem::Utilities::InternedString) -> __il::Gc<crate::System::Type>;
            inst fn get_internedNames() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::InputSystem::Utilities::InternedString>>;
            inst fn get_names() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>;
        }
    }
}
