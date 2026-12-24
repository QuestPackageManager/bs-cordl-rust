use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerPositionDisplay")]
cordl_type! {
    #[il2cpp("", "MultiplayerPositionDisplay", feature = "MultiplayerPositionDisplay")]
    class MultiplayerPositionDisplay: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _text: __il::Gc<crate::TMPro::TextMeshPro>,
            pub _normalColor: crate::UnityEngine::Color,
            pub _leadingColor: crate::UnityEngine::Color,
            pub _failedColor: crate::UnityEngine::Color,
            pub _fadeInDuration: f32,
            pub _crossFadeDuration: f32,
            pub _fadeOutDuration: f32,
            pub _scoreProvider: __il::Gc<crate::GlobalNamespace::MultiplayerScoreProvider>,
            pub _connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>,
            pub _wasFirst: bool,
            pub _isFailed: bool,
            pub _updatingColor: bool,
            pub _startColor: crate::UnityEngine::Color,
            pub _targetColor: crate::UnityEngine::Color,
            pub _colorAnimationStartTime: f32,
            pub _colorAnimationStartDuration: f32,
        }
        methods {
            inst fn ChangeColor(toColor: crate::UnityEngine::Color, duration: f32);
            inst fn HandleFirstPlayerDidChange(obj: __il::Gc<crate::GlobalNamespace::MultiplayerScoreProvider_RankedPlayer>);
            inst fn HandlePlayerFailed();
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn Update();
            inst fn UpdateColors();
            inst fn UpdatePosition();
            inst fn _ctor() = ".ctor";
        }
    }
}
