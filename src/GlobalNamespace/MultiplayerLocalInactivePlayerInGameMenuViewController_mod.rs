use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLocalInactivePlayerInGameMenuViewController")]
cordl_type! {
    #[il2cpp("", "MultiplayerLocalInactivePlayerInGameMenuViewController", feature = "MultiplayerLocalInactivePlayerInGameMenuViewController")]
    class MultiplayerLocalInactivePlayerInGameMenuViewController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _disconnectButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _disconnectButtonLocalizedText: __il::Gc<crate::BGLib::Polyglot::LocalizedTextMeshProUGUI>,
            pub _detailsToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _globalCanvasGroup: __il::Gc<crate::UnityEngine::CanvasGroup>,
            pub _mainBar: __il::Gc<crate::UnityEngine::GameObject>,
            pub _disconnectPromptView: __il::Gc<crate::GlobalNamespace::DisconnectPromptView>,
            pub _levelBar: __il::Gc<crate::GlobalNamespace::LevelBar>,
            pub _dontOwnSongGameObject: __il::Gc<crate::UnityEngine::GameObject>,
            pub _detailsGameObject: __il::Gc<crate::UnityEngine::GameObject>,
            pub _localPlayerInGameMenuInitData: __il::Gc<crate::GlobalNamespace::LocalPlayerInGameMenuInitData>,
            pub _disconnectHelper: __il::Gc<crate::GlobalNamespace::MultiplayerLocalPlayerDisconnectHelper>,
            pub _multiplayerController: __il::Gc<crate::GlobalNamespace::MultiplayerController>,
            pub _tweeningManager: __il::Gc<crate::Tweening::TimeTweeningManager>,
            pub _buttonBinder: __il::Gc<crate::HMUI::ButtonBinder>,
            pub _toggleBinder: __il::Gc<crate::HMUI::ToggleBinder>,
            pub _fadeOutTween: __il::Gc<crate::Tweening::Tween>,
        }
        methods {
            inst fn DetailsToggleValueChanged(isOn: bool);
            inst fn DisconnectButtonPressed();
            inst fn HandleDisconnectPromptViewDidViewFinish(disconnect: bool);
            inst fn HandleStateChanged(state: crate::GlobalNamespace::MultiplayerController_State);
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn Start();
            inst fn _HandleDisconnectPromptViewDidViewFinish_b__22_0() = "<HandleDisconnectPromptViewDidViewFinish>b__22_0";
            inst fn _HandleStateChanged_b__23_0(val: f32) = "<HandleStateChanged>b__23_0";
            inst fn _HandleStateChanged_b__23_1() = "<HandleStateChanged>b__23_1";
            inst fn _ctor() = ".ctor";
        }
    }
}
