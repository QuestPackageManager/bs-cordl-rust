use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+ScreenBase")]
cordl_type! {
    #[il2cpp("HMUI", "ScreenBase", feature = "HMUI+ScreenBase")]
    class ScreenBase: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
