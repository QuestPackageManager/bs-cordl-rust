use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Networking+DownloadHandlerFile")]
cordl_type! {
    #[il2cpp("UnityEngine.Networking", "DownloadHandlerFile", feature = "UnityEngine+Networking+DownloadHandlerFile")]
    class DownloadHandlerFile: crate::UnityEngine::Networking::DownloadHandler {
        methods {
            static fn Create(obj: __il::Gc<crate::UnityEngine::Networking::DownloadHandlerFile>, path: __il::Gc<__il::Il2CppString>, append: bool) -> crate::System::IntPtr;
            static fn Create_Injected(obj: __il::Gc<crate::UnityEngine::Networking::DownloadHandlerFile>, path: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, append: bool) -> crate::System::IntPtr;
            virtual(7) fn GetData() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(6) fn GetNativeData() -> crate::Unity::Collections::NativeArray_1<u8>;
            virtual(8) fn GetText() -> __il::Gc<__il::Il2CppString>;
            inst fn InternalCreateVFS(path: __il::Gc<__il::Il2CppString>, append: bool);
            ctor fn New(path: __il::Gc<__il::Il2CppString>, append: bool);
            inst fn _ctor(path: __il::Gc<__il::Il2CppString>, append: bool) = ".ctor";
        }
    }
}
