use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RecordingToolConfigViewController")]
cordl_type! {
    #[il2cpp("", "RecordingToolConfigViewController", feature = "RecordingToolConfigViewController")]
    class RecordingToolConfigViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _textPageScrollView: __il::Gc<crate::HMUI::TextPageScrollView>,
            pub _recordingToolManager: __il::Gc<crate::GlobalNamespace::RecordingToolManager>,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
