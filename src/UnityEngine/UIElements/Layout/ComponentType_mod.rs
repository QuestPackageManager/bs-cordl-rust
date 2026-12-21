use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+ComponentType")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "ComponentType", feature = "UnityEngine+UIElements+Layout+ComponentType")]
    struct ComponentType {
        fields {
            pub Size: i32,
        }
        methods {
            static fn Create<T>() -> crate::UnityEngine::UIElements::Layout::ComponentType;
        }
    }
}
