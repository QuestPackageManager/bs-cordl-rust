use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Networking+UnityWebRequestAssetBundle")]
cordl_type! {
    #[il2cpp("UnityEngine.Networking", "UnityWebRequestAssetBundle", feature = "UnityEngine+Networking+UnityWebRequestAssetBundle")]
    class UnityWebRequestAssetBundle: __il::Il2CppObject {
        methods {
            static fn GetAssetBundle_Il2CppString0(uri: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::Networking::UnityWebRequest> = "GetAssetBundle";
            static fn GetAssetBundle_Il2CppString_u32_2(uri: __il::Gc<__il::Il2CppString>, crc: u32) -> __il::Gc<crate::UnityEngine::Networking::UnityWebRequest> = "GetAssetBundle";
            static fn GetAssetBundle_Uri1(uri: __il::Gc<crate::System::Uri>) -> __il::Gc<crate::UnityEngine::Networking::UnityWebRequest> = "GetAssetBundle";
            static fn GetAssetBundle_Uri_CachedAssetBundle_u32_4(uri: __il::Gc<crate::System::Uri>, cachedAssetBundle: crate::UnityEngine::CachedAssetBundle, crc: u32) -> __il::Gc<crate::UnityEngine::Networking::UnityWebRequest> = "GetAssetBundle";
            static fn GetAssetBundle_Uri_u32_3(uri: __il::Gc<crate::System::Uri>, crc: u32) -> __il::Gc<crate::UnityEngine::Networking::UnityWebRequest> = "GetAssetBundle";
        }
    }
}
