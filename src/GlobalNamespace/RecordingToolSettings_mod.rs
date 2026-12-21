use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RecordingToolSettings")]
cordl_type! {
    #[il2cpp("", "RecordingToolSettings", feature = "RecordingToolSettings")]
    class RecordingToolSettings: __il::Il2CppObject {
        fields {
            pub recordingSettings: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::RecordingSettings>>>,
        }
        methods {
            ctor fn New(recordingSettings: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::RecordingSettings>>>);
            inst fn _ctor(recordingSettings: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::RecordingSettings>>>) = ".ctor";
        }
    }
}
