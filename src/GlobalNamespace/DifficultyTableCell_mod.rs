use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DifficultyTableCell")]
cordl_type! {
    #[il2cpp("", "DifficultyTableCell", feature = "DifficultyTableCell")]
    class DifficultyTableCell: crate::HMUI::TableCell, marker = UnityObject {
        fields {
            pub _difficultyText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _bgImage: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _highlightImage: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _fillIndicator: __il::Gc<crate::GlobalNamespace::FillIndicator>,
        }
        methods {
            virtual(23) fn HighlightDidChange(transitionType: crate::HMUI::SelectableCell_TransitionType);
            ctor fn New();
            virtual(22) fn SelectionDidChange(transitionType: crate::HMUI::SelectableCell_TransitionType);
            inst fn _ctor() = ".ctor";
            inst fn get_difficultyText() -> __il::Gc<__il::Il2CppString>;
            inst fn set_difficultyText(value: __il::Gc<__il::Il2CppString>);
            inst fn set_difficultyValue(value: i32);
        }
    }
}
