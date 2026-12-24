use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+InputActions+InputActionSet")]
cordl_type! {
    #[il2cpp("Meta.XR.InputActions", "InputActionSet", feature = "Meta+XR+InputActions+InputActionSet")]
    class InputActionSet: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub InteractionProfile: __il::Gc<__il::Il2CppString>,
            pub InputActionDefinitions: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Meta::XR::InputActions::InputActionDefinition>>>,
        }
        methods {
            ctor fn New();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
        }
    }
}
