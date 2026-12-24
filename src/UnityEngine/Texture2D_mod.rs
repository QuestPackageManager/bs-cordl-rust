use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Texture2D")]
cordl_type! {
    #[il2cpp("UnityEngine", "Texture2D", feature = "UnityEngine+Texture2D")]
    class Texture2D: crate::UnityEngine::Texture, marker = UnityObject {
        consts {
            streamingMipmapsPriorityMax: i32 = 127i32;
            streamingMipmapsPriorityMin: i32 = -128i32;
        }
        types {
            #[cfg(feature = "UnityEngine+Texture2D+EXRFlags")]
            pub EXRFlags = crate::UnityEngine::Texture2D_EXRFlags;
        }
        methods {
            inst fn ApplyImpl(updateMipmaps: bool, makeNoLongerReadable: bool);
            static fn ApplyImpl_Injected(_unity_self: crate::System::IntPtr, updateMipmaps: bool, makeNoLongerReadable: bool);
            inst fn Apply_2() = "Apply";
            inst fn Apply__cordl_bool1(updateMipmaps: bool) = "Apply";
            inst fn Apply__cordl_bool__cordl_bool0(updateMipmaps: bool, makeNoLongerReadable: bool) = "Apply";
            inst fn ClearMinimumMipmapLevel();
            static fn ClearMinimumMipmapLevel_Injected(_unity_self: crate::System::IntPtr);
            inst fn ClearRequestedMipmapLevel();
            static fn ClearRequestedMipmapLevel_Injected(_unity_self: crate::System::IntPtr);
            inst fn Compress(highQuality: bool);
            static fn Compress_Injected(_unity_self: crate::System::IntPtr, highQuality: bool);
            inst fn CopyPixels_Full(src: __il::Gc<crate::UnityEngine::Texture>);
            static fn CopyPixels_Full_Injected(_unity_self: crate::System::IntPtr, src: crate::System::IntPtr);
            inst fn CopyPixels_Region(src: __il::Gc<crate::UnityEngine::Texture>, srcElement: i32, srcMip: i32, srcX: i32, srcY: i32, srcWidth: i32, srcHeight: i32, dstMip: i32, dstX: i32, dstY: i32);
            static fn CopyPixels_Region_Injected(_unity_self: crate::System::IntPtr, src: crate::System::IntPtr, srcElement: i32, srcMip: i32, srcX: i32, srcY: i32, srcWidth: i32, srcHeight: i32, dstMip: i32, dstX: i32, dstY: i32);
            inst fn CopyPixels_Slice(src: __il::Gc<crate::UnityEngine::Texture>, srcElement: i32, srcMip: i32, dstMip: i32);
            static fn CopyPixels_Slice_Injected(_unity_self: crate::System::IntPtr, src: crate::System::IntPtr, srcElement: i32, srcMip: i32, dstMip: i32);
            inst fn CopyPixels_Texture0(src: __il::Gc<crate::UnityEngine::Texture>) = "CopyPixels";
            inst fn CopyPixels_i32_i32_i32_1(src: __il::Gc<crate::UnityEngine::Texture>, srcElement: i32, srcMip: i32, dstMip: i32) = "CopyPixels";
            inst fn CopyPixels_i32_i32_i32_i32_i32_i32_i32_i32_i32_2(src: __il::Gc<crate::UnityEngine::Texture>, srcElement: i32, srcMip: i32, srcX: i32, srcY: i32, srcWidth: i32, srcHeight: i32, dstMip: i32, dstX: i32, dstY: i32) = "CopyPixels";
            static fn CreateExternalTexture(width: i32, height: i32, format: crate::UnityEngine::TextureFormat, mipChain: bool, linear: bool, nativeTex: crate::System::IntPtr) -> __il::Gc<crate::UnityEngine::Texture2D>;
            static fn GenerateAtlas(sizes: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>>, padding: i32, atlasSize: i32, results: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rect>>) -> bool;
            static fn GenerateAtlasImpl(sizes: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>>, padding: i32, atlasSize: i32, rect: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rect>>);
            static fn GenerateAtlasImpl_Injected(sizes: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, padding: i32, atlasSize: i32, rect: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableArrayWrapper>);
            inst fn GetImageDataSize() -> u64;
            static fn GetImageDataSize_Injected(_unity_self: crate::System::IntPtr) -> u64;
            inst fn GetPixelBilinearImpl(image: i32, mip: i32, u: f32, v: f32) -> crate::UnityEngine::Color;
            static fn GetPixelBilinearImpl_Injected(_unity_self: crate::System::IntPtr, image: i32, mip: i32, u: f32, v: f32, ret: __il::ByRefMut<crate::UnityEngine::Color>);
            inst fn GetPixelBilinear_f32_f32_0(u: f32, v: f32) -> crate::UnityEngine::Color = "GetPixelBilinear";
            inst fn GetPixelBilinear_i32_1(u: f32, v: f32, mipLevel: i32) -> crate::UnityEngine::Color = "GetPixelBilinear";
            inst fn GetPixelData<T>(mipLevel: i32) -> crate::Unity::Collections::NativeArray_1<T>;
            inst fn GetPixelImpl(image: i32, mip: i32, x: i32, y: i32) -> crate::UnityEngine::Color;
            static fn GetPixelImpl_Injected(_unity_self: crate::System::IntPtr, image: i32, mip: i32, x: i32, y: i32, ret: __il::ByRefMut<crate::UnityEngine::Color>);
            inst fn GetPixel_i32_1(x: i32, y: i32, mipLevel: i32) -> crate::UnityEngine::Color = "GetPixel";
            inst fn GetPixel_i32_i32_0(x: i32, y: i32) -> crate::UnityEngine::Color = "GetPixel";
            inst fn GetPixels32_1() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color32>> = "GetPixels32";
            static fn GetPixels32_Injected(_unity_self: crate::System::IntPtr, miplevel: i32) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color32>>;
            inst fn GetPixels32_i32_0(miplevel: i32) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color32>> = "GetPixels32";
            inst fn GetPixels_3() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>> = "GetPixels";
            static fn GetPixels_Injected(_unity_self: crate::System::IntPtr, x: i32, y: i32, blockWidth: i32, blockHeight: i32, miplevel: i32) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>;
            inst fn GetPixels_i32_2(miplevel: i32) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>> = "GetPixels";
            inst fn GetPixels_i32_i32_i32_i32_1(x: i32, y: i32, blockWidth: i32, blockHeight: i32) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>> = "GetPixels";
            inst fn GetPixels_i32_i32_i32_i32_i32_0(x: i32, y: i32, blockWidth: i32, blockHeight: i32, miplevel: i32) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>> = "GetPixels";
            inst fn GetRawTextureData_0() -> __il::Gc<__il::Il2CppArray<u8>> = "GetRawTextureData";
            inst fn GetRawTextureData_1<T>() -> crate::Unity::Collections::NativeArray_1<T> = "GetRawTextureData";
            static fn GetRawTextureData_Injected(_unity_self: crate::System::IntPtr) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetWritableImageData(frame: i32) -> crate::System::IntPtr;
            static fn GetWritableImageData_Injected(_unity_self: crate::System::IntPtr, frame: i32) -> crate::System::IntPtr;
            inst fn IgnoreMipmapLimit() -> bool;
            static fn IgnoreMipmapLimit_Injected(_unity_self: crate::System::IntPtr) -> bool;
            static fn Internal_Create(mono: __il::Gc<crate::UnityEngine::Texture2D>, w: i32, h: i32, mipCount: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, colorSpace: crate::UnityEngine::TextureColorSpace, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags, nativeTex: crate::System::IntPtr, ignoreMipmapLimit: bool, mipmapLimitGroupName: __il::Gc<__il::Il2CppString>);
            static fn Internal_CreateEmptyImpl(mono: __il::Gc<crate::UnityEngine::Texture2D>) -> bool;
            static fn Internal_CreateImpl(mono: __il::Gc<crate::UnityEngine::Texture2D>, w: i32, h: i32, mipCount: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, colorSpace: crate::UnityEngine::TextureColorSpace, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags, nativeTex: crate::System::IntPtr, ignoreMipmapLimit: bool, mipmapLimitGroupName: __il::Gc<__il::Il2CppString>) -> bool;
            static fn Internal_CreateImpl_Injected(mono: __il::Gc<crate::UnityEngine::Texture2D>, w: i32, h: i32, mipCount: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, colorSpace: crate::UnityEngine::TextureColorSpace, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags, nativeTex: crate::System::IntPtr, ignoreMipmapLimit: bool, mipmapLimitGroupName: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> bool;
            inst fn IsRequestedMipmapLevelLoaded() -> bool;
            static fn IsRequestedMipmapLevelLoaded_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn LoadRawTextureDataImpl(data: crate::System::IntPtr, _cordl_size: u64) -> bool;
            inst fn LoadRawTextureDataImplArray(data: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            static fn LoadRawTextureDataImplArray_Injected(_unity_self: crate::System::IntPtr, data: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> bool;
            static fn LoadRawTextureDataImpl_Injected(_unity_self: crate::System::IntPtr, data: crate::System::IntPtr, _cordl_size: u64) -> bool;
            inst fn LoadRawTextureData_Il2CppArray1(data: __il::Gc<__il::Il2CppArray<u8>>) = "LoadRawTextureData";
            inst fn LoadRawTextureData_IntPtr_i32_0(data: crate::System::IntPtr, _cordl_size: i32) = "LoadRawTextureData";
            inst fn LoadRawTextureData_NativeArray_1_2<T>(data: crate::Unity::Collections::NativeArray_1<T>) = "LoadRawTextureData";
            ctor fn New_DefaultFormat_TextureCreationFlags1(width: i32, height: i32, format: crate::UnityEngine::Experimental::Rendering::DefaultFormat, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags);
            ctor fn New_DefaultFormat_i32_Il2CppString_TextureCreationFlags3(width: i32, height: i32, format: crate::UnityEngine::Experimental::Rendering::DefaultFormat, mipCount: i32, mipmapLimitGroupName: __il::Gc<__il::Il2CppString>, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags);
            ctor fn New_DefaultFormat_i32_TextureCreationFlags2(width: i32, height: i32, format: crate::UnityEngine::Experimental::Rendering::DefaultFormat, mipCount: i32, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags);
            ctor fn New_DefaultFormat_i32_TextureCreationFlags_MipmapLimitDescriptor4(width: i32, height: i32, format: crate::UnityEngine::Experimental::Rendering::DefaultFormat, mipCount: i32, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags, mipmapLimitDescriptor: crate::UnityEngine::MipmapLimitDescriptor);
            ctor fn New_GraphicsFormat_TextureCreationFlags5(width: i32, height: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags);
            ctor fn New_GraphicsFormat_TextureCreationFlags_i32_IntPtr_MipmapLimitDescriptor0(width: i32, height: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags, mipCount: i32, nativeTex: crate::System::IntPtr, mipmapLimitDescriptor: crate::UnityEngine::MipmapLimitDescriptor);
            ctor fn New_GraphicsFormat_i32_Il2CppString_TextureCreationFlags7(width: i32, height: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, mipCount: i32, mipmapLimitGroupName: __il::Gc<__il::Il2CppString>, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags);
            ctor fn New_GraphicsFormat_i32_TextureCreationFlags6(width: i32, height: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, mipCount: i32, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags);
            ctor fn New_GraphicsFormat_i32_TextureCreationFlags_MipmapLimitDescriptor8(width: i32, height: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, mipCount: i32, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags, mipmapLimitDescriptor: crate::UnityEngine::MipmapLimitDescriptor);
            ctor fn New_TextureFormat__cordl_bool16(width: i32, height: i32, textureFormat: crate::UnityEngine::TextureFormat, mipChain: bool);
            ctor fn New_TextureFormat__cordl_bool__cordl_bool14(width: i32, height: i32, textureFormat: crate::UnityEngine::TextureFormat, mipChain: bool, linear: bool);
            ctor fn New_TextureFormat__cordl_bool__cordl_bool__cordl_bool15(width: i32, height: i32, textureFormat: crate::UnityEngine::TextureFormat, mipChain: bool, linear: bool, createUninitialized: bool);
            ctor fn New_TextureFormat_i32__cordl_bool10(width: i32, height: i32, textureFormat: crate::UnityEngine::TextureFormat, mipCount: i32, linear: bool);
            ctor fn New_TextureFormat_i32__cordl_bool_IntPtr__cordl_bool_MipmapLimitDescriptor9(width: i32, height: i32, textureFormat: crate::UnityEngine::TextureFormat, mipCount: i32, linear: bool, nativeTex: crate::System::IntPtr, createUninitialized: bool, mipmapLimitDescriptor: crate::UnityEngine::MipmapLimitDescriptor);
            ctor fn New_TextureFormat_i32__cordl_bool__cordl_bool11(width: i32, height: i32, textureFormat: crate::UnityEngine::TextureFormat, mipCount: i32, linear: bool, createUninitialized: bool);
            ctor fn New_TextureFormat_i32__cordl_bool__cordl_bool_MipmapLimitDescriptor12(width: i32, height: i32, textureFormat: crate::UnityEngine::TextureFormat, mipCount: i32, linear: bool, createUninitialized: bool, mipmapLimitDescriptor: crate::UnityEngine::MipmapLimitDescriptor);
            ctor fn New_TextureFormat_i32__cordl_bool__cordl_bool__cordl_bool_Il2CppString13(width: i32, height: i32, textureFormat: crate::UnityEngine::TextureFormat, mipCount: i32, linear: bool, createUninitialized: bool, ignoreMipmapLimit: bool, mipmapLimitGroupName: __il::Gc<__il::Il2CppString>);
            ctor fn New_i32_i32_17(width: i32, height: i32);
            inst fn PackTextures_Il2CppArray_i32_2(textures: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Texture2D>>>, padding: i32) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rect>> = "PackTextures";
            static fn PackTextures_Injected(_unity_self: crate::System::IntPtr, textures: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Texture2D>>>, padding: i32, maximumAtlasSize: i32, makeNoLongerReadable: bool) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rect>>;
            inst fn PackTextures_i32_1(textures: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Texture2D>>>, padding: i32, maximumAtlasSize: i32) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rect>> = "PackTextures";
            inst fn PackTextures_i32__cordl_bool0(textures: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Texture2D>>>, padding: i32, maximumAtlasSize: i32, makeNoLongerReadable: bool) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rect>> = "PackTextures";
            inst fn ReadPixelsImpl(source: crate::UnityEngine::Rect, destX: i32, destY: i32, recalculateMipMaps: bool);
            static fn ReadPixelsImpl_Injected(_unity_self: crate::System::IntPtr, source: __il::ByRef<crate::UnityEngine::Rect>, destX: i32, destY: i32, recalculateMipMaps: bool);
            inst fn ReadPixels_Rect_i32_i32_1(source: crate::UnityEngine::Rect, destX: i32, destY: i32) = "ReadPixels";
            inst fn ReadPixels__cordl_bool0(source: crate::UnityEngine::Rect, destX: i32, destY: i32, recalculateMipMaps: bool) = "ReadPixels";
            inst fn ReinitializeImpl(width: i32, height: i32) -> bool;
            static fn ReinitializeImpl_Injected(_unity_self: crate::System::IntPtr, width: i32, height: i32) -> bool;
            inst fn ReinitializeWithFormatImpl(width: i32, height: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, hasMipMap: bool) -> bool;
            static fn ReinitializeWithFormatImpl_Injected(_unity_self: crate::System::IntPtr, width: i32, height: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, hasMipMap: bool) -> bool;
            inst fn ReinitializeWithTextureFormatImpl(width: i32, height: i32, textureFormat: crate::UnityEngine::TextureFormat, hasMipMap: bool) -> bool;
            static fn ReinitializeWithTextureFormatImpl_Injected(_unity_self: crate::System::IntPtr, width: i32, height: i32, textureFormat: crate::UnityEngine::TextureFormat, hasMipMap: bool) -> bool;
            inst fn Reinitialize_GraphicsFormat__cordl_bool2(width: i32, height: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, hasMipMap: bool) -> bool = "Reinitialize";
            inst fn Reinitialize_TextureFormat__cordl_bool1(width: i32, height: i32, format: crate::UnityEngine::TextureFormat, hasMipMap: bool) -> bool = "Reinitialize";
            inst fn Reinitialize_i32_i32_0(width: i32, height: i32) -> bool = "Reinitialize";
            inst fn Resize_GraphicsFormat__cordl_bool2(width: i32, height: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, hasMipMap: bool) -> bool = "Resize";
            inst fn Resize_TextureFormat__cordl_bool1(width: i32, height: i32, format: crate::UnityEngine::TextureFormat, hasMipMap: bool) -> bool = "Resize";
            inst fn Resize_i32_i32_0(width: i32, height: i32) -> bool = "Resize";
            inst fn SetAllPixels32(colors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color32>>, miplevel: i32);
            static fn SetAllPixels32_Injected(_unity_self: crate::System::IntPtr, colors: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, miplevel: i32);
            inst fn SetBlockOfPixels32(x: i32, y: i32, blockWidth: i32, blockHeight: i32, colors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color32>>, miplevel: i32);
            static fn SetBlockOfPixels32_Injected(_unity_self: crate::System::IntPtr, x: i32, y: i32, blockWidth: i32, blockHeight: i32, colors: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, miplevel: i32);
            inst fn SetIgnoreMipmapLimitAndReload(value: bool);
            static fn SetIgnoreMipmapLimitAndReload_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn SetPixelDataImpl(data: crate::System::IntPtr, mipLevel: i32, elementSize: i32, dataArraySize: i32, sourceDataStartIndex: i32) -> bool;
            inst fn SetPixelDataImplArray(data: __il::Gc<crate::System::Array>, mipLevel: i32, elementSize: i32, dataArraySize: i32, sourceDataStartIndex: i32) -> bool;
            static fn SetPixelDataImplArray_Injected(_unity_self: crate::System::IntPtr, data: __il::Gc<crate::System::Array>, mipLevel: i32, elementSize: i32, dataArraySize: i32, sourceDataStartIndex: i32) -> bool;
            static fn SetPixelDataImpl_Injected(_unity_self: crate::System::IntPtr, data: crate::System::IntPtr, mipLevel: i32, elementSize: i32, dataArraySize: i32, sourceDataStartIndex: i32) -> bool;
            inst fn SetPixelData_Il2CppArray0<T>(data: __il::Gc<__il::Il2CppArray<T>>, mipLevel: i32, sourceDataStartIndex: i32) = "SetPixelData";
            inst fn SetPixelData_NativeArray_1_1<T>(data: crate::Unity::Collections::NativeArray_1<T>, mipLevel: i32, sourceDataStartIndex: i32) = "SetPixelData";
            inst fn SetPixelImpl(image: i32, mip: i32, x: i32, y: i32, color: crate::UnityEngine::Color);
            static fn SetPixelImpl_Injected(_unity_self: crate::System::IntPtr, image: i32, mip: i32, x: i32, y: i32, color: __il::ByRef<crate::UnityEngine::Color>);
            inst fn SetPixel_i32_1(x: i32, y: i32, color: crate::UnityEngine::Color, mipLevel: i32) = "SetPixel";
            inst fn SetPixel_i32_i32_Color0(x: i32, y: i32, color: crate::UnityEngine::Color) = "SetPixel";
            inst fn SetPixels32_Il2CppArray1(colors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color32>>) = "SetPixels32";
            inst fn SetPixels32_Il2CppArray_i32_0(colors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color32>>, miplevel: i32) = "SetPixels32";
            inst fn SetPixels32_i32_i32_i32_i32_Il2CppArray3(x: i32, y: i32, blockWidth: i32, blockHeight: i32, colors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color32>>) = "SetPixels32";
            inst fn SetPixels32_i32_i32_i32_i32_Il2CppArray_i32_2(x: i32, y: i32, blockWidth: i32, blockHeight: i32, colors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color32>>, miplevel: i32) = "SetPixels32";
            inst fn SetPixelsImpl(x: i32, y: i32, w: i32, h: i32, pixel: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>, miplevel: i32, frame: i32);
            static fn SetPixelsImpl_Injected(_unity_self: crate::System::IntPtr, x: i32, y: i32, w: i32, h: i32, pixel: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, miplevel: i32, frame: i32);
            inst fn SetPixels_Il2CppArray3(colors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>) = "SetPixels";
            inst fn SetPixels_Il2CppArray_i32_2(colors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>, miplevel: i32) = "SetPixels";
            inst fn SetPixels_i32_i32_i32_i32_Il2CppArray1(x: i32, y: i32, blockWidth: i32, blockHeight: i32, colors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>) = "SetPixels";
            inst fn SetPixels_i32_i32_i32_i32_Il2CppArray_i32_0(x: i32, y: i32, blockWidth: i32, blockHeight: i32, colors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>, miplevel: i32) = "SetPixels";
            inst fn UpdateExternalTexture(nativeTex: crate::System::IntPtr);
            static fn UpdateExternalTexture_Injected(_unity_self: crate::System::IntPtr, nativeTex: crate::System::IntPtr);
            inst fn ValidateFormat_GraphicsFormat1(format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, width: i32, height: i32) -> bool = "ValidateFormat";
            inst fn ValidateFormat_TextureFormat0(format: crate::UnityEngine::TextureFormat, width: i32, height: i32) -> bool = "ValidateFormat";
            inst fn _ctor_DefaultFormat_TextureCreationFlags1(width: i32, height: i32, format: crate::UnityEngine::Experimental::Rendering::DefaultFormat, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags) = ".ctor";
            inst fn _ctor_DefaultFormat_i32_Il2CppString_TextureCreationFlags3(width: i32, height: i32, format: crate::UnityEngine::Experimental::Rendering::DefaultFormat, mipCount: i32, mipmapLimitGroupName: __il::Gc<__il::Il2CppString>, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags) = ".ctor";
            inst fn _ctor_DefaultFormat_i32_TextureCreationFlags2(width: i32, height: i32, format: crate::UnityEngine::Experimental::Rendering::DefaultFormat, mipCount: i32, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags) = ".ctor";
            inst fn _ctor_DefaultFormat_i32_TextureCreationFlags_MipmapLimitDescriptor4(width: i32, height: i32, format: crate::UnityEngine::Experimental::Rendering::DefaultFormat, mipCount: i32, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags, mipmapLimitDescriptor: crate::UnityEngine::MipmapLimitDescriptor) = ".ctor";
            inst fn _ctor_GraphicsFormat_TextureCreationFlags5(width: i32, height: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags) = ".ctor";
            inst fn _ctor_GraphicsFormat_TextureCreationFlags_i32_IntPtr_MipmapLimitDescriptor0(width: i32, height: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags, mipCount: i32, nativeTex: crate::System::IntPtr, mipmapLimitDescriptor: crate::UnityEngine::MipmapLimitDescriptor) = ".ctor";
            inst fn _ctor_GraphicsFormat_i32_Il2CppString_TextureCreationFlags7(width: i32, height: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, mipCount: i32, mipmapLimitGroupName: __il::Gc<__il::Il2CppString>, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags) = ".ctor";
            inst fn _ctor_GraphicsFormat_i32_TextureCreationFlags6(width: i32, height: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, mipCount: i32, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags) = ".ctor";
            inst fn _ctor_GraphicsFormat_i32_TextureCreationFlags_MipmapLimitDescriptor8(width: i32, height: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, mipCount: i32, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags, mipmapLimitDescriptor: crate::UnityEngine::MipmapLimitDescriptor) = ".ctor";
            inst fn _ctor_TextureFormat__cordl_bool16(width: i32, height: i32, textureFormat: crate::UnityEngine::TextureFormat, mipChain: bool) = ".ctor";
            inst fn _ctor_TextureFormat__cordl_bool__cordl_bool14(width: i32, height: i32, textureFormat: crate::UnityEngine::TextureFormat, mipChain: bool, linear: bool) = ".ctor";
            inst fn _ctor_TextureFormat__cordl_bool__cordl_bool__cordl_bool15(width: i32, height: i32, textureFormat: crate::UnityEngine::TextureFormat, mipChain: bool, linear: bool, createUninitialized: bool) = ".ctor";
            inst fn _ctor_TextureFormat_i32__cordl_bool10(width: i32, height: i32, textureFormat: crate::UnityEngine::TextureFormat, mipCount: i32, linear: bool) = ".ctor";
            inst fn _ctor_TextureFormat_i32__cordl_bool_IntPtr__cordl_bool_MipmapLimitDescriptor9(width: i32, height: i32, textureFormat: crate::UnityEngine::TextureFormat, mipCount: i32, linear: bool, nativeTex: crate::System::IntPtr, createUninitialized: bool, mipmapLimitDescriptor: crate::UnityEngine::MipmapLimitDescriptor) = ".ctor";
            inst fn _ctor_TextureFormat_i32__cordl_bool__cordl_bool11(width: i32, height: i32, textureFormat: crate::UnityEngine::TextureFormat, mipCount: i32, linear: bool, createUninitialized: bool) = ".ctor";
            inst fn _ctor_TextureFormat_i32__cordl_bool__cordl_bool_MipmapLimitDescriptor12(width: i32, height: i32, textureFormat: crate::UnityEngine::TextureFormat, mipCount: i32, linear: bool, createUninitialized: bool, mipmapLimitDescriptor: crate::UnityEngine::MipmapLimitDescriptor) = ".ctor";
            inst fn _ctor_TextureFormat_i32__cordl_bool__cordl_bool__cordl_bool_Il2CppString13(width: i32, height: i32, textureFormat: crate::UnityEngine::TextureFormat, mipCount: i32, linear: bool, createUninitialized: bool, ignoreMipmapLimit: bool, mipmapLimitGroupName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_i32_i32_17(width: i32, height: i32) = ".ctor";
            inst fn get_activeMipmapLimit() -> i32;
            static fn get_activeMipmapLimit_Injected(_unity_self: crate::System::IntPtr) -> i32;
            static fn get_blackTexture() -> __il::Gc<crate::UnityEngine::Texture2D>;
            static fn get_blackTexture_Injected() -> crate::System::IntPtr;
            inst fn get_calculatedMipmapLevel() -> i32;
            static fn get_calculatedMipmapLevel_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_desiredMipmapLevel() -> i32;
            static fn get_desiredMipmapLevel_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_format() -> crate::UnityEngine::TextureFormat;
            static fn get_format_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::TextureFormat;
            static fn get_grayTexture() -> __il::Gc<crate::UnityEngine::Texture2D>;
            static fn get_grayTexture_Injected() -> crate::System::IntPtr;
            inst fn get_ignoreMipmapLimit() -> bool;
            inst fn get_isPreProcessed() -> bool;
            static fn get_isPreProcessed_Injected(_unity_self: crate::System::IntPtr) -> bool;
            virtual(11) fn get_isReadable() -> bool;
            static fn get_isReadable_Injected(_unity_self: crate::System::IntPtr) -> bool;
            static fn get_linearGrayTexture() -> __il::Gc<crate::UnityEngine::Texture2D>;
            static fn get_linearGrayTexture_Injected() -> crate::System::IntPtr;
            inst fn get_loadAllMips() -> bool;
            static fn get_loadAllMips_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_loadedMipmapLevel() -> i32;
            static fn get_loadedMipmapLevel_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_loadingMipmapLevel() -> i32;
            static fn get_loadingMipmapLevel_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_minimumMipmapLevel() -> i32;
            static fn get_minimumMipmapLevel_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_mipmapLimitGroup() -> __il::Gc<__il::Il2CppString>;
            static fn get_mipmapLimitGroup_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn get_normalTexture() -> __il::Gc<crate::UnityEngine::Texture2D>;
            static fn get_normalTexture_Injected() -> crate::System::IntPtr;
            static fn get_redTexture() -> __il::Gc<crate::UnityEngine::Texture2D>;
            static fn get_redTexture_Injected() -> crate::System::IntPtr;
            inst fn get_requestedMipmapLevel() -> i32;
            static fn get_requestedMipmapLevel_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_streamingMipmaps() -> bool;
            inst fn get_streamingMipmapsPriority() -> i32;
            static fn get_streamingMipmapsPriority_Injected(_unity_self: crate::System::IntPtr) -> i32;
            static fn get_streamingMipmaps_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_vtOnly() -> bool;
            static fn get_vtOnly_Injected(_unity_self: crate::System::IntPtr) -> bool;
            static fn get_whiteTexture() -> __il::Gc<crate::UnityEngine::Texture2D>;
            static fn get_whiteTexture_Injected() -> crate::System::IntPtr;
            inst fn set_ignoreMipmapLimit(value: bool);
            inst fn set_loadAllMips(value: bool);
            static fn set_loadAllMips_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_minimumMipmapLevel(value: i32);
            static fn set_minimumMipmapLevel_Injected(_unity_self: crate::System::IntPtr, value: i32);
            inst fn set_requestedMipmapLevel(value: i32);
            static fn set_requestedMipmapLevel_Injected(_unity_self: crate::System::IntPtr, value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Texture2D+EXRFlags")]
cordl_type! {
    #[il2cpp("UnityEngine", "Texture2D/EXRFlags")]
    enum Texture2D_EXRFlags: i32 {
        CompressPIZ = 8i32,
        CompressRLE = 4i32,
        CompressZIP = 2i32,
        None = 0i32,
        OutputAsFloat = 1i32,
    }
}
