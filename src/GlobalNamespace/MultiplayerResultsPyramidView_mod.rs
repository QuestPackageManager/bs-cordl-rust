use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerResultsPyramidView")]
cordl_type! {
    #[il2cpp("", "MultiplayerResultsPyramidView", feature = "MultiplayerResultsPyramidView")]
    class MultiplayerResultsPyramidView: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _multiplayerOffsetByLocalPlayerPosition: __il::Gc<crate::GlobalNamespace::MultiplayerOffsetPositionByLocalPlayerPosition>,
            pub _spawnPoints: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Transform>>>,
            pub _spawnPointsParent: __il::Gc<crate::UnityEngine::Transform>,
            pub _evenCountOffset: f32,
            pub _avatarsFactory: __il::Gc<crate::GlobalNamespace::MultiplayerResultsPyramidViewAvatar_Factory>,
            pub _avatarsDictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::MultiplayerResultsPyramidViewAvatar>>>,
            pub _resultAvatarDirectors: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GameObject>>>,
            pub _badgeTimelines: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GameObject>>>,
            pub _anyResultsAvatar: __il::Gc<crate::GlobalNamespace::MultiplayerResultsPyramidViewAvatar>,
        }
        methods {
            ctor fn New();
            inst fn PrespawnAvatars(activePlayers: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>);
            inst fn SetupResults(resultsData: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::MultiplayerPlayerResultsData>>>, badgeStartTransform: __il::Gc<crate::UnityEngine::Transform>, badgeMidTransform: __il::Gc<crate::UnityEngine::Transform>);
            inst fn _ctor() = ".ctor";
            inst fn get_badgeTimelines() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GameObject>>>;
            inst fn get_resultAvatarDirectors() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GameObject>>>;
        }
    }
}
