use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IPosesSerializer")]
cordl_type! {
    #[il2cpp("", "IPosesSerializer", feature = "IPosesSerializer")]
    interface IPosesSerializer, contract = IPosesSerializer_Methods {
        methods {
            virtual(2) fn LoadRecording(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::PosesRecordingData>;
            virtual(4) fn RecordingCanBeCreated(path: __il::Gc<__il::Il2CppString>) -> bool;
            virtual(3) fn RecordingExists(path: __il::Gc<__il::Il2CppString>) -> bool;
            virtual(1) fn SaveRecording(path: __il::Gc<__il::Il2CppString>, data: __il::Gc<crate::GlobalNamespace::PosesRecordingData>, saveToOldFormat: bool);
            virtual(0) fn SaveToOldFormat(path: __il::Gc<__il::Il2CppString>, data: __il::Gc<crate::GlobalNamespace::PosesRecordingData>);
        }
    }
}
