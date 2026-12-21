use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnsafeGenericPool_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "UnsafeGenericPool`1", feature = "UnityEngine+Rendering+UnsafeGenericPool_1")]
    class UnsafeGenericPool_1<T>: __il::Il2CppObject {
        methods {
            static fn Get_0() -> T = "Get";
            static fn Get_ByRefMut1(value: __il::ByRefMut<T>) -> crate::UnityEngine::Rendering::ObjectPool_1_PooledObject<T> = "Get";
            static fn Release(toRelease: T);
        }
    }
}
