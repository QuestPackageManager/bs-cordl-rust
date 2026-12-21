use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LazyLoadReference_1")]
cordl_type! {
    #[il2cpp("UnityEngine", "LazyLoadReference`1", feature = "UnityEngine+LazyLoadReference_1")]
    struct LazyLoadReference_1<T> {
        fields {
            pub m_InstanceID: i32,
        }
        consts {
            kInstanceID_None: i32 = 0i32;
        }
        methods {
            inst fn get_asset() -> T;
            inst fn get_isSet() -> bool;
            static fn op_Implicit(asset: T) -> crate::UnityEngine::LazyLoadReference_1<T>;
            inst fn set_asset(value: T);
        }
    }
}
