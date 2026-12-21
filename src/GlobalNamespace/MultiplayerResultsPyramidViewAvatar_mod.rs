use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerResultsPyramidViewAvatar")]
cordl_type! {
    #[il2cpp("", "MultiplayerResultsPyramidViewAvatar", feature = "MultiplayerResultsPyramidViewAvatar")]
    class MultiplayerResultsPyramidViewAvatar: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _badgeDirector: __il::Gc<crate::UnityEngine::Playables::PlayableDirector>,
            pub _ghostFirstTrackName: __il::Gc<__il::Il2CppString>,
            pub _ghostSecondTrackName: __il::Gc<__il::Il2CppString>,
            pub _standWithAvatarTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _perPositionRotation: f32,
            pub _localPlayerColor: crate::UnityEngine::Color,
            pub _positionText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _nameText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _nameBackground: __il::Gc<crate::HMUI::ImageView>,
            pub _badgeCanvas: __il::Gc<crate::UnityEngine::CanvasGroup>,
            pub _badgeTitles: __il::Gc<__il::Il2CppArray<__il::Gc<crate::TMPro::TextMeshProUGUI>>>,
            pub _badgeImages: __il::Gc<__il::Il2CppArray<__il::Gc<crate::HMUI::ImageView>>>,
            pub _badgeSubtitleText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _badgeSubtitleCanvas: __il::Gc<crate::UnityEngine::CanvasGroup>,
            pub _ghostDuplicationEffect: __il::Gc<crate::GlobalNamespace::GhostDuplicationEffect>,
            pub _ghostAppear: crate::GlobalNamespace::GhostDuplicationEffect_GhostEffectParams,
            pub _ghostReceive: crate::GlobalNamespace::GhostDuplicationEffect_GhostEffectParams,
            pub _trophyImage: __il::Gc<crate::HMUI::ImageView>,
            pub _firstPlaceTrophy: __il::Gc<crate::UnityEngine::Sprite>,
            pub _secondPlaceTrophy: __il::Gc<crate::UnityEngine::Sprite>,
            pub _thirdPlaceTrophy: __il::Gc<crate::UnityEngine::Sprite>,
            pub _firstPlaceColor: crate::UnityEngine::Color,
            pub _personalBestVisual: __il::Gc<crate::UnityEngine::GameObject>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _beatmapKey: crate::GlobalNamespace::BeatmapKey,
            pub _riseTween: __il::Gc<crate::Tweening::Vector3Tween>,
            pub _avatarRiseTween: __il::Gc<crate::Tweening::Vector3Tween>,
            pub _badgePositionTween: __il::Gc<crate::Tweening::Vector3Tween>,
            pub _badgeOpacityTween: __il::Gc<crate::Tweening::FloatTween>,
            pub _nameOpacityTween: __il::Gc<crate::Tweening::FloatTween>,
            pub _namePositionTween: __il::Gc<crate::Tweening::Vector3Tween>,
            pub _localGlowTween: __il::Gc<crate::Tweening::ColorTween>,
            pub _titleMakingSpaceForBadgeTween: __il::Gc<crate::Tweening::Vector3Tween>,
            pub _originalBadgeLocalPos: crate::UnityEngine::Vector3,
            pub _connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>,
        }
        types {
            #[cfg(feature = "MultiplayerResultsPyramidViewAvatar+Factory")]
            pub Factory = crate::GlobalNamespace::MultiplayerResultsPyramidViewAvatar_Factory;
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn Setup(resultData: __il::Gc<crate::GlobalNamespace::MultiplayerPlayerResultsData>, position: i32, playerCount: i32);
            inst fn SetupBadgeTimeline(startTransform: __il::Gc<crate::UnityEngine::Transform>, midTransform: __il::Gc<crate::UnityEngine::Transform>);
            inst fn _ctor() = ".ctor";
            inst fn get_badgeDirector() -> __il::Gc<crate::UnityEngine::Playables::PlayableDirector>;
        }
    }
}
#[cfg(feature = "cordl_class_MultiplayerResultsPyramidViewAvatar+Factory")]
cordl_type! {
    #[il2cpp("", "MultiplayerResultsPyramidViewAvatar/Factory", feature = "MultiplayerResultsPyramidViewAvatar+Factory")]
    class MultiplayerResultsPyramidViewAvatar_Factory: crate::Zenject::PlaceholderFactory_2<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>, __il::Gc<crate::GlobalNamespace::MultiplayerResultsPyramidViewAvatar>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
