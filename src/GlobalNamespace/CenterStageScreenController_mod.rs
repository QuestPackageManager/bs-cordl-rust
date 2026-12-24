use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CenterStageScreenController")]
cordl_type! {
    #[il2cpp("", "CenterStageScreenController", feature = "CenterStageScreenController")]
    class CenterStageScreenController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _defaultMenuLightsPreset: __il::Gc<crate::GlobalNamespace::MenuLightsPresetSO>,
            pub _lobbyLightsPreset: __il::Gc<crate::GlobalNamespace::MenuLightsPresetSO>,
            pub _countdownMenuLightsPreset: __il::Gc<crate::GlobalNamespace::MenuLightsPresetSO>,
            pub _beatmapSelectionView: __il::Gc<crate::GlobalNamespace::BeatmapSelectionView>,
            pub _modifiersSelectionView: __il::Gc<crate::GlobalNamespace::ModifiersSelectionView>,
            pub _countdownController: __il::Gc<crate::GlobalNamespace::CountdownController>,
            pub _multiplayerLobbyCenterScreenLayoutAnimator: __il::Gc<crate::GlobalNamespace::MultiplayerLobbyCenterScreenLayoutAnimator>,
            pub _lobbyGameStateController: __il::Gc<crate::GlobalNamespace::ILobbyGameStateController>,
            pub _menuLightsManager: __il::Gc<crate::GlobalNamespace::MenuLightsManager>,
            pub _countdownShown_k__BackingField: bool,
            pub _countdownEndTime: i64,
        }
        methods {
            inst fn HandleLobbyGameStateControllerSelectedLevelGameplaySetupDataChanged(levelGameplaySetupData: __il::Gc<crate::GlobalNamespace::ILevelGameplaySetupData>);
            inst fn Hide();
            inst fn HideCountdown(instant: bool);
            ctor fn New();
            inst fn SetCountdownEndTime(countdownEndTime: i64);
            inst fn SetNextGameplaySetupData(levelGameplaySetupData: __il::Gc<crate::GlobalNamespace::ILevelGameplaySetupData>);
            inst fn Setup(showModifiers: bool);
            inst fn Show();
            inst fn ShowCountdown(countdownEndTime: i64);
            inst fn ShowCountdownColorPreset(animated: bool);
            inst fn ShowLobbyColorPreset(animated: bool);
            inst fn _ctor() = ".ctor";
            inst fn get_countdownShown() -> bool;
            inst fn set_countdownShown(value: bool);
        }
    }
}
