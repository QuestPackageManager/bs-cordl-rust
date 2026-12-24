use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerPositionHUDController")]
cordl_type! {
    #[il2cpp("", "MultiplayerPositionHUDController", feature = "MultiplayerPositionHUDController")]
    class MultiplayerPositionHUDController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _playerCountText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _positionText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _canvasGroup: __il::Gc<crate::UnityEngine::CanvasGroup>,
            pub _firstPlayerAnimationGo: __il::Gc<crate::UnityEngine::GameObject>,
            pub _scoreProvider: __il::Gc<crate::GlobalNamespace::MultiplayerScoreProvider>,
            pub _playersManager: __il::Gc<crate::GlobalNamespace::MultiplayerPlayersManager>,
            pub _initData: __il::Gc<crate::GlobalNamespace::CoreGameHUDController_InitData>,
            pub _prevPosition: i32,
        }
        methods {
            ctor fn New();
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn set_alpha(value: f32);
        }
    }
}
