use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DictionaryPool_2")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DictionaryPool`2", feature = "UnityEngine+Rendering+DictionaryPool_2")]
    class DictionaryPool_2<TKey, TValue>: __il::Il2CppObject {
        methods {
            static fn Get_0() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<TKey, TValue>> = "Get";
            static fn Get_ByRefMut1(value: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::Dictionary_2<TKey, TValue>>>) -> crate::UnityEngine::Rendering::ObjectPool_1_PooledObject<__il::Gc<crate::System::Collections::Generic::Dictionary_2<TKey, TValue>>> = "Get";
            static fn Release(toRelease: __il::Gc<crate::System::Collections::Generic::Dictionary_2<TKey, TValue>>);
        }
    }
}
