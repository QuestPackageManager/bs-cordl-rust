use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Android+AndroidAssetPackState")]
cordl_type! {
    #[il2cpp("UnityEngine.Android", "AndroidAssetPackState", feature = "UnityEngine+Android+AndroidAssetPackState")]
    class AndroidAssetPackState: __il::Il2CppObject {
        fields {
            pub _name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _status_k__BackingField: crate::UnityEngine::Android::AndroidAssetPackStatus,
            pub _error_k__BackingField: crate::UnityEngine::Android::AndroidAssetPackError,
        }
        methods {
            ctor fn New(name: __il::Gc<__il::Il2CppString>, status: crate::UnityEngine::Android::AndroidAssetPackStatus, error: crate::UnityEngine::Android::AndroidAssetPackError);
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, status: crate::UnityEngine::Android::AndroidAssetPackStatus, error: crate::UnityEngine::Android::AndroidAssetPackError) = ".ctor";
        }
    }
}
