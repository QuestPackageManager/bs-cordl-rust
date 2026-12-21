use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Pool+GenericPool_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Pool", "GenericPool`1", feature = "UnityEngine+Pool+GenericPool_1")]
    class GenericPool_1<T>: __il::Il2CppObject {
        methods {
            static fn Get_0() -> T = "Get";
            static fn Get_ByRefMut1(value: __il::ByRefMut<T>) -> crate::UnityEngine::Pool::PooledObject_1<T> = "Get";
            static fn Release(toRelease: T);
        }
    }
}
