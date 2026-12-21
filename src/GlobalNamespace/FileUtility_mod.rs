use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FileUtility")]
cordl_type! {
    #[il2cpp("", "FileUtility", feature = "FileUtility")]
    class FileUtility: __il::Il2CppObject {
        methods {
            static fn GetPlatformPersistentDataPath(local: bool) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
