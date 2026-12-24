use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerBadgeDataSO")]
cordl_type! {
    #[il2cpp("", "MultiplayerBadgeDataSO", feature = "MultiplayerBadgeDataSO")]
    class MultiplayerBadgeDataSO: crate::UnityEngine::ScriptableObject, contract = MultiplayerBadgeDataSO_Methods, marker = UnityObject {
        fields {
            pub _titleLocalizationKey: __il::Gc<__il::Il2CppString>,
            pub _subtitleLocalizationKey: __il::Gc<__il::Il2CppString>,
            pub _icon: __il::Gc<crate::UnityEngine::Sprite>,
        }
        methods {
            abstract(4) fn CalculateBadgeData(resultsData: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::MultiplayerPlayerResultsData>>>, playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>, beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, randomMultiplier: f32) -> __il::Gc<crate::GlobalNamespace::MultiplayerBadgeAwardData>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_icon() -> __il::Gc<crate::UnityEngine::Sprite>;
            inst fn get_subtitleLocalizationKey() -> __il::Gc<__il::Il2CppString>;
            inst fn get_titleLocalizationKey() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
