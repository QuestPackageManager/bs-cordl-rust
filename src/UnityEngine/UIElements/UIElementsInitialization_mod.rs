use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIElementsInitialization")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UIElementsInitialization", feature = "UnityEngine+UIElements+UIElementsInitialization")]
    class UIElementsInitialization: __il::Il2CppObject {
        methods {
            static fn InitializeUIElementsManaged();
            static fn RegisterBuiltInPropertyBags();
            static fn RegisterConverters();
        }
    }
}
