use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Networking+DownloadHandlerAssetBundle")]
cordl_type! {
    #[il2cpp("UnityEngine.Networking", "DownloadHandlerAssetBundle", feature = "UnityEngine+Networking+DownloadHandlerAssetBundle")]
    class DownloadHandlerAssetBundle: crate::UnityEngine::Networking::DownloadHandler {
        types {
            #[cfg(feature = "UnityEngine+Networking+DownloadHandlerAssetBundle+BindingsMarshaller")]
            pub BindingsMarshaller = crate::UnityEngine::Networking::DownloadHandlerAssetBundle_BindingsMarshaller;
        }
        methods {
            static fn Create(obj: __il::Gc<crate::UnityEngine::Networking::DownloadHandlerAssetBundle>, url: __il::Gc<__il::Il2CppString>, crc: u32) -> crate::System::IntPtr;
            static fn CreateCached(obj: __il::Gc<crate::UnityEngine::Networking::DownloadHandlerAssetBundle>, url: __il::Gc<__il::Il2CppString>, name: __il::Gc<__il::Il2CppString>, hash: crate::UnityEngine::Hash128, crc: u32) -> crate::System::IntPtr;
            static fn CreateCached_Injected(obj: __il::Gc<crate::UnityEngine::Networking::DownloadHandlerAssetBundle>, url: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, name: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, hash: __il::ByRef<crate::UnityEngine::Hash128>, crc: u32) -> crate::System::IntPtr;
            static fn Create_Injected(obj: __il::Gc<crate::UnityEngine::Networking::DownloadHandlerAssetBundle>, url: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, crc: u32) -> crate::System::IntPtr;
            virtual(7) fn GetData() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(8) fn GetText() -> __il::Gc<__il::Il2CppString>;
            inst fn InternalCreateAssetBundle(url: __il::Gc<__il::Il2CppString>, crc: u32);
            inst fn InternalCreateAssetBundleCached(url: __il::Gc<__il::Il2CppString>, name: __il::Gc<__il::Il2CppString>, hash: crate::UnityEngine::Hash128, crc: u32);
            ctor fn New_CachedAssetBundle_u32_1(url: __il::Gc<__il::Il2CppString>, cachedBundle: crate::UnityEngine::CachedAssetBundle, crc: u32);
            ctor fn New_u32_0(url: __il::Gc<__il::Il2CppString>, crc: u32);
            inst fn _ctor_CachedAssetBundle_u32_1(url: __il::Gc<__il::Il2CppString>, cachedBundle: crate::UnityEngine::CachedAssetBundle, crc: u32) = ".ctor";
            inst fn _ctor_u32_0(url: __il::Gc<__il::Il2CppString>, crc: u32) = ".ctor";
            inst fn get_assetBundle() -> __il::Gc<crate::UnityEngine::AssetBundle>;
            static fn get_assetBundle_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn get_autoLoadAssetBundle() -> bool;
            static fn get_autoLoadAssetBundle_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_isDownloadComplete() -> bool;
            static fn get_isDownloadComplete_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn set_autoLoadAssetBundle(value: bool);
            static fn set_autoLoadAssetBundle_Injected(_unity_self: crate::System::IntPtr, value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Networking+DownloadHandlerAssetBundle+BindingsMarshaller")]
cordl_type! {
    #[il2cpp("UnityEngine.Networking", "DownloadHandlerAssetBundle/BindingsMarshaller", feature = "UnityEngine+Networking+DownloadHandlerAssetBundle+BindingsMarshaller")]
    class DownloadHandlerAssetBundle_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToNative(handler: __il::Gc<crate::UnityEngine::Networking::DownloadHandlerAssetBundle>) -> crate::System::IntPtr;
        }
    }
}
