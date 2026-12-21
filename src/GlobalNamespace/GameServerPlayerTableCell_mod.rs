use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameServerPlayerTableCell")]
cordl_type! {
    #[il2cpp("", "GameServerPlayerTableCell", feature = "GameServerPlayerTableCell")]
    class GameServerPlayerTableCell: crate::GlobalNamespace::TableCellWithSeparator {
        fields {
            pub _playerNameText: __il::Gc<crate::HMUI::CurvedTextMeshPro>,
            pub _localPlayerBackgroundImage: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _suggestedLevelText: __il::Gc<crate::HMUI::CurvedTextMeshPro>,
            pub _suggestedCharacteristicIcon: __il::Gc<crate::HMUI::ImageView>,
            pub _suggestedDifficultyText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _emptySuggestedLevelText: __il::Gc<crate::HMUI::CurvedTextMeshPro>,
            pub _suggestedModifiersList: __il::Gc<crate::GlobalNamespace::GameplayModifierInfoListItemsList>,
            pub _emptySuggestedModifiersText: __il::Gc<crate::HMUI::CurvedTextMeshPro>,
            pub _mutePlayerButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _kickPlayerButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _useBeatmapButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _useModifiersButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _useBeatmapButtonHoverHint: __il::Gc<crate::HMUI::HoverHint>,
            pub _muteToggle: __il::Gc<crate::HMUI::ButtonSpriteSwapToggle>,
            pub _statusImageView: __il::Gc<crate::HMUI::ImageView>,
            pub _readyIcon: __il::Gc<crate::UnityEngine::Sprite>,
            pub _spectatingIcon: __il::Gc<crate::UnityEngine::Sprite>,
            pub _hostIcon: __il::Gc<crate::UnityEngine::Sprite>,
            pub _gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiersModelSO>,
            pub _beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>,
            pub kickPlayerEvent: __il::Gc<crate::System::Action_1<i32>>,
            pub useBeatmapEvent: __il::Gc<crate::System::Action_1<i32>>,
            pub useModifiersEvent: __il::Gc<crate::System::Action_1<i32>>,
            pub _buttonBinder: __il::Gc<crate::HMUI::ButtonBinder>,
            pub _getLevelEntitlementCancellationTokenSource: __il::Gc<crate::System::Threading::CancellationTokenSource>,
        }
        methods {
            virtual(4) fn Awake();
            inst fn HandleKickPlayerButtonPressed();
            inst fn HandleUseBeatmapButtonPressed();
            inst fn HandleUseModifiersButtonPressed();
            ctor fn New();
            inst fn SetBeatmapUseButtonEnabledAsync(getLevelEntitlementTask: __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementStatus>>);
            inst fn SetData(connectedPlayer: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>, playerData: __il::Gc<crate::GlobalNamespace::ILobbyPlayerData>, hasKickPermissions: bool, allowSelection: bool, getLevelEntitlementTask: __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementStatus>>);
            inst fn _ctor() = ".ctor";
            inst fn add_kickPlayerEvent(value: __il::Gc<crate::System::Action_1<i32>>);
            inst fn add_useBeatmapEvent(value: __il::Gc<crate::System::Action_1<i32>>);
            inst fn add_useModifiersEvent(value: __il::Gc<crate::System::Action_1<i32>>);
            inst fn remove_kickPlayerEvent(value: __il::Gc<crate::System::Action_1<i32>>);
            inst fn remove_useBeatmapEvent(value: __il::Gc<crate::System::Action_1<i32>>);
            inst fn remove_useModifiersEvent(value: __il::Gc<crate::System::Action_1<i32>>);
        }
    }
}
