use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Pool+PooledObject_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Pool", "PooledObject`1", feature = "UnityEngine+Pool+PooledObject_1")]
    struct PooledObject_1<T> {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_ToReturn: T,
            pub m_Pool: __il::Gc<crate::UnityEngine::Pool::IObjectPool_1<T>>,
        }
        methods {
            inst fn System_IDisposable_Dispose() = "System.IDisposable.Dispose";
            inst fn _ctor(value: T, pool: __il::Gc<crate::UnityEngine::Pool::IObjectPool_1<T>>) = ".ctor";
        }
    }
}
