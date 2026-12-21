use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayingCampaignRichPresenceData")]
cordl_type! {
    #[il2cpp("", "PlayingCampaignRichPresenceData", feature = "PlayingCampaignRichPresenceData")]
    class PlayingCampaignRichPresenceData: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IRichPresenceData,
        }
        fields {
            pub _localizedDescription: __il::Gc<__il::Il2CppString>,
        }
        consts {
            kPlayingCampaignRichPresenceLocalizationKey: &'static str = "PLAYING_CAMPAIGN_PRESENCE";
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_apiName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_localizedDescription() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
