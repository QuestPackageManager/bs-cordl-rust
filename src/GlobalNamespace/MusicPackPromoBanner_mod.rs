use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MusicPackPromoBanner")]
cordl_type! {
    #[il2cpp("", "MusicPackPromoBanner", feature = "MusicPackPromoBanner")]
    class MusicPackPromoBanner: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _promoBannerGo: __il::Gc<crate::UnityEngine::GameObject>,
            pub _loadingIndicator: __il::Gc<crate::UnityEngine::GameObject>,
            pub _promoBannerTransform: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _promoText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _backgroundImage: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _goButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _promoInfo_k__BackingField: __il::Gc<crate::GlobalNamespace::DlcPromoPanelModel_PromoInfo>,
            pub _text: __il::Gc<__il::Il2CppString>,
        }
        consts {
            kGetNow: &'static str = "PROMO_GET_NOW_LABEL";
            kPlayNow: &'static str = "PROMO_BANNER_PLAY_NOW_LABEL";
        }
        methods {
            ctor fn New();
            inst fn Setup(newPromoInfo: __il::Gc<crate::GlobalNamespace::DlcPromoPanelModel_PromoInfo>, probablyOwned: bool);
            inst fn StartLoading();
            inst fn _ctor() = ".ctor";
            inst fn get_promoButtonText() -> __il::Gc<__il::Il2CppString>;
            inst fn get_promoInfo() -> __il::Gc<crate::GlobalNamespace::DlcPromoPanelModel_PromoInfo>;
            inst fn set_promoInfo(value: __il::Gc<crate::GlobalNamespace::DlcPromoPanelModel_PromoInfo>);
        }
    }
}
