use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BaseStateTransition_1")]
cordl_type! {
    #[il2cpp("", "BaseStateTransition`1", feature = "BaseStateTransition_1")]
    class BaseStateTransition_1<T>: crate::GlobalNamespace::BaseStateTransition, fields_at = 0x2c, contract = BaseStateTransition_1_Methods, marker = UnityObject {
        fields {
            pub _component: T,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
