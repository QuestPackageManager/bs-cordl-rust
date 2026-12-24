use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EditableBeatmapSelectionView")]
cordl_type! {
    #[il2cpp("", "EditableBeatmapSelectionView", feature = "EditableBeatmapSelectionView")]
    class EditableBeatmapSelectionView: crate::GlobalNamespace::BeatmapSelectionView, marker = UnityObject {
        fields {
            pub _editButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _clearButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _levelBarCanvasGroup: __il::Gc<crate::UnityEngine::CanvasGroup>,
            pub _interactable: bool,
            pub _showClearButton_k__BackingField: bool,
        }
        methods {
            ctor fn New();
            virtual(4) fn SetBeatmap(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>);
            inst fn SetVisibility(visible: bool);
            inst fn Setup(showClearButton: bool);
            inst fn _ctor() = ".ctor";
            inst fn get_clearButton() -> __il::Gc<crate::UnityEngine::UI::Button>;
            inst fn get_editButton() -> __il::Gc<crate::UnityEngine::UI::Button>;
            inst fn get_interactable() -> bool;
            inst fn get_showClearButton() -> bool;
            inst fn set_interactable(value: bool);
            inst fn set_showClearButton(value: bool);
        }
    }
}
