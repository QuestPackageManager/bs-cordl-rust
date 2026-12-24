use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TextOnlyTableCell")]
cordl_type! {
    #[il2cpp("", "TextOnlyTableCell", feature = "TextOnlyTableCell")]
    class TextOnlyTableCell: crate::HMUI::TableCell, marker = UnityObject {
        fields {
            pub _selectedHighlightColor: crate::UnityEngine::Color,
            pub _text: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _bgImage: __il::Gc<crate::HMUI::ImageView>,
            pub _highlightImage: __il::Gc<crate::HMUI::ImageView>,
        }
        methods {
            virtual(23) fn HighlightDidChange(transitionType: crate::HMUI::SelectableCell_TransitionType);
            ctor fn New();
            inst fn RefreshVisuals();
            virtual(22) fn SelectionDidChange(transitionType: crate::HMUI::SelectableCell_TransitionType);
            inst fn _ctor() = ".ctor";
            inst fn get_text() -> __il::Gc<__il::Il2CppString>;
            inst fn set_text(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
