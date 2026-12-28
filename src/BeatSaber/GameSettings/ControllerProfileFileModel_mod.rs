use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+GameSettings+ControllerProfileFileModel")]
cordl_type! {
    #[il2cpp("BeatSaber.GameSettings", "ControllerProfileFileModel", feature = "BeatSaber+GameSettings+ControllerProfileFileModel")]
    class ControllerProfileFileModel: __il::Il2CppObject {
        fields {
            pub _fileStorage: __il::Gc<crate::GlobalNamespace::IFileStorage>,
        }
        consts {
            kFileName: &'static str = "ControllerProfiles.dat";
            kStoragePreference: crate::GlobalNamespace::StoragePreference = <crate::GlobalNamespace::StoragePreference>::Cloud;
        }
        methods {
            inst fn LoadAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::BeatSaber::GameSettings::ControllerProfilesSaveData>>>;
            ctor fn New();
            inst fn SaveAsync(profileSaveDataContainer: __il::Gc<crate::BeatSaber::GameSettings::ControllerProfilesSaveData>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn _ctor() = ".ctor";
            inst fn get_fileStorage() -> __il::Gc<crate::GlobalNamespace::IFileStorage>;
        }
    }
}
