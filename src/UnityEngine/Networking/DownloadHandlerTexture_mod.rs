use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Networking+DownloadHandlerTexture")]
cordl_type! {
    #[il2cpp("UnityEngine.Networking", "DownloadHandlerTexture", feature = "UnityEngine+Networking+DownloadHandlerTexture")]
    class DownloadHandlerTexture: crate::UnityEngine::Networking::DownloadHandler {
        fields {
            pub m_NativeData: crate::Unity::Collections::NativeArray_1<u8>,
        }
        types {
            #[cfg(feature = "UnityEngine+Networking+DownloadHandlerTexture+BindingsMarshaller")]
            pub BindingsMarshaller = crate::UnityEngine::Networking::DownloadHandlerTexture_BindingsMarshaller;
        }
        methods {
            static fn Create(obj: __il::Gc<crate::UnityEngine::Networking::DownloadHandlerTexture>, parameters: crate::UnityEngine::Networking::DownloadedTextureParams) -> crate::System::IntPtr;
            static fn Create_Injected(obj: __il::Gc<crate::UnityEngine::Networking::DownloadHandlerTexture>, parameters: __il::ByRef<crate::UnityEngine::Networking::DownloadedTextureParams>) -> crate::System::IntPtr;
            virtual(5) fn Dispose();
            static fn GetContent(www: __il::Gc<crate::UnityEngine::Networking::UnityWebRequest>) -> __il::Gc<crate::UnityEngine::Texture2D>;
            virtual(6) fn GetNativeData() -> crate::Unity::Collections::NativeArray_1<u8>;
            inst fn InternalCreateTexture(parameters: crate::UnityEngine::Networking::DownloadedTextureParams);
            inst fn InternalGetTextureNative() -> __il::Gc<crate::UnityEngine::Texture2D>;
            static fn InternalGetTextureNative_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            ctor fn New(readable: bool);
            inst fn _ctor(readable: bool) = ".ctor";
            inst fn get_texture() -> __il::Gc<crate::UnityEngine::Texture2D>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Networking+DownloadHandlerTexture+BindingsMarshaller")]
cordl_type! {
    #[il2cpp("UnityEngine.Networking", "DownloadHandlerTexture/BindingsMarshaller", feature = "UnityEngine+Networking+DownloadHandlerTexture+BindingsMarshaller")]
    class DownloadHandlerTexture_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToNative(handler: __il::Gc<crate::UnityEngine::Networking::DownloadHandlerTexture>) -> crate::System::IntPtr;
        }
    }
}
