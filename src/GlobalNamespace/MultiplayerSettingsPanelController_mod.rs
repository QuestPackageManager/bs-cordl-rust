use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerSettingsPanelController")]
cordl_type! {
    #[il2cpp("", "MultiplayerSettingsPanelController", feature = "MultiplayerSettingsPanelController")]
    class MultiplayerSettingsPanelController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IRefreshable,
        }
        fields {
            pub _serverCodeView: __il::Gc<crate::GlobalNamespace::ServerCodeView>,
            pub _spectateToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _connectionSettingsWrapper: __il::Gc<crate::UnityEngine::GameObject>,
            pub _spectateSettingsWrapper: __il::Gc<crate::UnityEngine::GameObject>,
            pub _toggleBinder: __il::Gc<crate::HMUI::ToggleBinder>,
            pub _lobbyPlayerData: __il::Gc<crate::GlobalNamespace::ILobbyPlayerData>,
            pub _refreshed: bool,
            pub playerActiveStateChangedEvent: __il::Gc<crate::System::Action_1<bool>>,
        }
        methods {
            inst fn Awake();
            inst fn HideConnectionSettings(hide: bool);
            inst fn HideSpectateSettings(hide: bool);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Refresh();
            inst fn SetLobbyCode(code: __il::Gc<__il::Il2CppString>);
            inst fn SetLobbyPlayerDataModel(lobbyPlayerData: __il::Gc<crate::GlobalNamespace::ILobbyPlayerData>);
            inst fn UpdateLocalPlayerIsActiveState(isActive: bool);
            inst fn _Awake_b__14_0(on: bool) = "<Awake>b__14_0";
            inst fn _ctor() = ".ctor";
            inst fn add_playerActiveStateChangedEvent(value: __il::Gc<crate::System::Action_1<bool>>);
            inst fn remove_playerActiveStateChangedEvent(value: __il::Gc<crate::System::Action_1<bool>>);
        }
    }
}
