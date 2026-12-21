use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+AssetFileDownloadResult")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "AssetFileDownloadResult", feature = "Oculus+Platform+Models+AssetFileDownloadResult")]
    class AssetFileDownloadResult: __il::Il2CppObject {
        fields {
            pub AssetId: u64,
            pub Filepath: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
