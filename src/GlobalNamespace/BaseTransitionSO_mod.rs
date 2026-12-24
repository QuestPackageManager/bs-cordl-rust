use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BaseTransitionSO")]
cordl_type! {
    #[il2cpp("", "BaseTransitionSO", feature = "BaseTransitionSO")]
    class BaseTransitionSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _transitionTiming: __il::Gc<crate::GlobalNamespace::TransitionTimingSO>,
        }
        methods {
            inst fn GetTransitionTiming() -> __il::Gc<crate::GlobalNamespace::TransitionTimingSO>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
