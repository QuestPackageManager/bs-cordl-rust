use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AnnotatedBeatmapLevelCollectionCell")]
cordl_type! {
    #[il2cpp("", "AnnotatedBeatmapLevelCollectionCell", feature = "AnnotatedBeatmapLevelCollectionCell")]
    class AnnotatedBeatmapLevelCollectionCell: crate::HMUI::SelectableCell, marker = UnityObject {
        fields {
            pub _infoText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _coverImage: __il::Gc<crate::HMUI::ImageView>,
            pub _selectionImage: __il::Gc<crate::HMUI::ImageView>,
            pub _downloadIconObject: __il::Gc<crate::UnityEngine::GameObject>,
            pub _newBadgeObject: __il::Gc<crate::UnityEngine::GameObject>,
            pub _updatedBadgeObject: __il::Gc<crate::UnityEngine::GameObject>,
            pub _selectedColor0: crate::UnityEngine::Color,
            pub _selectedColor1: crate::UnityEngine::Color,
            pub _highlightedColor0: crate::UnityEngine::Color,
            pub _highlightedColor1: crate::UnityEngine::Color,
            pub _defaultCoverSprite: __il::Gc<crate::UnityEngine::Sprite>,
            pub _cellIndex_k__BackingField: i32,
            pub _beatmapLevelPack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>,
            pub _cancellationTokenSource: __il::Gc<crate::System::Threading::CancellationTokenSource>,
        }
        methods {
            inst fn CancelAsyncOperations();
            inst fn GetInfoText(name: __il::Gc<__il::Il2CppString>, songs: i32, purchased: i32) -> __il::Gc<__il::Il2CppString>;
            virtual(23) fn HighlightDidChange(transitionType: crate::HMUI::SelectableCell_TransitionType);
            virtual(21) fn InternalToggle();
            ctor fn New();
            inst fn RefreshAvailabilityAsync(entitlementModel: __il::Gc<crate::GlobalNamespace::IEntitlementModel>);
            inst fn RefreshVisuals();
            virtual(22) fn SelectionDidChange(transitionType: crate::HMUI::SelectableCell_TransitionType);
            inst fn SetData(beatmapLevelPack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>, gameplayType: crate::GlobalNamespace::GameplayType, isPromoted: bool, isUpdated: bool, interactable: bool);
            inst fn SetDownloadIconVisible(visible: bool);
            inst fn _ctor() = ".ctor";
            inst fn get_cellIndex() -> i32;
            inst fn set_cellIndex(value: i32);
        }
    }
}
