use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RecordingToolSettingsViewController")]
cordl_type! {
    #[il2cpp("", "RecordingToolSettingsViewController", feature = "RecordingToolSettingsViewController")]
    class RecordingToolSettingsViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _continueButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _textPageScrollView: __il::Gc<crate::HMUI::TextPageScrollView>,
            pub _recordingToolManager: __il::Gc<crate::GlobalNamespace::RecordingToolManager>,
            pub didFinishEvent: __il::Gc<crate::System::Action>,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            ctor fn New();
            inst fn _DidActivate_b__6_0() = "<DidActivate>b__6_0";
            inst fn _ctor() = ".ctor";
            inst fn add_didFinishEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_didFinishEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
