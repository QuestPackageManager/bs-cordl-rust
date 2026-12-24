use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LevelCollectionViewController")]
cordl_type! {
    #[il2cpp("", "LevelCollectionViewController", feature = "LevelCollectionViewController")]
    class LevelCollectionViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _levelCollectionTableView: __il::Gc<crate::GlobalNamespace::LevelCollectionTableView>,
            pub _noDataInfoContainer: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub _additionalContentModel: __il::Gc<crate::GlobalNamespace::IAdditionalContentModel>,
            pub _songPreviewPlayer: __il::Gc<crate::GlobalNamespace::SongPreviewPlayer>,
            pub _perceivedLoudnessPerLevelModel: __il::Gc<crate::GlobalNamespace::PerceivedLoudnessPerLevelModel>,
            pub _audioClipAsyncLoader: __il::Gc<crate::GlobalNamespace::AudioClipAsyncLoader>,
            pub didSelectLevelEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::LevelCollectionViewController>, __il::Gc<crate::GlobalNamespace::BeatmapLevel>>>,
            pub didSelectHeaderEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::LevelCollectionViewController>>>,
            pub _showHeader: bool,
            pub _noDataInfoGO: __il::Gc<crate::UnityEngine::GameObject>,
            pub _beatmapLevelToBeSelected: __il::Gc<crate::GlobalNamespace::BeatmapLevel>,
            pub _crossfadeCancellationTokenSource: __il::Gc<crate::System::Threading::CancellationTokenSource>,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn HandleAdditionalContentModelDidInvalidateData();
            inst fn HandleLevelCollectionTableViewDidSelectLevel(tableView: __il::Gc<crate::GlobalNamespace::LevelCollectionTableView>, level: __il::Gc<crate::GlobalNamespace::BeatmapLevel>);
            inst fn HandleLevelCollectionTableViewDidSelectPack(tableView: __il::Gc<crate::GlobalNamespace::LevelCollectionTableView>);
            ctor fn New();
            inst fn RefreshFavorites();
            inst fn SelectLevel(beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>);
            inst fn SetData(beatmapLevels: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapLevel>>>, headerText: __il::Gc<__il::Il2CppString>, headerSprite: __il::Gc<crate::UnityEngine::Sprite>, sortLevels: bool, sortBeatmapLevels: bool, noDataInfoPrefab: __il::Gc<crate::UnityEngine::GameObject>);
            inst fn SongPlayerCrossfadeToLevel(level: __il::Gc<crate::GlobalNamespace::BeatmapLevel>);
            inst fn SongPlayerCrossfadeToLevelAsync(level: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn _ctor() = ".ctor";
            inst fn add_didSelectHeaderEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::LevelCollectionViewController>>>);
            inst fn add_didSelectLevelEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::LevelCollectionViewController>, __il::Gc<crate::GlobalNamespace::BeatmapLevel>>>);
            inst fn remove_didSelectHeaderEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::LevelCollectionViewController>>>);
            inst fn remove_didSelectLevelEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::LevelCollectionViewController>, __il::Gc<crate::GlobalNamespace::BeatmapLevel>>>);
        }
    }
}
