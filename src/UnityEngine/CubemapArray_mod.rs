use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+CubemapArray")]
cordl_type! {
    #[il2cpp("UnityEngine", "CubemapArray", feature = "UnityEngine+CubemapArray")]
    class CubemapArray: crate::UnityEngine::Texture, marker = UnityObject {
        methods {
            inst fn ApplyImpl(updateMipmaps: bool, makeNoLongerReadable: bool);
            static fn ApplyImpl_Injected(_unity_self: crate::System::IntPtr, updateMipmaps: bool, makeNoLongerReadable: bool);
            inst fn Apply_1() = "Apply";
            inst fn Apply__cordl_bool__cordl_bool0(updateMipmaps: bool, makeNoLongerReadable: bool) = "Apply";
            static fn Internal_Create(mono: __il::Gc<crate::UnityEngine::CubemapArray>, ext: i32, count: i32, mipCount: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, colorSpace: crate::UnityEngine::TextureColorSpace, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags);
            static fn Internal_CreateImpl(mono: __il::Gc<crate::UnityEngine::CubemapArray>, ext: i32, count: i32, mipCount: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, colorSpace: crate::UnityEngine::TextureColorSpace, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags) -> bool;
            ctor fn New_DefaultFormat_TextureCreationFlags0(width: i32, cubemapCount: i32, format: crate::UnityEngine::Experimental::Rendering::DefaultFormat, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags);
            ctor fn New_DefaultFormat_TextureCreationFlags_i32_1(width: i32, cubemapCount: i32, format: crate::UnityEngine::Experimental::Rendering::DefaultFormat, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags, mipCount: i32);
            ctor fn New_GraphicsFormat_TextureCreationFlags2(width: i32, cubemapCount: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags);
            ctor fn New_GraphicsFormat_TextureCreationFlags_i32_3(width: i32, cubemapCount: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags, mipCount: i32);
            ctor fn New_TextureFormat__cordl_bool8(width: i32, cubemapCount: i32, textureFormat: crate::UnityEngine::TextureFormat, mipChain: bool);
            ctor fn New_TextureFormat__cordl_bool__cordl_bool7(width: i32, cubemapCount: i32, textureFormat: crate::UnityEngine::TextureFormat, mipChain: bool, linear: bool);
            ctor fn New_TextureFormat__cordl_bool__cordl_bool__cordl_bool6(width: i32, cubemapCount: i32, textureFormat: crate::UnityEngine::TextureFormat, mipChain: bool, linear: bool, createUninitialized: bool);
            ctor fn New_TextureFormat_i32__cordl_bool5(width: i32, cubemapCount: i32, textureFormat: crate::UnityEngine::TextureFormat, mipCount: i32, linear: bool);
            ctor fn New_TextureFormat_i32__cordl_bool__cordl_bool4(width: i32, cubemapCount: i32, textureFormat: crate::UnityEngine::TextureFormat, mipCount: i32, linear: bool, createUninitialized: bool);
            inst fn SetPixels_Il2CppArray_CubemapFace_i32_1(colors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>, face: crate::UnityEngine::CubemapFace, arrayElement: i32) = "SetPixels";
            static fn SetPixels_Injected(_unity_self: crate::System::IntPtr, colors: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, face: crate::UnityEngine::CubemapFace, arrayElement: i32, miplevel: i32);
            inst fn SetPixels_i32_0(colors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>, face: crate::UnityEngine::CubemapFace, arrayElement: i32, miplevel: i32) = "SetPixels";
            static fn ValidateIsNotCrunched(flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags);
            inst fn _ctor_DefaultFormat_TextureCreationFlags0(width: i32, cubemapCount: i32, format: crate::UnityEngine::Experimental::Rendering::DefaultFormat, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags) = ".ctor";
            inst fn _ctor_DefaultFormat_TextureCreationFlags_i32_1(width: i32, cubemapCount: i32, format: crate::UnityEngine::Experimental::Rendering::DefaultFormat, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags, mipCount: i32) = ".ctor";
            inst fn _ctor_GraphicsFormat_TextureCreationFlags2(width: i32, cubemapCount: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags) = ".ctor";
            inst fn _ctor_GraphicsFormat_TextureCreationFlags_i32_3(width: i32, cubemapCount: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags, mipCount: i32) = ".ctor";
            inst fn _ctor_TextureFormat__cordl_bool8(width: i32, cubemapCount: i32, textureFormat: crate::UnityEngine::TextureFormat, mipChain: bool) = ".ctor";
            inst fn _ctor_TextureFormat__cordl_bool__cordl_bool7(width: i32, cubemapCount: i32, textureFormat: crate::UnityEngine::TextureFormat, mipChain: bool, linear: bool) = ".ctor";
            inst fn _ctor_TextureFormat__cordl_bool__cordl_bool__cordl_bool6(width: i32, cubemapCount: i32, textureFormat: crate::UnityEngine::TextureFormat, mipChain: bool, linear: bool, createUninitialized: bool) = ".ctor";
            inst fn _ctor_TextureFormat_i32__cordl_bool5(width: i32, cubemapCount: i32, textureFormat: crate::UnityEngine::TextureFormat, mipCount: i32, linear: bool) = ".ctor";
            inst fn _ctor_TextureFormat_i32__cordl_bool__cordl_bool4(width: i32, cubemapCount: i32, textureFormat: crate::UnityEngine::TextureFormat, mipCount: i32, linear: bool, createUninitialized: bool) = ".ctor";
            virtual(11) fn get_isReadable() -> bool;
            static fn get_isReadable_Injected(_unity_self: crate::System::IntPtr) -> bool;
        }
    }
}
