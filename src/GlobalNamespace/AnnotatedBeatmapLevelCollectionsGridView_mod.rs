use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AnnotatedBeatmapLevelCollectionsGridView")]
cordl_type! {
    #[il2cpp("", "AnnotatedBeatmapLevelCollectionsGridView", feature = "AnnotatedBeatmapLevelCollectionsGridView")]
    class AnnotatedBeatmapLevelCollectionsGridView: crate::UnityEngine::MonoBehaviour {
        implements {
            crate::GlobalNamespace::GridView_IDataSource,
            crate::UnityEngine::EventSystems::IEventSystemHandler,
            crate::UnityEngine::EventSystems::IPointerEnterHandler,
            crate::UnityEngine::EventSystems::IPointerExitHandler,
        }
        fields {
            pub _gridView: __il::Gc<crate::GlobalNamespace::GridView>,
            pub _pageControl: __il::Gc<crate::GlobalNamespace::PageControl>,
            pub _animator: __il::Gc<crate::GlobalNamespace::AnnotatedBeatmapLevelCollectionsGridViewAnimator>,
            pub _cellPrefab: __il::Gc<crate::GlobalNamespace::AnnotatedBeatmapLevelCollectionCell>,
            pub _cellWidth: f32,
            pub _cellHeight: f32,
            pub _contentWarningLabel: __il::Gc<crate::UnityEngine::GameObject>,
            pub _additionalContentModel: __il::Gc<crate::GlobalNamespace::IAdditionalContentModel>,
            pub _entitlementModel: __il::Gc<crate::GlobalNamespace::IEntitlementModel>,
            pub _beatmapLevelsPromoModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsPromoModel>,
            pub _vrPlatformHelper: __il::Gc<crate::GlobalNamespace::IVRPlatformHelper>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub didOpenAnnotatedBeatmapLevelCollectionEvent: __il::Gc<crate::System::Action>,
            pub didCloseAnnotatedBeatmapLevelCollectionEvent: __il::Gc<crate::System::Action>,
            pub didSelectAnnotatedBeatmapLevelCollectionEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>,
            pub _isInitialized: bool,
            pub _isHovering: bool,
            pub _annotatedBeatmapLevelCollections: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>,
            pub _selectedCellIndex: i32,
        }
        methods {
            inst fn CancelAsyncOperations();
            inst fn CellForIdx(gridView: __il::Gc<crate::GlobalNamespace::GridView>, idx: i32) -> __il::Gc<crate::UnityEngine::Component>;
            inst fn CloseLevelCollection(animated: bool);
            inst fn HandleAdditionalContentModelDidInvalidateData();
            inst fn HandleCellSelectionDidChange(selectableCell: __il::Gc<crate::HMUI::SelectableCell>, transition: crate::HMUI::SelectableCell_TransitionType, changeOwner: __il::Gc<__il::Il2CppObject>);
            inst fn HandleVRPlatformHelperInputFocusCaptured();
            inst fn Hide();
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn OnPointerEnter(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn OnPointerExit(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn RefreshAvailability();
            inst fn SelectAndScrollToCellWithIdx(idx: i32);
            inst fn SetData(annotatedBeatmapLevelCollections: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>);
            inst fn ShouldExpandCollection() -> bool;
            inst fn Show();
            inst fn _ctor() = ".ctor";
            inst fn add_didCloseAnnotatedBeatmapLevelCollectionEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_didOpenAnnotatedBeatmapLevelCollectionEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_didSelectAnnotatedBeatmapLevelCollectionEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>);
            inst fn get_cellHeight() -> f32;
            inst fn get_cellWidth() -> f32;
            inst fn get_numberOfCells() -> i32;
            inst fn remove_didCloseAnnotatedBeatmapLevelCollectionEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_didOpenAnnotatedBeatmapLevelCollectionEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_didSelectAnnotatedBeatmapLevelCollectionEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>);
        }
    }
}
