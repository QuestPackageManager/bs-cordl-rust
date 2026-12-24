use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+TextPageScrollView")]
cordl_type! {
    #[il2cpp("HMUI", "TextPageScrollView", feature = "HMUI+TextPageScrollView")]
    class TextPageScrollView: crate::HMUI::ScrollView, marker = UnityObject {
        fields {
            pub _text: __il::Gc<crate::TMPro::TextMeshProUGUI>,
        }
        methods {
            inst fn AddText(text: __il::Gc<__il::Il2CppString>);
            ctor fn New();
            inst fn SetText(text: __il::Gc<__il::Il2CppString>);
            inst fn UpdateMeshes();
            inst fn _ctor() = ".ctor";
        }
    }
}
