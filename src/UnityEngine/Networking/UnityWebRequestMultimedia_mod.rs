use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Networking+UnityWebRequestMultimedia")]
cordl_type! {
    #[il2cpp("UnityEngine.Networking", "UnityWebRequestMultimedia", feature = "UnityEngine+Networking+UnityWebRequestMultimedia")]
    class UnityWebRequestMultimedia: __il::Il2CppObject {
        methods {
            static fn GetAudioClip(uri: __il::Gc<__il::Il2CppString>, audioType: crate::UnityEngine::AudioType) -> __il::Gc<crate::UnityEngine::Networking::UnityWebRequest>;
        }
    }
}
