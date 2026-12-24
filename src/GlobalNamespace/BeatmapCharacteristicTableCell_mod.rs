use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapCharacteristicTableCell")]
cordl_type! {
    #[il2cpp("", "BeatmapCharacteristicTableCell", feature = "BeatmapCharacteristicTableCell")]
    class BeatmapCharacteristicTableCell: crate::HMUI::TableCell, marker = UnityObject {
        fields {
            pub _nameText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _iconImage: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _bgImage: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _selectionImage: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _bgNormalColor: crate::UnityEngine::Color,
            pub _bgHighlightColor: crate::UnityEngine::Color,
        }
        methods {
            virtual(23) fn HighlightDidChange(transitionType: crate::HMUI::SelectableCell_TransitionType);
            ctor fn New();
            inst fn RefreshVisuals();
            virtual(22) fn SelectionDidChange(transitionType: crate::HMUI::SelectableCell_TransitionType);
            inst fn SetData(beatmapCharacteristicCollection: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicCollection>, beatmapCharacteristic: crate::GlobalNamespace::BeatmapCharacteristic);
            inst fn _ctor() = ".ctor";
        }
    }
}
