use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PosesSerializer")]
cordl_type! {
    #[il2cpp("", "PosesSerializer", feature = "PosesSerializer")]
    class PosesSerializer: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IPosesSerializer,
        }
        fields {
            pub _logger: __il::Gc<crate::GlobalNamespace::IBeatSaberLogger>,
            pub _recordingConverter: __il::Gc<crate::GlobalNamespace::RecordingConverter>,
        }
        consts {
            kDataFileName: &'static str = "Data.rcd";
            kInfoFileName: &'static str = "Info.json";
        }
        methods {
            inst fn LoadDataFile(filePath: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::PosesRecordingData_TransformsKeyframe>>>;
            inst fn LoadInfoFile(filePath: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::PosesRecordingInfoSaveData>;
            inst fn LoadRecording(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::PosesRecordingData>;
            inst fn LoadRecordingFromDirectory(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::PosesRecordingData>;
            ctor fn New(logger: __il::Gc<crate::GlobalNamespace::IBeatSaberLogger>);
            inst fn RecordingCanBeCreated(path: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn RecordingExists(path: __il::Gc<__il::Il2CppString>) -> bool;
            static fn SaveDataFile(filePath: __il::Gc<__il::Il2CppString>, data: __il::Gc<crate::GlobalNamespace::PosesRecordingData>);
            static fn SaveInfoFile(filePath: __il::Gc<__il::Il2CppString>, data: __il::Gc<crate::GlobalNamespace::PosesRecordingData>);
            inst fn SaveRecording(path: __il::Gc<__il::Il2CppString>, data: __il::Gc<crate::GlobalNamespace::PosesRecordingData>, saveToOldFormat: bool);
            inst fn SaveRecordingIntoDirectory(path: __il::Gc<__il::Il2CppString>, data: __il::Gc<crate::GlobalNamespace::PosesRecordingData>);
            inst fn SaveToOldFormat(path: __il::Gc<__il::Il2CppString>, data: __il::Gc<crate::GlobalNamespace::PosesRecordingData>);
            inst fn _ctor(logger: __il::Gc<crate::GlobalNamespace::IBeatSaberLogger>) = ".ctor";
        }
    }
}
