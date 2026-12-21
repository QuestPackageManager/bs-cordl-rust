use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Init+InitArguments")]
cordl_type! {
    #[il2cpp("BeatSaber.Init", "InitArguments", feature = "BeatSaber+Init+InitArguments")]
    class InitArguments: __il::Il2CppObject {
        consts {
            kAutoPlayOptionIdentifier: &'static str = "--auto_play";
            kAutoRecOptionIdentifier: &'static str = "--auto_rec";
            kCustomSettingsOptionIdentifier: &'static str = "--customSettings";
            kRecordingToolOptionIdentifier: &'static str = "--enable_recording_tool";
        }
    }
}
