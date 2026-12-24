use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LicensesDisplayViewController")]
cordl_type! {
    #[il2cpp("", "LicensesDisplayViewController", feature = "LicensesDisplayViewController")]
    class LicensesDisplayViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _textPageScrollView: __il::Gc<crate::HMUI::TextPageScrollView>,
            pub _textAsset: __il::Gc<crate::UnityEngine::TextAsset>,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
