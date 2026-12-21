use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Networking+DownloadHandlerBuffer")]
cordl_type! {
    #[il2cpp("UnityEngine.Networking", "DownloadHandlerBuffer", feature = "UnityEngine+Networking+DownloadHandlerBuffer")]
    class DownloadHandlerBuffer: crate::UnityEngine::Networking::DownloadHandler {
        fields {
            pub m_NativeData: crate::Unity::Collections::NativeArray_1<u8>,
        }
        methods {
            static fn Create(obj: __il::Gc<crate::UnityEngine::Networking::DownloadHandlerBuffer>) -> crate::System::IntPtr;
            virtual(5) fn Dispose();
            virtual(6) fn GetNativeData() -> crate::Unity::Collections::NativeArray_1<u8>;
            inst fn InternalCreateBuffer();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
