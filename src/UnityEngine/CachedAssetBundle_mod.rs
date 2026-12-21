use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+CachedAssetBundle")]
cordl_type! {
    #[il2cpp("UnityEngine", "CachedAssetBundle", feature = "UnityEngine+CachedAssetBundle")]
    struct CachedAssetBundle {
        fields {
            pub m_Name: __il::Gc<__il::Il2CppString>,
            pub m_Hash: crate::UnityEngine::Hash128,
        }
        methods {
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, hash: crate::UnityEngine::Hash128) = ".ctor";
            inst fn get_hash() -> crate::UnityEngine::Hash128;
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
