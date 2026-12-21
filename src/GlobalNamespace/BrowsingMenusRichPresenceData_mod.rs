use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BrowsingMenusRichPresenceData")]
cordl_type! {
    #[il2cpp("", "BrowsingMenusRichPresenceData", feature = "BrowsingMenusRichPresenceData")]
    class BrowsingMenusRichPresenceData: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IRichPresenceData,
        }
        fields {
            pub _localizedDescription: __il::Gc<__il::Il2CppString>,
        }
        consts {
            kBrowsingMenusRichPresenceLocalizationKey: &'static str = "BROWSING_MENUS_PRESENCE";
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_apiName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_localizedDescription() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
