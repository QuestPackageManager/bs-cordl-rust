use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+InputActions+RuntimeSettings")]
cordl_type! {
    #[il2cpp("Meta.XR.InputActions", "RuntimeSettings", feature = "Meta+XR+InputActions+RuntimeSettings")]
    class RuntimeSettings: crate::GlobalNamespace::OVRRuntimeAssetsBase, marker = UnityObject {
        fields {
            pub InputActionDefinitions: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Meta::XR::InputActions::UserInputActionSet>>>,
            pub InputActionSets: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Meta::XR::InputActions::InputActionSet>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn get_Instance() -> __il::Gc<crate::Meta::XR::InputActions::RuntimeSettings>;
        }
    }
}
