use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TransitionTimingSO")]
cordl_type! {
    #[il2cpp("", "TransitionTimingSO", feature = "TransitionTimingSO")]
    class TransitionTimingSO: crate::GlobalNamespace::PersistentScriptableObject {
        fields {
            pub _easeType: crate::GlobalNamespace::EaseType,
            pub _easeDuration: f32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_easeDuration() -> f32;
            inst fn get_easeType() -> crate::GlobalNamespace::EaseType;
        }
    }
}
