use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Texture2DArray")]
cordl_type! {
    #[il2cpp("UnityEngine", "Texture2DArray", feature = "UnityEngine+Texture2DArray")]
    class Texture2DArray: crate::UnityEngine::Texture, marker = UnityObject {
        methods {
            static fn Internal_Create(mono: __il::Gc<crate::UnityEngine::Texture2DArray>, w: i32, h: i32, d: i32, mipCount: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, colorSpace: crate::UnityEngine::TextureColorSpace, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags, ignoreMipmapLimit: bool, mipmapLimitGroupName: __il::Gc<__il::Il2CppString>);
            static fn Internal_CreateImpl(mono: __il::Gc<crate::UnityEngine::Texture2DArray>, w: i32, h: i32, d: i32, mipCount: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, colorSpace: crate::UnityEngine::TextureColorSpace, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags, ignoreMipmapLimit: bool, mipmapLimitGroupName: __il::Gc<__il::Il2CppString>) -> bool;
            static fn Internal_CreateImpl_Injected(mono: __il::Gc<crate::UnityEngine::Texture2DArray>, w: i32, h: i32, d: i32, mipCount: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, colorSpace: crate::UnityEngine::TextureColorSpace, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags, ignoreMipmapLimit: bool, mipmapLimitGroupName: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> bool;
            ctor fn New_DefaultFormat_TextureCreationFlags0(width: i32, height: i32, depth: i32, format: crate::UnityEngine::Experimental::Rendering::DefaultFormat, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags);
            ctor fn New_DefaultFormat_TextureCreationFlags_i32_1(width: i32, height: i32, depth: i32, format: crate::UnityEngine::Experimental::Rendering::DefaultFormat, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags, mipCount: i32);
            ctor fn New_DefaultFormat_TextureCreationFlags_i32_MipmapLimitDescriptor2(width: i32, height: i32, depth: i32, format: crate::UnityEngine::Experimental::Rendering::DefaultFormat, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags, mipCount: i32, mipmapLimitDescriptor: crate::UnityEngine::MipmapLimitDescriptor);
            ctor fn New_GraphicsFormat_TextureCreationFlags3(width: i32, height: i32, depth: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags);
            ctor fn New_GraphicsFormat_TextureCreationFlags_i32_4(width: i32, height: i32, depth: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags, mipCount: i32);
            ctor fn New_GraphicsFormat_TextureCreationFlags_i32_MipmapLimitDescriptor5(width: i32, height: i32, depth: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags, mipCount: i32, mipmapLimitDescriptor: crate::UnityEngine::MipmapLimitDescriptor);
            ctor fn New_TextureFormat__cordl_bool11(width: i32, height: i32, depth: i32, textureFormat: crate::UnityEngine::TextureFormat, mipChain: bool);
            ctor fn New_TextureFormat__cordl_bool__cordl_bool10(width: i32, height: i32, depth: i32, textureFormat: crate::UnityEngine::TextureFormat, mipChain: bool, linear: bool);
            ctor fn New_TextureFormat__cordl_bool__cordl_bool__cordl_bool9(width: i32, height: i32, depth: i32, textureFormat: crate::UnityEngine::TextureFormat, mipChain: bool, linear: bool, createUninitialized: bool);
            ctor fn New_TextureFormat_i32__cordl_bool8(width: i32, height: i32, depth: i32, textureFormat: crate::UnityEngine::TextureFormat, mipCount: i32, linear: bool);
            ctor fn New_TextureFormat_i32__cordl_bool__cordl_bool7(width: i32, height: i32, depth: i32, textureFormat: crate::UnityEngine::TextureFormat, mipCount: i32, linear: bool, createUninitialized: bool);
            ctor fn New_TextureFormat_i32__cordl_bool__cordl_bool_MipmapLimitDescriptor6(width: i32, height: i32, depth: i32, textureFormat: crate::UnityEngine::TextureFormat, mipCount: i32, linear: bool, createUninitialized: bool, mipmapLimitDescriptor: crate::UnityEngine::MipmapLimitDescriptor);
            inst fn ValidateFormat_GraphicsFormat1(format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, width: i32, height: i32) -> bool = "ValidateFormat";
            inst fn ValidateFormat_TextureFormat0(format: crate::UnityEngine::TextureFormat, width: i32, height: i32) -> bool = "ValidateFormat";
            static fn ValidateIsNotCrunched(flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags);
            inst fn _ctor_DefaultFormat_TextureCreationFlags0(width: i32, height: i32, depth: i32, format: crate::UnityEngine::Experimental::Rendering::DefaultFormat, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags) = ".ctor";
            inst fn _ctor_DefaultFormat_TextureCreationFlags_i32_1(width: i32, height: i32, depth: i32, format: crate::UnityEngine::Experimental::Rendering::DefaultFormat, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags, mipCount: i32) = ".ctor";
            inst fn _ctor_DefaultFormat_TextureCreationFlags_i32_MipmapLimitDescriptor2(width: i32, height: i32, depth: i32, format: crate::UnityEngine::Experimental::Rendering::DefaultFormat, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags, mipCount: i32, mipmapLimitDescriptor: crate::UnityEngine::MipmapLimitDescriptor) = ".ctor";
            inst fn _ctor_GraphicsFormat_TextureCreationFlags3(width: i32, height: i32, depth: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags) = ".ctor";
            inst fn _ctor_GraphicsFormat_TextureCreationFlags_i32_4(width: i32, height: i32, depth: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags, mipCount: i32) = ".ctor";
            inst fn _ctor_GraphicsFormat_TextureCreationFlags_i32_MipmapLimitDescriptor5(width: i32, height: i32, depth: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, flags: crate::UnityEngine::Experimental::Rendering::TextureCreationFlags, mipCount: i32, mipmapLimitDescriptor: crate::UnityEngine::MipmapLimitDescriptor) = ".ctor";
            inst fn _ctor_TextureFormat__cordl_bool11(width: i32, height: i32, depth: i32, textureFormat: crate::UnityEngine::TextureFormat, mipChain: bool) = ".ctor";
            inst fn _ctor_TextureFormat__cordl_bool__cordl_bool10(width: i32, height: i32, depth: i32, textureFormat: crate::UnityEngine::TextureFormat, mipChain: bool, linear: bool) = ".ctor";
            inst fn _ctor_TextureFormat__cordl_bool__cordl_bool__cordl_bool9(width: i32, height: i32, depth: i32, textureFormat: crate::UnityEngine::TextureFormat, mipChain: bool, linear: bool, createUninitialized: bool) = ".ctor";
            inst fn _ctor_TextureFormat_i32__cordl_bool8(width: i32, height: i32, depth: i32, textureFormat: crate::UnityEngine::TextureFormat, mipCount: i32, linear: bool) = ".ctor";
            inst fn _ctor_TextureFormat_i32__cordl_bool__cordl_bool7(width: i32, height: i32, depth: i32, textureFormat: crate::UnityEngine::TextureFormat, mipCount: i32, linear: bool, createUninitialized: bool) = ".ctor";
            inst fn _ctor_TextureFormat_i32__cordl_bool__cordl_bool_MipmapLimitDescriptor6(width: i32, height: i32, depth: i32, textureFormat: crate::UnityEngine::TextureFormat, mipCount: i32, linear: bool, createUninitialized: bool, mipmapLimitDescriptor: crate::UnityEngine::MipmapLimitDescriptor) = ".ctor";
            static fn get_allSlices() -> i32;
            virtual(11) fn get_isReadable() -> bool;
            static fn get_isReadable_Injected(_unity_self: crate::System::IntPtr) -> bool;
        }
    }
}
