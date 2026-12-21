use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Networking+DownloadedTextureParams")]
cordl_type! {
    #[il2cpp("UnityEngine.Networking", "DownloadedTextureParams", feature = "UnityEngine+Networking+DownloadedTextureParams")]
    struct DownloadedTextureParams {
        fields {
            pub flags: crate::UnityEngine::Networking::DownloadedTextureFlags,
            pub mipmapCount: i32,
        }
        methods {
            inst fn SetFlags(flgs: crate::UnityEngine::Networking::DownloadedTextureFlags, add: bool);
            static fn get_Default() -> crate::UnityEngine::Networking::DownloadedTextureParams;
            inst fn set_readable(value: bool);
        }
    }
}
