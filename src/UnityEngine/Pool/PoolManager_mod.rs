use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Pool+PoolManager")]
cordl_type! {
    #[il2cpp("UnityEngine.Pool", "PoolManager", feature = "UnityEngine+Pool+PoolManager")]
    class PoolManager: __il::Il2CppObject {
        methods {
            static fn Register(pool: __il::Gc<crate::UnityEngine::Pool::IPool>);
        }
    }
}
