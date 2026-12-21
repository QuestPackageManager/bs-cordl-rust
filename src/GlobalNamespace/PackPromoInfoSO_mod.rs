use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PackPromoInfoSO")]
cordl_type! {
    #[il2cpp("", "PackPromoInfoSO", feature = "PackPromoInfoSO")]
    class PackPromoInfoSO: crate::GlobalNamespace::PersistentScriptableObject {
        fields {
            pub _promoBannerInfo: __il::Gc<crate::GlobalNamespace::PromoBannerInfoSO>,
            pub _levelsPromoInfo: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::PackPromoInfoSO_LevelPromoInfo>>>,
        }
        types {
            #[cfg(feature = "PackPromoInfoSO+LevelPromoInfo")]
            pub LevelPromoInfo = crate::GlobalNamespace::PackPromoInfoSO_LevelPromoInfo;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_hasLevelPromos() -> bool;
            inst fn get_levelPromoInfos() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::PackPromoInfoSO_LevelPromoInfo>>>;
            inst fn get_promoBannerInfo() -> __il::Gc<crate::GlobalNamespace::PromoBannerInfoSO>;
        }
    }
}
#[cfg(feature = "cordl_class_PackPromoInfoSO+LevelPromoInfo")]
cordl_type! {
    #[il2cpp("", "PackPromoInfoSO/LevelPromoInfo", feature = "PackPromoInfoSO+LevelPromoInfo")]
    class PackPromoInfoSO_LevelPromoInfo: __il::Il2CppObject {
        fields {
            pub _levelID: __il::Gc<__il::Il2CppString>,
            pub _promoBannerInfo: __il::Gc<crate::GlobalNamespace::PromoBannerInfoSO>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_levelID() -> __il::Gc<__il::Il2CppString>;
            inst fn get_promoBannerInfo() -> __il::Gc<crate::GlobalNamespace::PromoBannerInfoSO>;
        }
    }
}
