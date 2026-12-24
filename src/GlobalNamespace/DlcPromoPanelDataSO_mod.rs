use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DlcPromoPanelDataSO")]
cordl_type! {
    #[il2cpp("", "DlcPromoPanelDataSO", feature = "DlcPromoPanelDataSO")]
    class DlcPromoPanelDataSO: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub _cutOffTest: i32,
            pub _minNumberOfNotOwnedPacks: i32,
            pub _defaultPromoInfoId: __il::Gc<__il::Il2CppString>,
            pub _target: __il::Gc<__il::Il2CppString>,
            pub _priority: i32,
            pub _skipWhenOwned: bool,
            pub _dlcPromoPanelType: crate::GlobalNamespace::DlcPromoPanelDataSO_DlcPromoPanelType,
            pub _customDlcPromoBanner: __il::Gc<crate::GlobalNamespace::PromoBannerInfoSO>,
        }
        types {
            #[cfg(feature = "DlcPromoPanelDataSO+DlcPromoPanelType")]
            pub DlcPromoPanelType = crate::GlobalNamespace::DlcPromoPanelDataSO_DlcPromoPanelType;
        }
        methods {
            ctor fn New();
            inst fn SetMusicPackPromo(targetPromoInfoId: __il::Gc<__il::Il2CppString>, priority: i32, cutOffTest: i32);
            inst fn _ctor() = ".ctor";
            inst fn get_customDlcPromoBanner() -> __il::Gc<crate::GlobalNamespace::PromoBannerInfoSO>;
            inst fn get_cutOffTest() -> i32;
            inst fn get_dlcPromoPanelType() -> crate::GlobalNamespace::DlcPromoPanelDataSO_DlcPromoPanelType;
            inst fn get_minNumberOfNotOwnedPacks() -> i32;
            inst fn get_priority() -> i32;
            inst fn get_promoId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_skipWhenOwned() -> bool;
            inst fn get_target() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_DlcPromoPanelDataSO+DlcPromoPanelType")]
cordl_type! {
    #[il2cpp("", "DlcPromoPanelDataSO/DlcPromoPanelType")]
    enum DlcPromoPanelDataSO_DlcPromoPanelType: i32 {
        Pack = 0i32,
        Store = 1i32,
    }
}
