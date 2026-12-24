use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ColorSchemeTableCell")]
cordl_type! {
    #[il2cpp("", "ColorSchemeTableCell", feature = "ColorSchemeTableCell")]
    class ColorSchemeTableCell: crate::HMUI::TableCell, marker = UnityObject {
        fields {
            pub _text: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _colorSchemeView: __il::Gc<crate::GlobalNamespace::ColorSchemeView>,
            pub _editIcon: __il::Gc<crate::UnityEngine::UI::Image>,
        }
        methods {
            ctor fn New();
            inst fn SetColors(saberAColor: crate::UnityEngine::Color, saberBColor: crate::UnityEngine::Color, environment0Color: crate::UnityEngine::Color, environment1Color: crate::UnityEngine::Color, environmentColor0Boost: crate::UnityEngine::Color, environmentColor1Boost: crate::UnityEngine::Color, obstacleColor: crate::UnityEngine::Color);
            inst fn _ctor() = ".ctor";
            inst fn get_text() -> __il::Gc<__il::Il2CppString>;
            inst fn set_showEditIcon(value: bool);
            inst fn set_text(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
