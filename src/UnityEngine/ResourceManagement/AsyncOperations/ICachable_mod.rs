use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+AsyncOperations+ICachable")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.AsyncOperations", "ICachable", feature = "UnityEngine+ResourceManagement+AsyncOperations+ICachable")]
    interface ICachable, contract = ICachable_Methods {
        methods {
            virtual(0) fn get_Key() -> __il::Gc<crate::UnityEngine::ResourceManagement::Util::IOperationCacheKey>;
            virtual(1) fn set_Key(value: __il::Gc<crate::UnityEngine::ResourceManagement::Util::IOperationCacheKey>);
        }
    }
}
