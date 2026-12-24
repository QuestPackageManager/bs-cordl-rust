use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SimpleTextTableCell")]
cordl_type! {
    #[il2cpp("", "SimpleTextTableCell", feature = "SimpleTextTableCell")]
    class SimpleTextTableCell: crate::HMUI::TableCell, marker = UnityObject {
        fields {
            pub _text: __il::Gc<crate::TMPro::TextMeshProUGUI>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_text() -> __il::Gc<__il::Il2CppString>;
            inst fn set_text(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
