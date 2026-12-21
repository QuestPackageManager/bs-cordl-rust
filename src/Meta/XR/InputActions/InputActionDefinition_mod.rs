use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+InputActions+InputActionDefinition")]
cordl_type! {
    #[il2cpp("Meta.XR.InputActions", "InputActionDefinition", feature = "Meta+XR+InputActions+InputActionDefinition")]
    class InputActionDefinition: __il::Il2CppObject {
        fields {
            pub ActionName: __il::Gc<__il::Il2CppString>,
            pub Type: crate::GlobalNamespace::OVRPlugin_ActionTypes,
            pub Paths: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
