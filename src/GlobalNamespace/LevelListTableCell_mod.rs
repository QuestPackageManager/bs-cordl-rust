use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LevelListTableCell")]
cordl_type! {
    #[il2cpp("", "LevelListTableCell", feature = "LevelListTableCell")]
    class LevelListTableCell: crate::HMUI::TableCell, marker = UnityObject {
        fields {
            pub _backgroundImage: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _canvasGroup: __il::Gc<crate::UnityEngine::CanvasGroup>,
            pub _coverImage: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _songNameText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _songAuthorText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _favoritesBadgeImage: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _songDurationText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _songBpmText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _highlightBackgroundColor: crate::UnityEngine::Color,
            pub _selectedBackgroundColor: crate::UnityEngine::Color,
            pub _selectedAndHighlightedBackgroundColor: crate::UnityEngine::Color,
            pub _notOwnedAlpha: f32,
            pub _promoBadgeGo: __il::Gc<crate::UnityEngine::GameObject>,
            pub _updatedBadgeGo: __il::Gc<crate::UnityEngine::GameObject>,
            pub _defaultCoverImage: __il::Gc<crate::UnityEngine::Sprite>,
            pub _refreshingAvailabilityCancellationTokenSource: __il::Gc<crate::System::Threading::CancellationTokenSource>,
            pub _settingDataCancellationTokenSource: __il::Gc<crate::System::Threading::CancellationTokenSource>,
            pub _beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>,
            pub _notOwned: bool,
            pub _refreshingAvailabilityLevelID: __il::Gc<__il::Il2CppString>,
            pub _settingDataFromLevelId: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn CancelAsyncOperations();
            virtual(23) fn HighlightDidChange(transitionType: crate::HMUI::SelectableCell_TransitionType);
            ctor fn New();
            inst fn RefreshAvailabilityAsync(entitlementModel: __il::Gc<crate::GlobalNamespace::IEntitlementModel>, levelID: __il::Gc<__il::Il2CppString>);
            inst fn RefreshVisuals();
            virtual(22) fn SelectionDidChange(transitionType: crate::HMUI::SelectableCell_TransitionType);
            inst fn SetDataFromLevelAsync(beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, isFavorite: bool, isPromoted: bool, isUpdated: bool, interactable: bool);
            virtual(29) fn WasPreparedForReuse();
            inst fn _ctor() = ".ctor";
        }
    }
}
