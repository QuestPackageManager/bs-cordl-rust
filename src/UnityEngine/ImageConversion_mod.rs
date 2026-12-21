use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ImageConversion")]
cordl_type! {
    #[il2cpp("UnityEngine", "ImageConversion", feature = "UnityEngine+ImageConversion")]
    class ImageConversion: __il::Il2CppObject {
        methods {
            static fn EncodeToEXR(tex: __il::Gc<crate::UnityEngine::Texture2D>, flags: crate::UnityEngine::Texture2D_EXRFlags) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn EncodeToEXR_Injected(tex: crate::System::IntPtr, flags: crate::UnityEngine::Texture2D_EXRFlags, ret: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableArrayWrapper>);
            static fn EncodeToJPG_Injected(tex: crate::System::IntPtr, quality: i32, ret: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableArrayWrapper>);
            static fn EncodeToJPG_Texture2D1(tex: __il::Gc<crate::UnityEngine::Texture2D>) -> __il::Gc<__il::Il2CppArray<u8>> = "EncodeToJPG";
            static fn EncodeToJPG_i32_0(tex: __il::Gc<crate::UnityEngine::Texture2D>, quality: i32) -> __il::Gc<__il::Il2CppArray<u8>> = "EncodeToJPG";
            static fn EncodeToPNG(tex: __il::Gc<crate::UnityEngine::Texture2D>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn EncodeToPNG_Injected(tex: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableArrayWrapper>);
            static fn EncodeToTGA(tex: __il::Gc<crate::UnityEngine::Texture2D>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn EncodeToTGA_Injected(tex: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableArrayWrapper>);
            static fn LoadImage_Il2CppArray1(tex: __il::Gc<crate::UnityEngine::Texture2D>, data: __il::Gc<__il::Il2CppArray<u8>>) -> bool = "LoadImage";
            static fn LoadImage_Injected(tex: crate::System::IntPtr, data: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, markNonReadable: bool) -> bool;
            static fn LoadImage_ReadOnlySpan_1__cordl_bool0(tex: __il::Gc<crate::UnityEngine::Texture2D>, data: crate::System::ReadOnlySpan_1<u8>, markNonReadable: bool) -> bool = "LoadImage";
        }
    }
}
