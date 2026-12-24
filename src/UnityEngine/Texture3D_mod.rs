use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Texture3D")]
cordl_type! {
    #[il2cpp("UnityEngine", "Texture3D", feature = "UnityEngine+Texture3D")]
    class Texture3D: crate::UnityEngine::Texture, marker = UnityObject {
        methods {
            inst fn ApplyImpl(updateMipmaps: bool, makeNoLongerReadable: bool);
            static fn ApplyImpl_Injected(_unity_self: crate::System::IntPtr, updateMipmaps: bool, makeNoLongerReadable: bool);
            inst fn Apply_2() = "Apply";
            inst fn Apply__cordl_bool1(updateMipmaps: bool) = "Apply";
            inst fn Apply__cordl_bool__cordl_bool0(updateMipmaps: bool, makeNoLongerReadable: bool) = "Apply";
            inst fn CopyPixels_Full(src: __il::Gc<crate::UnityEngine::Texture>);
            static fn CopyPixels_Full_Injected(_unity_self: crate::System::IntPtr, src: crate::System::IntPtr);
            inst fn CopyPixels_Region(src: __il::Gc<crate::UnityEngine::Texture>, srcElement: i32, srcMip: i32, srcX: i32, srcY: i32, srcWidth: i32, srcHeight: i32, dstElement: i32, dstMip: i32, dstX: i32, dstY: i32);
            static fn CopyPixels_Region_Injected(_unity_self: crate::System::IntPtr, src: crate::System::IntPtr, srcElement: i32, srcMip: i32, srcX: i32, srcY: i32, srcWidth: i32, srcHeight: i32, dstElement: i32, dstMip: i32, dstX: i32, dstY: i32);
            inst fn CopyPixels_Slice(src: __il::Gc<crate::UnityEngine::Texture>, srcElement: i32, srcMip: i32, dstElement: i32, dstMip: i32);
            static fn CopyPixels_Slice_Injected(_unity_self: crate::System::IntPtr, src: crate::System::IntPtr, srcElement: i32, srcMip: i32, dstElement: i32, dstMip: i32);
            inst fn CopyPixels_Texture0(src: __il::Gc<crate::UnityEngine::Texture>) = "CopyPixels";
            inst fn CopyPixels_i32_i32_i32_i32_1(src: __il::Gc<crate::UnityEngine::Texture>, srcElement: i32, srcMip: i32, dstElement: i32, dstMip: i32) = "CopyPixels";
            inst fn CopyPixels_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_2(src: __il::Gc<crate::UnityEngine::Texture>, srcElement: i32, srcMip: i32, srcX: i32, srcY: i32, srcWidth: i32, srcHeight: i32, dstElement: i32, dstMip: i32, dstX: i32, dstY: i32) = "CopyPixels";
            static fn CreateExternalTexture(width: i32, height: i32, depth: i32, format: crate::UnityEngine::TextureFormat, mipChain: bool, nativeTex: crate::System::IntPtr) -> __il::Gc<crate::UnityEngine::Texture3D>;
            inst fn GetImageData() -> crate::System::IntPtr;
            static fn GetImageData_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn GetPixelBilinearImpl(mip: i32, u: f32, v: f32, w: f32) -> crate::UnityEngine::Color;
            static fn GetPixelBilinearImpl_Injected(_unity_self: crate::System::IntPtr, mip: i32, u: f32, v: f32, w: f32, ret: __il::ByRefMut<crate::UnityEngine::Color>);
            inst fn GetPixelBilinear_f32_f32_f32_0(u: f32, v: f32, w: f32) -> crate::UnityEngine::Color = "GetPixelBilinear";
            inst fn GetPixelBilinear_i32_1(u: f32, v: f32, w: f32, mipLevel: i32) -> crate::UnityEngine::Color = "GetPixelBilinear";
            inst fn GetPixelData<T>(mipLevel: i32) -> crate::Unity::Collections::NativeArray_1<T>;
            inst fn GetPixelImpl(mip: i32, x: i32, y: i32, z: i32) -> crate::UnityEngine::Color;
            static fn GetPixelImpl_Injected(_unity_self: crate::System::IntPtr, mip: i32, x: i32, y: i32, z: i32, ret: __il::ByRefMut<crate::UnityEngine::Color>);
            inst fn GetPixel_i32_1(x: i32, y: i32, z: i32, mipLevel: i32) -> crate::UnityEngine::Color = "GetPixel";
            inst fn GetPixel_i32_i32_i32_0(x: i32, y: i32, z: i32) -> crate::UnityEngine::Color = "GetPixel";
            inst fn GetPixels32_1() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color32>> = "GetPixels32";
            static fn GetPixels32_Injected(_unity_self: crate::System::IntPtr, miplevel: i32) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color32>>;
            inst fn GetPixels32_i32_0(miplevel: i32) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color32>> = "GetPixels32";
            inst fn GetPixels_1() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>> = "GetPixels";
            static fn GetPixels_Injected(_unity_self: crate::System::IntPtr, miplevel: i32) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>;
            inst fn GetPixels_i32_0(miplevel: i32) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>> = "GetPixels";
            static fn Internal_Create(mono: __il::Gc<crate::UnityEngine::Texture3D>, w: i32, h: i32, d: i32, mipCount: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, colorSpace: crate::UnityEngine::TextureColorSpace, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags, nativeTex: crate::System::IntPtr);
            static fn Internal_CreateImpl(mono: __il::Gc<crate::UnityEngine::Texture3D>, w: i32, h: i32, d: i32, mipCount: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, colorSpace: crate::UnityEngine::TextureColorSpace, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags, nativeTex: crate::System::IntPtr) -> bool;
            ctor fn New_DefaultFormat_TextureCreationFlags0(width: i32, height: i32, depth: i32, format: crate::UnityEngine::Experimental::Rendering::DefaultFormat, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags);
            ctor fn New_DefaultFormat_TextureCreationFlags_i32_1(width: i32, height: i32, depth: i32, format: crate::UnityEngine::Experimental::Rendering::DefaultFormat, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags, mipCount: i32);
            ctor fn New_GraphicsFormat_TextureCreationFlags2(width: i32, height: i32, depth: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags);
            ctor fn New_GraphicsFormat_TextureCreationFlags_i32_3(width: i32, height: i32, depth: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags, mipCount: i32);
            ctor fn New_TextureFormat__cordl_bool7(width: i32, height: i32, depth: i32, textureFormat: crate::UnityEngine::TextureFormat, mipChain: bool);
            ctor fn New_TextureFormat__cordl_bool_IntPtr9(width: i32, height: i32, depth: i32, textureFormat: crate::UnityEngine::TextureFormat, mipChain: bool, nativeTex: crate::System::IntPtr);
            ctor fn New_TextureFormat__cordl_bool__cordl_bool8(width: i32, height: i32, depth: i32, textureFormat: crate::UnityEngine::TextureFormat, mipChain: bool, createUninitialized: bool);
            ctor fn New_TextureFormat_i32_4(width: i32, height: i32, depth: i32, textureFormat: crate::UnityEngine::TextureFormat, mipCount: i32);
            ctor fn New_TextureFormat_i32_IntPtr5(width: i32, height: i32, depth: i32, textureFormat: crate::UnityEngine::TextureFormat, mipCount: i32, nativeTex: crate::System::IntPtr);
            ctor fn New_TextureFormat_i32_IntPtr__cordl_bool6(width: i32, height: i32, depth: i32, textureFormat: crate::UnityEngine::TextureFormat, mipCount: i32, nativeTex: crate::System::IntPtr, createUninitialized: bool);
            inst fn SetPixelDataImpl(data: crate::System::IntPtr, mipLevel: i32, elementSize: i32, dataArraySize: i32, sourceDataStartIndex: i32) -> bool;
            inst fn SetPixelDataImplArray(data: __il::Gc<crate::System::Array>, mipLevel: i32, elementSize: i32, dataArraySize: i32, sourceDataStartIndex: i32) -> bool;
            static fn SetPixelDataImplArray_Injected(_unity_self: crate::System::IntPtr, data: __il::Gc<crate::System::Array>, mipLevel: i32, elementSize: i32, dataArraySize: i32, sourceDataStartIndex: i32) -> bool;
            static fn SetPixelDataImpl_Injected(_unity_self: crate::System::IntPtr, data: crate::System::IntPtr, mipLevel: i32, elementSize: i32, dataArraySize: i32, sourceDataStartIndex: i32) -> bool;
            inst fn SetPixelData_Il2CppArray0<T>(data: __il::Gc<__il::Il2CppArray<T>>, mipLevel: i32, sourceDataStartIndex: i32) = "SetPixelData";
            inst fn SetPixelData_NativeArray_1_1<T>(data: crate::Unity::Collections::NativeArray_1<T>, mipLevel: i32, sourceDataStartIndex: i32) = "SetPixelData";
            inst fn SetPixelImpl(mip: i32, x: i32, y: i32, z: i32, color: crate::UnityEngine::Color);
            static fn SetPixelImpl_Injected(_unity_self: crate::System::IntPtr, mip: i32, x: i32, y: i32, z: i32, color: __il::ByRef<crate::UnityEngine::Color>);
            inst fn SetPixel_i32_1(x: i32, y: i32, z: i32, color: crate::UnityEngine::Color, mipLevel: i32) = "SetPixel";
            inst fn SetPixel_i32_i32_i32_Color0(x: i32, y: i32, z: i32, color: crate::UnityEngine::Color) = "SetPixel";
            inst fn SetPixels32_Il2CppArray1(colors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color32>>) = "SetPixels32";
            static fn SetPixels32_Injected(_unity_self: crate::System::IntPtr, colors: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, miplevel: i32);
            inst fn SetPixels32_i32_0(colors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color32>>, miplevel: i32) = "SetPixels32";
            inst fn SetPixels_Il2CppArray1(colors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>) = "SetPixels";
            static fn SetPixels_Injected(_unity_self: crate::System::IntPtr, colors: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, miplevel: i32);
            inst fn SetPixels_i32_0(colors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>, miplevel: i32) = "SetPixels";
            inst fn UpdateExternalTexture(nativeTex: crate::System::IntPtr);
            static fn UpdateExternalTexture_Injected(_unity_self: crate::System::IntPtr, nativeTex: crate::System::IntPtr);
            static fn ValidateIsNotCrunched(flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags);
            inst fn _ctor_DefaultFormat_TextureCreationFlags0(width: i32, height: i32, depth: i32, format: crate::UnityEngine::Experimental::Rendering::DefaultFormat, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags) = ".ctor";
            inst fn _ctor_DefaultFormat_TextureCreationFlags_i32_1(width: i32, height: i32, depth: i32, format: crate::UnityEngine::Experimental::Rendering::DefaultFormat, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags, mipCount: i32) = ".ctor";
            inst fn _ctor_GraphicsFormat_TextureCreationFlags2(width: i32, height: i32, depth: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags) = ".ctor";
            inst fn _ctor_GraphicsFormat_TextureCreationFlags_i32_3(width: i32, height: i32, depth: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags, mipCount: i32) = ".ctor";
            inst fn _ctor_TextureFormat__cordl_bool7(width: i32, height: i32, depth: i32, textureFormat: crate::UnityEngine::TextureFormat, mipChain: bool) = ".ctor";
            inst fn _ctor_TextureFormat__cordl_bool_IntPtr9(width: i32, height: i32, depth: i32, textureFormat: crate::UnityEngine::TextureFormat, mipChain: bool, nativeTex: crate::System::IntPtr) = ".ctor";
            inst fn _ctor_TextureFormat__cordl_bool__cordl_bool8(width: i32, height: i32, depth: i32, textureFormat: crate::UnityEngine::TextureFormat, mipChain: bool, createUninitialized: bool) = ".ctor";
            inst fn _ctor_TextureFormat_i32_4(width: i32, height: i32, depth: i32, textureFormat: crate::UnityEngine::TextureFormat, mipCount: i32) = ".ctor";
            inst fn _ctor_TextureFormat_i32_IntPtr5(width: i32, height: i32, depth: i32, textureFormat: crate::UnityEngine::TextureFormat, mipCount: i32, nativeTex: crate::System::IntPtr) = ".ctor";
            inst fn _ctor_TextureFormat_i32_IntPtr__cordl_bool6(width: i32, height: i32, depth: i32, textureFormat: crate::UnityEngine::TextureFormat, mipCount: i32, nativeTex: crate::System::IntPtr, createUninitialized: bool) = ".ctor";
            inst fn get_depth() -> i32;
            static fn get_depth_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_format() -> crate::UnityEngine::TextureFormat;
            static fn get_format_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::TextureFormat;
            virtual(11) fn get_isReadable() -> bool;
            static fn get_isReadable_Injected(_unity_self: crate::System::IntPtr) -> bool;
        }
    }
}
