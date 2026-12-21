use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Networking+DownloadHandler")]
cordl_type! {
    #[il2cpp("UnityEngine.Networking", "DownloadHandler", feature = "UnityEngine+Networking+DownloadHandler")]
    class DownloadHandler: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Ptr: crate::System::IntPtr,
        }
        types {
            #[cfg(feature = "UnityEngine+Networking+DownloadHandler+BindingsMarshaller")]
            pub BindingsMarshaller = crate::UnityEngine::Networking::DownloadHandler_BindingsMarshaller;
        }
        methods {
            virtual(12) fn CompleteContent();
            static fn CreateNativeArrayForNativeData(data: __il::ByRefMut<crate::Unity::Collections::NativeArray_1<u8>>, bytes: __il::Gc<__il::Il2CppObject>, length: i32);
            virtual(5) fn Dispose();
            static fn DisposeNativeArray(data: __il::ByRefMut<crate::Unity::Collections::NativeArray_1<u8>>);
            virtual(1) fn Finalize();
            static fn GetCheckedDownloader<T>(www: __il::Gc<crate::UnityEngine::Networking::UnityWebRequest>) -> T;
            inst fn GetContentType() -> __il::Gc<__il::Il2CppString>;
            static fn GetContentType_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            virtual(7) fn GetData() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetErrorMsg() -> __il::Gc<__il::Il2CppString>;
            static fn GetErrorMsg_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            virtual(6) fn GetNativeData() -> crate::Unity::Collections::NativeArray_1<u8>;
            virtual(13) fn GetProgress() -> f32;
            virtual(8) fn GetText() -> __il::Gc<__il::Il2CppString>;
            inst fn GetTextEncoder() -> __il::Gc<crate::System::Text::Encoding>;
            static fn InternalGetByteArray_ByRefMut0(dh: __il::Gc<crate::UnityEngine::Networking::DownloadHandler>, length: __il::ByRefMut<i32>) -> __il::Gc<__il::Il2CppObject> = "InternalGetByteArray";
            static fn InternalGetByteArray_DownloadHandler1(dh: __il::Gc<crate::UnityEngine::Networking::DownloadHandler>) -> __il::Gc<__il::Il2CppArray<u8>> = "InternalGetByteArray";
            static fn InternalGetByteArray_Injected(dh: crate::System::IntPtr, length: __il::ByRefMut<i32>) -> __il::Gc<__il::Il2CppObject>;
            static fn InternalGetNativeArray(dh: __il::Gc<crate::UnityEngine::Networking::DownloadHandler>, nativeArray: __il::ByRefMut<crate::Unity::Collections::NativeArray_1<u8>>) -> crate::Unity::Collections::NativeArray_1<u8>;
            ctor fn New();
            virtual(11) fn ReceiveContentLength(contentLength: i32);
            virtual(10) fn ReceiveContentLengthHeader(contentLength: u64);
            virtual(9) fn ReceiveData(data: __il::Gc<__il::Il2CppArray<u8>>, dataLength: i32) -> bool;
            inst fn ReleaseFromScripting();
            static fn ReleaseFromScripting_Injected(_unity_self: crate::System::IntPtr);
            inst fn _ctor() = ".ctor";
            inst fn get_data() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_error() -> __il::Gc<__il::Il2CppString>;
            inst fn get_nativeData() -> crate::Unity::Collections::NativeArray_1_ReadOnly<u8>;
            inst fn get_text() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Networking+DownloadHandler+BindingsMarshaller")]
cordl_type! {
    #[il2cpp("UnityEngine.Networking", "DownloadHandler/BindingsMarshaller", feature = "UnityEngine+Networking+DownloadHandler+BindingsMarshaller")]
    class DownloadHandler_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToNative(handler: __il::Gc<crate::UnityEngine::Networking::DownloadHandler>) -> crate::System::IntPtr;
        }
    }
}
