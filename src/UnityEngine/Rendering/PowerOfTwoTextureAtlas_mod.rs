use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+PowerOfTwoTextureAtlas")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "PowerOfTwoTextureAtlas", feature = "UnityEngine+Rendering+PowerOfTwoTextureAtlas")]
    class PowerOfTwoTextureAtlas: crate::UnityEngine::Rendering::Texture2DAtlas {
        fields {
            pub m_MipPadding: i32,
            pub m_RequestedTextures: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, crate::UnityEngine::Vector2Int>>,
        }
        consts {
            k_MipmapFactorApprox: f32 = 1.33f32;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+PowerOfTwoTextureAtlas+BlitType")]
            pub BlitType = crate::UnityEngine::Rendering::PowerOfTwoTextureAtlas_BlitType;
        }
        methods {
            virtual(7) fn AllocateTexture(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, scaleOffset: __il::ByRefMut<crate::UnityEngine::Vector4>, texture: __il::Gc<crate::UnityEngine::Texture>, width: i32, height: i32, overrideInstanceID: i32) -> bool;
            inst fn Blit2DTexture(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, scaleOffset: crate::UnityEngine::Vector4, texture: __il::Gc<crate::UnityEngine::Texture>, sourceScaleOffset: crate::UnityEngine::Vector4, blitMips: bool, blitType: crate::UnityEngine::Rendering::PowerOfTwoTextureAtlas_BlitType);
            virtual(5) fn BlitOctahedralTexture(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, scaleOffset: crate::UnityEngine::Vector4, texture: __il::Gc<crate::UnityEngine::Texture>, sourceScaleOffset: crate::UnityEngine::Vector4, blitMips: bool, overrideInstanceID: i32);
            inst fn BlitOctahedralTextureMultiply(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, scaleOffset: crate::UnityEngine::Vector4, texture: __il::Gc<crate::UnityEngine::Texture>, sourceScaleOffset: crate::UnityEngine::Vector4, blitMips: bool, overrideInstanceID: i32);
            virtual(4) fn BlitTexture(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, scaleOffset: crate::UnityEngine::Vector4, texture: __il::Gc<crate::UnityEngine::Texture>, sourceScaleOffset: crate::UnityEngine::Vector4, blitMips: bool, overrideInstanceID: i32);
            inst fn BlitTextureMultiply(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, scaleOffset: crate::UnityEngine::Vector4, texture: __il::Gc<crate::UnityEngine::Texture>, sourceScaleOffset: crate::UnityEngine::Vector4, blitMips: bool, overrideInstanceID: i32);
            static fn GetApproxCacheSizeInByte(nbElement: i32, resolution: i32, hasMipmap: bool, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat) -> i64;
            static fn GetMaxCacheSizeForWeightInByte(weight: i32, hasMipmap: bool, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat) -> i32;
            static fn GetPayloadScaleOffset_ByRef_ByRef1(textureSize: __il::ByRef<crate::UnityEngine::Vector2>, paddingSize: __il::ByRef<crate::UnityEngine::Vector2>, scaleOffset: __il::ByRef<crate::UnityEngine::Vector4>) -> crate::UnityEngine::Vector4 = "GetPayloadScaleOffset";
            inst fn GetPayloadScaleOffset_Texture0(texture: __il::Gc<crate::UnityEngine::Texture>, scaleOffset: __il::ByRef<crate::UnityEngine::Vector4>) -> crate::UnityEngine::Vector4 = "GetPayloadScaleOffset";
            inst fn GetPowerOfTwoTextureSize(texture: __il::Gc<crate::UnityEngine::Texture>) -> crate::UnityEngine::Vector2;
            inst fn GetTexturePadding() -> i32;
            ctor fn New(_cordl_size: i32, mipPadding: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, filterMode: crate::UnityEngine::FilterMode, name: __il::Gc<__il::Il2CppString>, useMipMap: bool);
            inst fn RelayoutEntries() -> bool;
            inst fn ReserveSpace_Texture0(texture: __il::Gc<crate::UnityEngine::Texture>) -> bool = "ReserveSpace";
            inst fn ReserveSpace_Texture_Texture_i32_i32_2(textureA: __il::Gc<crate::UnityEngine::Texture>, textureB: __il::Gc<crate::UnityEngine::Texture>, width: i32, height: i32) -> bool = "ReserveSpace";
            inst fn ReserveSpace_Texture_i32_i32_1(texture: __il::Gc<crate::UnityEngine::Texture>, width: i32, height: i32) -> bool = "ReserveSpace";
            inst fn ReserveSpace_i32_i32_i32_3(id: i32, width: i32, height: i32) -> bool = "ReserveSpace";
            inst fn ResetRequestedTexture();
            inst fn TextureSizeToPowerOfTwo(texture: __il::Gc<crate::UnityEngine::Texture>, width: __il::ByRefMut<i32>, height: __il::ByRefMut<i32>);
            inst fn _ctor(_cordl_size: i32, mipPadding: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, filterMode: crate::UnityEngine::FilterMode, name: __il::Gc<__il::Il2CppString>, useMipMap: bool) = ".ctor";
            inst fn get_mipPadding() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+PowerOfTwoTextureAtlas+BlitType")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "PowerOfTwoTextureAtlas/BlitType")]
    enum PowerOfTwoTextureAtlas_BlitType: i32 {
        OctahedralPadding = 2i32,
        OctahedralPaddingMultiply = 3i32,
        Padding = 0i32,
        PaddingMultiply = 1i32,
    }
}
