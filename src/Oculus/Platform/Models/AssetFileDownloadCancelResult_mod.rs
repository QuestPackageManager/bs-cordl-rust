use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+AssetFileDownloadCancelResult")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "AssetFileDownloadCancelResult", feature = "Oculus+Platform+Models+AssetFileDownloadCancelResult")]
    class AssetFileDownloadCancelResult: __il::Il2CppObject {
        fields {
            pub AssetFileId: u64,
            pub AssetId: u64,
            pub Filepath: __il::Gc<__il::Il2CppString>,
            pub Success: bool,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
