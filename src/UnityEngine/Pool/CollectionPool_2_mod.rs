use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Pool+CollectionPool_2")]
cordl_type! {
    #[il2cpp("UnityEngine.Pool", "CollectionPool`2", feature = "UnityEngine+Pool+CollectionPool_2")]
    class CollectionPool_2<TCollection, TItem>: __il::Il2CppObject {
        methods {
            static fn Get_0() -> TCollection = "Get";
            static fn Get_ByRefMut1(value: __il::ByRefMut<TCollection>) -> crate::UnityEngine::Pool::PooledObject_1<TCollection> = "Get";
            static fn Release(toRelease: TCollection);
        }
    }
}
