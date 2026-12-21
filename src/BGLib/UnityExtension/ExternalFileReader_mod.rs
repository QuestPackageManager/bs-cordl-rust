use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+UnityExtension+ExternalFileReader")]
cordl_type! {
    #[il2cpp("BGLib.UnityExtension", "ExternalFileReader", feature = "BGLib+UnityExtension+ExternalFileReader")]
    class ExternalFileReader: __il::Il2CppObject {
        methods {
            static fn ExistsAsync(filePath: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
        }
    }
}
