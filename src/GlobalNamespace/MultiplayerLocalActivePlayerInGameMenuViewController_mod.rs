use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLocalActivePlayerInGameMenuViewController")]
cordl_type! {
    #[il2cpp("", "MultiplayerLocalActivePlayerInGameMenuViewController", feature = "MultiplayerLocalActivePlayerInGameMenuViewController")]
    class MultiplayerLocalActivePlayerInGameMenuViewController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _disconnectButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _disconnectButtonLocalizedText: __il::Gc<crate::BGLib::Polyglot::LocalizedTextMeshProUGUI>,
            pub _giveUpButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _resumeButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _mainBar: __il::Gc<crate::UnityEngine::GameObject>,
            pub _disconnectPromptView: __il::Gc<crate::GlobalNamespace::DisconnectPromptView>,
            pub _levelBar: __il::Gc<crate::GlobalNamespace::LevelBar>,
            pub _menuWrapperGameObject: __il::Gc<crate::UnityEngine::GameObject>,
            pub _menuControllersGameObject: __il::Gc<crate::UnityEngine::GameObject>,
            pub _connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>,
            pub _localPlayerInGameMenuInitData: __il::Gc<crate::GlobalNamespace::LocalPlayerInGameMenuInitData>,
            pub _vrPlatformHelper: __il::Gc<crate::GlobalNamespace::IVRPlatformHelper>,
            pub _disconnectHelper: __il::Gc<crate::GlobalNamespace::MultiplayerLocalPlayerDisconnectHelper>,
            pub didPressDisconnectButtonEvent: __il::Gc<crate::System::Action>,
            pub didPressGiveUpButtonEvent: __il::Gc<crate::System::Action>,
            pub didPressResumeButtonEvent: __il::Gc<crate::System::Action>,
            pub _buttonBinder: __il::Gc<crate::HMUI::ButtonBinder>,
            pub _disabledInteractionRemainingTime: f32,
        }
        consts {
            kDisabledInteractionDuration: f32 = 0.2f32;
        }
        methods {
            inst fn Awake();
            inst fn DisconnectButtonPressed();
            inst fn GiveUpButtonPressed();
            inst fn HandleDisconnectPromptViewDidViewFinish(disconnect: bool);
            inst fn HideMenu();
            ctor fn New();
            inst fn OnDestroy();
            inst fn ResumeButtonPressed();
            inst fn ShowMenu();
            inst fn Start();
            inst fn Update();
            inst fn _HandleDisconnectPromptViewDidViewFinish_b__32_0() = "<HandleDisconnectPromptViewDidViewFinish>b__32_0";
            inst fn _ctor() = ".ctor";
            inst fn add_didPressDisconnectButtonEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_didPressGiveUpButtonEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_didPressResumeButtonEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_didPressDisconnectButtonEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_didPressGiveUpButtonEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_didPressResumeButtonEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
