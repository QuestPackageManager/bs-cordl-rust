use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+TitleViewController")]
cordl_type! {
    #[il2cpp("HMUI", "TitleViewController", feature = "HMUI+TitleViewController")]
    class TitleViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _text: __il::Gc<crate::TMPro::TextMeshProUGUI>,
        }
        methods {
            ctor fn New();
            inst fn SetText(text: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
        }
    }
}
