use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+ImplicitPool_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "ImplicitPool`1", feature = "UnityEngine+UIElements+UIR+ImplicitPool_1")]
    class ImplicitPool_1<T>: __il::Il2CppObject {
        fields {
            pub m_StartCapacity: i32,
            pub m_MaxCapacity: i32,
            pub m_CreateAction: __il::Gc<crate::System::Func_1<T>>,
            pub m_ResetAction: __il::Gc<crate::System::Action_1<T>>,
            pub m_List: __il::Gc<crate::System::Collections::Generic::List_1<T>>,
            pub m_UsedCount: i32,
        }
        methods {
            inst fn Get() -> T;
            ctor fn New(createAction: __il::Gc<crate::System::Func_1<T>>, resetAction: __il::Gc<crate::System::Action_1<T>>, startCapacity: i32, maxCapacity: i32);
            inst fn ReturnAll();
            inst fn _ctor(createAction: __il::Gc<crate::System::Func_1<T>>, resetAction: __il::Gc<crate::System::Action_1<T>>, startCapacity: i32, maxCapacity: i32) = ".ctor";
        }
    }
}
