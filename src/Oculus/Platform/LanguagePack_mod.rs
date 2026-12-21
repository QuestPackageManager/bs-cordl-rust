use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+LanguagePack")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "LanguagePack", feature = "Oculus+Platform+LanguagePack")]
    class LanguagePack: __il::Il2CppObject {
        methods {
            static fn GetCurrent() -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::AssetDetails>>>;
            static fn SetCurrent(tag: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::AssetFileDownloadResult>>>;
        }
    }
}
