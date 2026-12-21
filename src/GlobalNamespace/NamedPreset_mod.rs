use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NamedPreset")]
cordl_type! {
    #[il2cpp("", "NamedPreset", feature = "NamedPreset")]
    class NamedPreset: __il::Il2CppObject {
        fields {
            pub _presetNameLocalizationKey: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_presetNameLocalizationKey() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
