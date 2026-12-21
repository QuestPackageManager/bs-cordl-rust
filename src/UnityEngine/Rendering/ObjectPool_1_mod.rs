use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ObjectPool_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ObjectPool`1", feature = "UnityEngine+Rendering+ObjectPool_1")]
    class ObjectPool_1<T>: __il::Il2CppObject {
        fields {
            pub m_Stack: __il::Gc<crate::System::Collections::Generic::Stack_1<T>>,
            pub m_ActionOnGet: __il::Gc<crate::UnityEngine::Events::UnityAction_1<T>>,
            pub m_ActionOnRelease: __il::Gc<crate::UnityEngine::Events::UnityAction_1<T>>,
            pub m_CollectionCheck: bool,
            pub _countAll_k__BackingField: i32,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+ObjectPool_1+PooledObject")]
            pub PooledObject = crate::UnityEngine::Rendering::ObjectPool_1_PooledObject<T>;
        }
        methods {
            inst fn Get_0() -> T = "Get";
            inst fn Get_ByRefMut1(v: __il::ByRefMut<T>) -> crate::UnityEngine::Rendering::ObjectPool_1_PooledObject<T> = "Get";
            ctor fn New(actionOnGet: __il::Gc<crate::UnityEngine::Events::UnityAction_1<T>>, actionOnRelease: __il::Gc<crate::UnityEngine::Events::UnityAction_1<T>>, collectionCheck: bool);
            inst fn Release(element: T);
            inst fn _ctor(actionOnGet: __il::Gc<crate::UnityEngine::Events::UnityAction_1<T>>, actionOnRelease: __il::Gc<crate::UnityEngine::Events::UnityAction_1<T>>, collectionCheck: bool) = ".ctor";
            inst fn get_countActive() -> i32;
            inst fn get_countAll() -> i32;
            inst fn get_countInactive() -> i32;
            inst fn set_countAll(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ObjectPool_1+PooledObject")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ObjectPool`1/PooledObject", feature = "UnityEngine+Rendering+ObjectPool_1+PooledObject")]
    struct ObjectPool_1_PooledObject<T> {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_ToReturn: T,
            pub m_Pool: __il::Gc<crate::UnityEngine::Rendering::ObjectPool_1<T>>,
        }
        methods {
            inst fn System_IDisposable_Dispose() = "System.IDisposable.Dispose";
            inst fn _ctor(value: T, pool: __il::Gc<crate::UnityEngine::Rendering::ObjectPool_1<T>>) = ".ctor";
        }
    }
}
