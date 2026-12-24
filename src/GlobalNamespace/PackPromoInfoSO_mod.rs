use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PackPromoInfoSO")]
cordl_type! {
    #[il2cpp("", "PackPromoInfoSO", feature = "PackPromoInfoSO")]
    class PackPromoInfoSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _promoBannerInfo: __il::Gc<crate::GlobalNamespace::PromoBannerInfoSO>,
            pub _levelsPromoInfo: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::PackPromoInfoSO_LevelPromoInfo>>>,
        }
        types {
            #[cfg(feature = "PackPromoInfoSO+LevelPromoInfo")]
            pub LevelPromoInfo = crate::GlobalNamespace::PackPromoInfoSO_LevelPromoInfo;
        }
        methods {
            inst fn AddLevelPromoInfo(levelPromoInfo: __il::Gc<crate::GlobalNamespace::PackPromoInfoSO_LevelPromoInfo>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_hasLevelPromos() -> bool;
            inst fn get_levelPromoInfos() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::PackPromoInfoSO_LevelPromoInfo>>>;
            inst fn get_promoBannerInfo() -> __il::Gc<crate::GlobalNamespace::PromoBannerInfoSO>;
            inst fn set_promoBannerInfo(value: __il::Gc<crate::GlobalNamespace::PromoBannerInfoSO>);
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
            pub _promoMode: crate::GlobalNamespace::PackPromoInfoSO_LevelPromoInfo_PromoMode,
        }
        types {
            #[cfg(feature = "PackPromoInfoSO+LevelPromoInfo+PromoMode")]
            pub PromoMode = crate::GlobalNamespace::PackPromoInfoSO_LevelPromoInfo_PromoMode;
        }
        methods {
            ctor fn New(levelID: __il::Gc<__il::Il2CppString>, promoBannerInfo: __il::Gc<crate::GlobalNamespace::PromoBannerInfoSO>);
            inst fn _ctor(levelID: __il::Gc<__il::Il2CppString>, promoBannerInfo: __il::Gc<crate::GlobalNamespace::PromoBannerInfoSO>) = ".ctor";
            inst fn get_isExcluded() -> bool;
            inst fn get_levelID() -> __il::Gc<__il::Il2CppString>;
            inst fn get_promoBannerInfo() -> __il::Gc<crate::GlobalNamespace::PromoBannerInfoSO>;
            inst fn get_promoMode() -> crate::GlobalNamespace::PackPromoInfoSO_LevelPromoInfo_PromoMode;
            inst fn set_promoBannerInfo(value: __il::Gc<crate::GlobalNamespace::PromoBannerInfoSO>);
        }
    }
}
#[cfg(feature = "cordl_class_PackPromoInfoSO+LevelPromoInfo+PromoMode")]
cordl_type! {
    #[il2cpp("", "PackPromoInfoSO/LevelPromoInfo/PromoMode")]
    enum PackPromoInfoSO_LevelPromoInfo_PromoMode: i32 {
        Excluded = 1i32,
        Included = 0i32,
    }
}
