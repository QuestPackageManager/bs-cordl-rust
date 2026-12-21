use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ServerAppVersionFileManager")]
cordl_type! {
    #[il2cpp("", "ServerAppVersionFileManager", feature = "ServerAppVersionFileManager")]
    class ServerAppVersionFileManager: __il::Il2CppObject {
        consts {
            kFileName: &'static str = "app_version.txt";
        }
        methods {
            static fn BuildFilePath(directoryPath: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            static fn ReadAppVersion(directoryPath: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn WriteAppVersion(directoryPath: __il::Gc<__il::Il2CppString>, appVersion: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
        }
    }
}
