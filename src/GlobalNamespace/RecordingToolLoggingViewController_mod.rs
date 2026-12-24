use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RecordingToolLoggingViewController")]
cordl_type! {
    #[il2cpp("", "RecordingToolLoggingViewController", feature = "RecordingToolLoggingViewController")]
    class RecordingToolLoggingViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _textPageScrollView: __il::Gc<crate::HMUI::TextPageScrollView>,
            pub _listLogger: __il::Gc<crate::GlobalNamespace::ListLogger>,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
