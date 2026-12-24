use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PromoBannerInfoSO")]
cordl_type! {
    #[il2cpp("", "PromoBannerInfoSO", feature = "PromoBannerInfoSO")]
    class PromoBannerInfoSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _bannerImage: __il::Gc<crate::UnityEngine::Sprite>,
            pub _bannerPromoText: __il::Gc<__il::Il2CppString>,
            pub _bannerPromoTextPosition: f32,
            pub _bannerPromoTextShowUntilDate: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn IsPromoTextHiddenOn(now: crate::System::DateTime) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_bannerImage() -> __il::Gc<crate::UnityEngine::Sprite>;
            inst fn get_bannerPromoText() -> __il::Gc<__il::Il2CppString>;
            inst fn get_bannerPromoTextPosition() -> f32;
            inst fn set_bannerImage(value: __il::Gc<crate::UnityEngine::Sprite>);
        }
    }
}
