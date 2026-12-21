use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+LinkedPool_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "LinkedPool`1", feature = "UnityEngine+UIElements+UIR+LinkedPool_1")]
    class LinkedPool_1<T>: __il::Il2CppObject {
        fields {
            pub m_CreateFunc: __il::Gc<crate::System::Func_1<T>>,
            pub m_ResetAction: __il::Gc<crate::System::Action_1<T>>,
            pub m_Limit: i32,
            pub m_PoolFirst: T,
            pub _Count_k__BackingField: i32,
        }
        methods {
            inst fn Clear();
            inst fn Get() -> T;
            ctor fn New(createFunc: __il::Gc<crate::System::Func_1<T>>, resetAction: __il::Gc<crate::System::Action_1<T>>, limit: i32);
            inst fn Return(item: T);
            inst fn _ctor(createFunc: __il::Gc<crate::System::Func_1<T>>, resetAction: __il::Gc<crate::System::Action_1<T>>, limit: i32) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn set_Count(value: i32);
        }
    }
}
