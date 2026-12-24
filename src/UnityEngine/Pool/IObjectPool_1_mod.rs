use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Pool+IObjectPool_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Pool", "IObjectPool`1", feature = "UnityEngine+Pool+IObjectPool_1")]
    interface IObjectPool_1<T>, contract = IObjectPool_1_Methods {
        methods {
            virtual(0) fn Release(element: T);
        }
    }
}
