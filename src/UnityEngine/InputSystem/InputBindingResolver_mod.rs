use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputBindingResolver")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputBindingResolver", feature = "UnityEngine+InputSystem+InputBindingResolver")]
    struct InputBindingResolver {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub totalProcessorCount: i32,
            pub totalCompositeCount: i32,
            pub totalInteractionCount: i32,
            pub maps: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::InputActionMap>>>,
            pub controls: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::InputControl>>>,
            pub memory: crate::UnityEngine::InputSystem::InputActionState_UnmanagedMemory,
            pub interactions: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub processors: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::InputProcessor>>>,
            pub composites: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::InputBindingComposite>>>,
            pub bindingMask: crate::System::Nullable_1<crate::UnityEngine::InputSystem::InputBinding>,
            pub m_IsControlOnlyResolve: bool,
            pub m_Parameters: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::InputSystem::Utilities::NameAndParameters>>,
        }
        methods {
            inst fn AddActionMap(actionMap: __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>);
            static fn ApplyParameters(parameters: crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<crate::UnityEngine::InputSystem::Utilities::NamedValue>, instance: __il::Gc<__il::Il2CppObject>, actionMap: __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>, binding: __il::ByRefMut<crate::UnityEngine::InputSystem::InputBinding>, objectRegistrationName: __il::Gc<__il::Il2CppString>, namesAndParameters: __il::Gc<__il::Il2CppString>);
            static fn AssignCompositePartIndex(composite: __il::Gc<__il::Il2CppObject>, name: __il::Gc<__il::Il2CppString>, currentCompositePartCount: __il::ByRefMut<i32>) -> i32;
            inst fn Dispose();
            static fn InstantiateBindingComposite(binding: __il::ByRefMut<crate::UnityEngine::InputSystem::InputBinding>, actionMap: __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>) -> __il::Gc<crate::UnityEngine::InputSystem::InputBindingComposite>;
            inst fn InstantiateWithParameters<TType>(registrations: crate::UnityEngine::InputSystem::Utilities::TypeTable, namesAndParameters: __il::Gc<__il::Il2CppString>, array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<TType>>>, count: __il::ByRefMut<i32>, actionMap: __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>, binding: __il::ByRefMut<crate::UnityEngine::InputSystem::InputBinding>) -> i32;
            inst fn StartWithPreviousResolve(state: __il::Gc<crate::UnityEngine::InputSystem::InputActionState>, isFullResolve: bool);
            inst fn get_totalActionCount() -> i32;
            inst fn get_totalBindingCount() -> i32;
            inst fn get_totalControlCount() -> i32;
            inst fn get_totalMapCount() -> i32;
        }
    }
}
