use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Experimental+Rendering+TextureCreationFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.Experimental.Rendering", "TextureCreationFlags")]
    enum TextureCreationFlags: i32 {
        Crunch = 64i32,
        DontInitializePixels = 4i32,
        DontUploadUponCreate = 1024i32,
        IgnoreMipmapLimit = 2048i32,
        MipChain = 1i32,
        None = 0i32,
    }
}
