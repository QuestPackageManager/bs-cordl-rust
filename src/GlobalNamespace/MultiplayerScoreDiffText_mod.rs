use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerScoreDiffText")]
cordl_type! {
    #[il2cpp("", "MultiplayerScoreDiffText", feature = "MultiplayerScoreDiffText")]
    class MultiplayerScoreDiffText: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _activeTextColor: crate::UnityEngine::Color,
            pub _normalBackgroundColor: crate::UnityEngine::Color,
            pub _leadingBackgroundColor: crate::UnityEngine::Color,
            pub _useAutomaticLeadPlayerSelection: bool,
            pub _onPlatformText: __il::Gc<crate::TMPro::TextMeshPro>,
            pub _backgroundSpriteRenderer: __il::Gc<crate::UnityEngine::SpriteRenderer>,
            pub _tweeningManager: __il::Gc<crate::Tweening::TimeTweeningManager>,
            pub _connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>,
            pub _leadPlayerProvider: __il::Gc<crate::GlobalNamespace::MultiplayerLeadPlayerProvider>,
            pub _currentBackgroundColor: crate::UnityEngine::Color,
            pub _state: crate::GlobalNamespace::MultiplayerScoreDiffText_State,
            pub _onPlatformTextAlphaTween: __il::Gc<crate::Tweening::FloatTween>,
        }
        types {
            #[cfg(feature = "MultiplayerScoreDiffText+HorizontalPosition")]
            pub HorizontalPosition = crate::GlobalNamespace::MultiplayerScoreDiffText_HorizontalPosition;
            #[cfg(feature = "MultiplayerScoreDiffText+State")]
            pub State = crate::GlobalNamespace::MultiplayerScoreDiffText_State;
        }
        methods {
            inst fn AnimateHide();
            inst fn AnimateIsLeadPlayer(isLeader: bool);
            inst fn AnimateScoreDiff(scoreDiff: i32);
            inst fn HandleNewLeaderWasSelected(userId: __il::Gc<__il::Il2CppString>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn SetHorizontalPositionRelativeToLocalPlayer(relativePosition: crate::GlobalNamespace::MultiplayerScoreDiffText_HorizontalPosition);
            inst fn Start();
            inst fn _AnimateHide_b__18_0() = "<AnimateHide>b__18_0";
            inst fn _AnimateScoreDiff_b__17_0() = "<AnimateScoreDiff>b__17_0";
            inst fn _Start_b__14_0(val: f32) = "<Start>b__14_0";
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MultiplayerScoreDiffText+HorizontalPosition")]
cordl_type! {
    #[il2cpp("", "MultiplayerScoreDiffText/HorizontalPosition")]
    enum MultiplayerScoreDiffText_HorizontalPosition: i32 {
        Left = 0i32,
        Right = 1i32,
    }
}
#[cfg(feature = "cordl_class_MultiplayerScoreDiffText+State")]
cordl_type! {
    #[il2cpp("", "MultiplayerScoreDiffText/State")]
    enum MultiplayerScoreDiffText_State: i32 {
        AnimatingDisplay = 2i32,
        AnimatingHide = 3i32,
        Displayed = 1i32,
        Hidden = 0i32,
    }
}
