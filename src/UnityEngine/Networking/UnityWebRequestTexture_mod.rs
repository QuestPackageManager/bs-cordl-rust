use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Networking+UnityWebRequestTexture")]
cordl_type! {
    #[il2cpp("UnityEngine.Networking", "UnityWebRequestTexture", feature = "UnityEngine+Networking+UnityWebRequestTexture")]
    class UnityWebRequestTexture: __il::Il2CppObject {
        methods {
            static fn GetTexture_Il2CppString0(uri: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::Networking::UnityWebRequest> = "GetTexture";
            static fn GetTexture__cordl_bool1(uri: __il::Gc<__il::Il2CppString>, nonReadable: bool) -> __il::Gc<crate::UnityEngine::Networking::UnityWebRequest> = "GetTexture";
        }
    }
}
