use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Pool+ObjectPool_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Pool", "ObjectPool`1", feature = "UnityEngine+Pool+ObjectPool_1")]
    class ObjectPool_1<T>: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
            crate::UnityEngine::Pool::IObjectPool_1<T>,
            crate::UnityEngine::Pool::IPool,
        }
        fields {
            pub m_List: __il::Gc<crate::System::Collections::Generic::List_1<T>>,
            pub m_CreateFunc: __il::Gc<crate::System::Func_1<T>>,
            pub m_ActionOnGet: __il::Gc<crate::System::Action_1<T>>,
            pub m_ActionOnRelease: __il::Gc<crate::System::Action_1<T>>,
            pub m_ActionOnDestroy: __il::Gc<crate::System::Action_1<T>>,
            pub m_MaxSize: i32,
            pub m_CollectionCheck: bool,
            pub m_FreshlyReleased: T,
            pub _CountAll_k__BackingField: i32,
        }
        methods {
            inst fn Clear();
            inst fn Dispose();
            inst fn Get_0() -> T = "Get";
            inst fn Get_ByRefMut1(v: __il::ByRefMut<T>) -> crate::UnityEngine::Pool::PooledObject_1<T> = "Get";
            ctor fn New(createFunc: __il::Gc<crate::System::Func_1<T>>, actionOnGet: __il::Gc<crate::System::Action_1<T>>, actionOnRelease: __il::Gc<crate::System::Action_1<T>>, actionOnDestroy: __il::Gc<crate::System::Action_1<T>>, collectionCheck: bool, defaultCapacity: i32, maxSize: i32);
            inst fn Release(element: T);
            inst fn _ctor(createFunc: __il::Gc<crate::System::Func_1<T>>, actionOnGet: __il::Gc<crate::System::Action_1<T>>, actionOnRelease: __il::Gc<crate::System::Action_1<T>>, actionOnDestroy: __il::Gc<crate::System::Action_1<T>>, collectionCheck: bool, defaultCapacity: i32, maxSize: i32) = ".ctor";
            inst fn get_CountAll() -> i32;
            inst fn get_CountInactive() -> i32;
            inst fn set_CountAll(value: i32);
        }
    }
}
