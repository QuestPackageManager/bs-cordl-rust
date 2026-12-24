use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AnnotatedBeatmapLevelCollectionsViewController")]
cordl_type! {
    #[il2cpp("", "AnnotatedBeatmapLevelCollectionsViewController", feature = "AnnotatedBeatmapLevelCollectionsViewController")]
    class AnnotatedBeatmapLevelCollectionsViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _annotatedBeatmapLevelCollectionsGridView: __il::Gc<crate::GlobalNamespace::AnnotatedBeatmapLevelCollectionsGridView>,
            pub _loadingControl: __il::Gc<crate::GlobalNamespace::LoadingControl>,
            pub _additionalContentModel: __il::Gc<crate::GlobalNamespace::IAdditionalContentModel>,
            pub didOpenBeatmapLevelCollectionsEvent: __il::Gc<crate::System::Action>,
            pub didCloseBeatmapLevelCollectionsEvent: __il::Gc<crate::System::Action>,
            pub didSelectAnnotatedBeatmapLevelCollectionEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>,
            pub _selectedItemIndex: i32,
            pub _annotatedBeatmapLevelCollections: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn HandleAdditionalContentModelDidInvalidateData();
            inst fn HandleAnnotatedBeatmapLevelCollectionsGridViewClose();
            inst fn HandleAnnotatedBeatmapLevelCollectionsGridViewOpen();
            inst fn HandleDidSelectAnnotatedBeatmapLevelCollection(beatmapLevelCollection: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>);
            ctor fn New();
            inst fn RefreshAvailability();
            inst fn SetData(annotatedBeatmapLevelCollections: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>, selectedItemIndex: i32, hideIfOneOrNoPacks: bool);
            inst fn ShowLoading();
            inst fn _ctor() = ".ctor";
            inst fn add_didCloseBeatmapLevelCollectionsEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_didOpenBeatmapLevelCollectionsEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_didSelectAnnotatedBeatmapLevelCollectionEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>);
            inst fn get_selectedAnnotatedBeatmapLevelPack() -> __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>;
            inst fn get_selectedItemIndex() -> i32;
            inst fn remove_didCloseBeatmapLevelCollectionsEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_didOpenBeatmapLevelCollectionsEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_didSelectAnnotatedBeatmapLevelCollectionEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>);
        }
    }
}
