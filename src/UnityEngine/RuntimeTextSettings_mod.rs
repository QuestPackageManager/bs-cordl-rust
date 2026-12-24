use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+RuntimeTextSettings")]
cordl_type! {
    #[il2cpp("UnityEngine", "RuntimeTextSettings", feature = "UnityEngine+RuntimeTextSettings")]
    class RuntimeTextSettings: crate::UnityEngine::TextCore::Text::TextSettings, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn get_defaultTextSettings() -> __il::Gc<crate::UnityEngine::RuntimeTextSettings>;
        }
    }
}
