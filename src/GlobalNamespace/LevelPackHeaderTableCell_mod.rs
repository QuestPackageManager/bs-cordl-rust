use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LevelPackHeaderTableCell")]
cordl_type! {
    #[il2cpp("", "LevelPackHeaderTableCell", feature = "LevelPackHeaderTableCell")]
    class LevelPackHeaderTableCell: crate::HMUI::TableCell, marker = UnityObject {
        fields {
            pub _nameText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _backgroundImage: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _highlightBackgroundColor: crate::UnityEngine::Color,
            pub _selectedBackgroundColor: crate::UnityEngine::Color,
            pub _selectedAndHighlightedBackgroundColor: crate::UnityEngine::Color,
        }
        methods {
            virtual(23) fn HighlightDidChange(transitionType: crate::HMUI::SelectableCell_TransitionType);
            ctor fn New();
            inst fn RefreshVisuals();
            virtual(22) fn SelectionDidChange(transitionType: crate::HMUI::SelectableCell_TransitionType);
            inst fn SetData(headerText: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
        }
    }
}
