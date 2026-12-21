use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+AssetDetails")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "AssetDetails", feature = "Oculus+Platform+Models+AssetDetails")]
    class AssetDetails: __il::Il2CppObject {
        fields {
            pub AssetId: u64,
            pub AssetType: __il::Gc<__il::Il2CppString>,
            pub DownloadStatus: __il::Gc<__il::Il2CppString>,
            pub Filepath: __il::Gc<__il::Il2CppString>,
            pub IapStatus: __il::Gc<__il::Il2CppString>,
            pub LanguageOptional: __il::Gc<crate::Oculus::Platform::Models::LanguagePackInfo>,
            pub Language: __il::Gc<crate::Oculus::Platform::Models::LanguagePackInfo>,
            pub Metadata: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
