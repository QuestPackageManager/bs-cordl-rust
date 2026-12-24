use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SimpleTextWithIconTableCell")]
cordl_type! {
    #[il2cpp("", "SimpleTextWithIconTableCell", feature = "SimpleTextWithIconTableCell")]
    class SimpleTextWithIconTableCell: crate::HMUI::TableCell, marker = UnityObject {
        fields {
            pub _text: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _icon: __il::Gc<crate::UnityEngine::UI::Image>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_icon() -> __il::Gc<crate::UnityEngine::UI::Image>;
            inst fn get_text() -> __il::Gc<__il::Il2CppString>;
            inst fn set_icon(value: __il::Gc<crate::UnityEngine::UI::Image>);
            inst fn set_text(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
