use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+TextureParameter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "TextureParameter", feature = "UnityEngine+Rendering+TextureParameter")]
    class TextureParameter: crate::UnityEngine::Rendering::VolumeParameter_1<__il::Gc<crate::UnityEngine::Texture>> {
        fields {
            pub dimension: crate::UnityEngine::Rendering::TextureDimension,
        }
        methods {
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_TextureDimension__cordl_bool1(value: __il::Gc<crate::UnityEngine::Texture>, dimension: crate::UnityEngine::Rendering::TextureDimension, overrideState: bool);
            ctor fn New__cordl_bool0(value: __il::Gc<crate::UnityEngine::Texture>, overrideState: bool);
            inst fn _ctor_TextureDimension__cordl_bool1(value: __il::Gc<crate::UnityEngine::Texture>, dimension: crate::UnityEngine::Rendering::TextureDimension, overrideState: bool) = ".ctor";
            inst fn _ctor__cordl_bool0(value: __il::Gc<crate::UnityEngine::Texture>, overrideState: bool) = ".ctor";
        }
    }
}
