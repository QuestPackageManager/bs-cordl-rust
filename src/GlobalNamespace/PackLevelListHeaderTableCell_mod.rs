use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PackLevelListHeaderTableCell")]
cordl_type! {
    #[il2cpp("", "PackLevelListHeaderTableCell", feature = "PackLevelListHeaderTableCell")]
    class PackLevelListHeaderTableCell: crate::HMUI::TableCell {
        fields {
            pub _selectedHighlightElementsColor: crate::UnityEngine::Color,
            pub _text: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _bgImage: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _highlightImage: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _arrowImage: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _cancellationTokenSource: __il::Gc<crate::System::Threading::CancellationTokenSource>,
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
