use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+HashSetPool_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "HashSetPool`1", feature = "UnityEngine+Rendering+HashSetPool_1")]
    class HashSetPool_1<T>: __il::Il2CppObject {
        methods {
            static fn Get_0() -> __il::Gc<crate::System::Collections::Generic::HashSet_1<T>> = "Get";
            static fn Get_ByRefMut1(value: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::HashSet_1<T>>>) -> crate::UnityEngine::Rendering::ObjectPool_1_PooledObject<__il::Gc<crate::System::Collections::Generic::HashSet_1<T>>> = "Get";
            static fn Release(toRelease: __il::Gc<crate::System::Collections::Generic::HashSet_1<T>>);
        }
    }
}
