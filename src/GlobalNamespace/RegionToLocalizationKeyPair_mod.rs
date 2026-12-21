use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RegionToLocalizationKeyPair")]
cordl_type! {
    #[il2cpp("", "RegionToLocalizationKeyPair", feature = "RegionToLocalizationKeyPair")]
    struct RegionToLocalizationKeyPair {
        fields {
            pub region: crate::GlobalNamespace::Region,
            pub localizationKey: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn _ctor(region: crate::GlobalNamespace::Region, localizationKey: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
