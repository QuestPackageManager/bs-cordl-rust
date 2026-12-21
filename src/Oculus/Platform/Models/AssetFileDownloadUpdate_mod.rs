use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+AssetFileDownloadUpdate")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "AssetFileDownloadUpdate", feature = "Oculus+Platform+Models+AssetFileDownloadUpdate")]
    class AssetFileDownloadUpdate: __il::Il2CppObject {
        fields {
            pub AssetFileId: u64,
            pub AssetId: u64,
            pub BytesTotal: u64,
            pub BytesTransferred: i64,
            pub Completed: bool,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
