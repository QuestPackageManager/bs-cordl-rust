use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Texture2DAtlas")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "Texture2DAtlas", feature = "UnityEngine+Rendering+Texture2DAtlas")]
    class Texture2DAtlas: __il::Il2CppObject {
        fields {
            pub m_AtlasTexture: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_Width: i32,
            pub m_Height: i32,
            pub m_Format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat,
            pub m_UseMipMaps: bool,
            pub m_IsAtlasTextureOwner: bool,
            pub m_AtlasAllocator: __il::Gc<crate::UnityEngine::Rendering::AtlasAllocator>,
            pub m_AllocationCache: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, crate::System::ValueTuple_2<crate::UnityEngine::Vector4, crate::UnityEngine::Vector2Int>>>,
            pub m_IsGPUTextureUpToDate: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, i32>>,
            pub m_TextureHashes: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, i32>>,
        }
        consts {
            kGPUTexInvalid: i32 = 0i32;
            kGPUTexValidMip0: i32 = 1i32;
            kGPUTexValidMipAll: i32 = 2i32;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Texture2DAtlas+BlitType")]
            pub BlitType = crate::UnityEngine::Rendering::Texture2DAtlas_BlitType;
        }
        methods {
            virtual(12) fn AddTexture(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, scaleOffset: __il::ByRefMut<crate::UnityEngine::Vector4>, texture: __il::Gc<crate::UnityEngine::Texture>) -> bool;
            virtual(7) fn AllocateTexture(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, scaleOffset: __il::ByRefMut<crate::UnityEngine::Vector4>, texture: __il::Gc<crate::UnityEngine::Texture>, width: i32, height: i32, overrideInstanceID: i32) -> bool;
            inst fn AllocateTextureWithoutBlit_Texture0(texture: __il::Gc<crate::UnityEngine::Texture>, width: i32, height: i32, scaleOffset: __il::ByRefMut<crate::UnityEngine::Vector4>) -> bool = "AllocateTextureWithoutBlit";
            virtual(8) fn AllocateTextureWithoutBlit_i32_1(instanceId: i32, width: i32, height: i32, scaleOffset: __il::ByRefMut<crate::UnityEngine::Vector4>) -> bool = "AllocateTextureWithoutBlit";
            inst fn Blit2DTexture(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, scaleOffset: crate::UnityEngine::Vector4, texture: __il::Gc<crate::UnityEngine::Texture>, sourceScaleOffset: crate::UnityEngine::Vector4, blitMips: bool, blitType: crate::UnityEngine::Rendering::Texture2DAtlas_BlitType);
            virtual(6) fn BlitCubeTexture2D(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, scaleOffset: crate::UnityEngine::Vector4, texture: __il::Gc<crate::UnityEngine::Texture>, blitMips: bool, overrideInstanceID: i32);
            virtual(5) fn BlitOctahedralTexture(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, scaleOffset: crate::UnityEngine::Vector4, texture: __il::Gc<crate::UnityEngine::Texture>, sourceScaleOffset: crate::UnityEngine::Vector4, blitMips: bool, overrideInstanceID: i32);
            virtual(4) fn BlitTexture(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, scaleOffset: crate::UnityEngine::Vector4, texture: __il::Gc<crate::UnityEngine::Texture>, sourceScaleOffset: crate::UnityEngine::Vector4, blitMips: bool, overrideInstanceID: i32);
            inst fn ClearTarget(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            inst fn EnsureTextureSlot(isUploadNeeded: __il::ByRefMut<bool>, scaleBias: __il::ByRefMut<crate::UnityEngine::Vector4>, key: i32, width: i32, height: i32) -> bool;
            inst fn GetCachedTextureSize(id: i32) -> crate::UnityEngine::Vector2Int;
            inst fn GetTextureHash(textureA: __il::Gc<crate::UnityEngine::Texture>, textureB: __il::Gc<crate::UnityEngine::Texture>) -> i32;
            inst fn GetTextureID_Texture0(texture: __il::Gc<crate::UnityEngine::Texture>) -> i32 = "GetTextureID";
            inst fn GetTextureID_Texture1(textureA: __il::Gc<crate::UnityEngine::Texture>, textureB: __il::Gc<crate::UnityEngine::Texture>) -> i32 = "GetTextureID";
            inst fn GetTextureMipmapCount(width: i32, height: i32) -> i32;
            inst fn Is2D(texture: __il::Gc<crate::UnityEngine::Texture>) -> bool;
            inst fn IsCached_Texture1(scaleOffset: __il::ByRefMut<crate::UnityEngine::Vector4>, texture: __il::Gc<crate::UnityEngine::Texture>) -> bool = "IsCached";
            inst fn IsCached_Texture_Texture0(scaleOffset: __il::ByRefMut<crate::UnityEngine::Vector4>, textureA: __il::Gc<crate::UnityEngine::Texture>, textureB: __il::Gc<crate::UnityEngine::Texture>) -> bool = "IsCached";
            inst fn IsCached_i32_2(scaleOffset: __il::ByRefMut<crate::UnityEngine::Vector4>, id: i32) -> bool = "IsCached";
            inst fn IsSingleChannelBlit(source: __il::Gc<crate::UnityEngine::Texture>, destination: __il::Gc<crate::UnityEngine::Texture>) -> bool;
            inst fn MarkGPUTextureInvalid(instanceId: i32);
            inst fn MarkGPUTextureValid(instanceId: i32, mipAreValid: bool);
            virtual(11) fn NeedsUpdate_Texture_Texture__cordl_bool2(textureA: __il::Gc<crate::UnityEngine::Texture>, textureB: __il::Gc<crate::UnityEngine::Texture>, needMips: bool) -> bool = "NeedsUpdate";
            virtual(9) fn NeedsUpdate_Texture__cordl_bool0(texture: __il::Gc<crate::UnityEngine::Texture>, needMips: bool) -> bool = "NeedsUpdate";
            virtual(10) fn NeedsUpdate_i32_i32__cordl_bool1(id: i32, updateCount: i32, needMips: bool) -> bool = "NeedsUpdate";
            ctor fn New(width: i32, height: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, filterMode: crate::UnityEngine::FilterMode, powerOfTwoPadding: bool, name: __il::Gc<__il::Il2CppString>, useMipMap: bool);
            inst fn Release();
            inst fn ResetAllocator();
            virtual(14) fn UpdateTexture_ByRefMut__cordl_bool__cordl_bool1(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, texture: __il::Gc<crate::UnityEngine::Texture>, scaleOffset: __il::ByRefMut<crate::UnityEngine::Vector4>, updateIfNeeded: bool, blitMips: bool) -> bool = "UpdateTexture";
            virtual(13) fn UpdateTexture_Texture_ByRefMut_Vector4__cordl_bool__cordl_bool0(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, oldTexture: __il::Gc<crate::UnityEngine::Texture>, newTexture: __il::Gc<crate::UnityEngine::Texture>, scaleOffset: __il::ByRefMut<crate::UnityEngine::Vector4>, sourceScaleOffset: crate::UnityEngine::Vector4, updateIfNeeded: bool, blitMips: bool) -> bool = "UpdateTexture";
            inst fn _ctor(width: i32, height: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, filterMode: crate::UnityEngine::FilterMode, powerOfTwoPadding: bool, name: __il::Gc<__il::Il2CppString>, useMipMap: bool) = ".ctor";
            inst fn get_AtlasTexture() -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
            static fn get_maxMipLevelPadding() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Texture2DAtlas+BlitType")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "Texture2DAtlas/BlitType")]
    enum Texture2DAtlas_BlitType: i32 {
        CubeTo2DOctahedral = 1i32,
        CubeTo2DOctahedralSingleChannel = 3i32,
        Default = 0i32,
        SingleChannel = 2i32,
    }
}
