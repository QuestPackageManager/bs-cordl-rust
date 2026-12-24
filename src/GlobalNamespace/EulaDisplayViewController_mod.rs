use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EulaDisplayViewController")]
cordl_type! {
    #[il2cpp("", "EulaDisplayViewController", feature = "EulaDisplayViewController")]
    class EulaDisplayViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _textPageScrollView: __il::Gc<crate::HMUI::TextPageScrollView>,
            pub _localizedTextAsset: __il::Gc<crate::GlobalNamespace::LocalizedTextAsset>,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
