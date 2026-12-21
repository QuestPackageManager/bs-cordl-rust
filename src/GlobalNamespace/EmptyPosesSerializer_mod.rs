use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EmptyPosesSerializer")]
cordl_type! {
    #[il2cpp("", "EmptyPosesSerializer", feature = "EmptyPosesSerializer")]
    class EmptyPosesSerializer: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IPosesSerializer,
        }
        methods {
            inst fn LoadRecording(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::PosesRecordingData>;
            ctor fn New();
            inst fn RecordingCanBeCreated(path: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn RecordingExists(path: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn SaveRecording(path: __il::Gc<__il::Il2CppString>, data: __il::Gc<crate::GlobalNamespace::PosesRecordingData>, saveToOldFormat: bool);
            inst fn SaveToOldFormat(path: __il::Gc<__il::Il2CppString>, data: __il::Gc<crate::GlobalNamespace::PosesRecordingData>);
            inst fn _ctor() = ".ctor";
        }
    }
}
