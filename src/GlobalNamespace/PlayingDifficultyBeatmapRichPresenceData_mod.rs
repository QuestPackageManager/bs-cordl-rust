use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayingDifficultyBeatmapRichPresenceData")]
cordl_type! {
    #[il2cpp("", "PlayingDifficultyBeatmapRichPresenceData", feature = "PlayingDifficultyBeatmapRichPresenceData")]
    class PlayingDifficultyBeatmapRichPresenceData: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IRichPresenceData,
        }
        fields {
            pub _apiName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _localizedDescription: __il::Gc<__il::Il2CppString>,
            pub _beatmapKey: crate::GlobalNamespace::BeatmapKey,
            pub _beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>,
        }
        methods {
            static fn GetDestinationLocalizedString(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>);
            inst fn _ctor(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>) = ".ctor";
            inst fn get_apiName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_localizedDescription() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
