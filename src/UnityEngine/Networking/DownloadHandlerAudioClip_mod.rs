use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Networking+DownloadHandlerAudioClip")]
cordl_type! {
    #[il2cpp("UnityEngine.Networking", "DownloadHandlerAudioClip", feature = "UnityEngine+Networking+DownloadHandlerAudioClip")]
    class DownloadHandlerAudioClip: crate::UnityEngine::Networking::DownloadHandler {
        fields {
            pub m_NativeData: crate::Unity::Collections::NativeArray_1<u8>,
        }
        types {
            #[cfg(feature = "UnityEngine+Networking+DownloadHandlerAudioClip+BindingsMarshaller")]
            pub BindingsMarshaller = crate::UnityEngine::Networking::DownloadHandlerAudioClip_BindingsMarshaller;
        }
        methods {
            static fn Create(obj: __il::Gc<crate::UnityEngine::Networking::DownloadHandlerAudioClip>, url: __il::Gc<__il::Il2CppString>, audioType: crate::UnityEngine::AudioType) -> crate::System::IntPtr;
            static fn Create_Injected(obj: __il::Gc<crate::UnityEngine::Networking::DownloadHandlerAudioClip>, url: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, audioType: crate::UnityEngine::AudioType) -> crate::System::IntPtr;
            virtual(5) fn Dispose();
            static fn GetContent(www: __il::Gc<crate::UnityEngine::Networking::UnityWebRequest>) -> __il::Gc<crate::UnityEngine::AudioClip>;
            virtual(6) fn GetNativeData() -> crate::Unity::Collections::NativeArray_1<u8>;
            virtual(8) fn GetText() -> __il::Gc<__il::Il2CppString>;
            inst fn InternalCreateAudioClip(url: __il::Gc<__il::Il2CppString>, audioType: crate::UnityEngine::AudioType);
            ctor fn New(url: __il::Gc<__il::Il2CppString>, audioType: crate::UnityEngine::AudioType);
            inst fn _ctor(url: __il::Gc<__il::Il2CppString>, audioType: crate::UnityEngine::AudioType) = ".ctor";
            inst fn get_audioClip() -> __il::Gc<crate::UnityEngine::AudioClip>;
            static fn get_audioClip_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn set_streamAudio(value: bool);
            static fn set_streamAudio_Injected(_unity_self: crate::System::IntPtr, value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Networking+DownloadHandlerAudioClip+BindingsMarshaller")]
cordl_type! {
    #[il2cpp("UnityEngine.Networking", "DownloadHandlerAudioClip/BindingsMarshaller", feature = "UnityEngine+Networking+DownloadHandlerAudioClip+BindingsMarshaller")]
    class DownloadHandlerAudioClip_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToNative(handler: __il::Gc<crate::UnityEngine::Networking::DownloadHandlerAudioClip>) -> crate::System::IntPtr;
        }
    }
}
