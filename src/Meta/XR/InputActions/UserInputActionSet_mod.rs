use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+InputActions+UserInputActionSet")]
cordl_type! {
    #[il2cpp("Meta.XR.InputActions", "UserInputActionSet", feature = "Meta+XR+InputActions+UserInputActionSet")]
    class UserInputActionSet: __il::Il2CppObject {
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
