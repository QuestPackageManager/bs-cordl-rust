use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+UI+BaseInputOverride")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.UI", "BaseInputOverride", feature = "UnityEngine+InputSystem+UI+BaseInputOverride")]
    class BaseInputOverride: crate::UnityEngine::EventSystems::BaseInput, marker = UnityObject {
        fields {
            pub _compositionString_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(17) fn get_compositionString() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
