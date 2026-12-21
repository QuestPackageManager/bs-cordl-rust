use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+AsyncLocal_1")]
cordl_type! {
    #[il2cpp("System.Threading", "AsyncLocal`1", feature = "System+Threading+AsyncLocal_1")]
    class AsyncLocal_1<T>: __il::Il2CppObject {
        implements {
            crate::System::Threading::IAsyncLocal,
        }
        fields {
            pub m_valueChangedHandler: __il::Gc<crate::System::Action_1<crate::System::Threading::AsyncLocalValueChangedArgs_1<T>>>,
        }
        methods {
            ctor fn New(valueChangedHandler: __il::Gc<crate::System::Action_1<crate::System::Threading::AsyncLocalValueChangedArgs_1<T>>>);
            inst fn System_Threading_IAsyncLocal_OnValueChanged(previousValueObj: __il::Gc<__il::Il2CppObject>, currentValueObj: __il::Gc<__il::Il2CppObject>, contextChanged: bool) = "System.Threading.IAsyncLocal.OnValueChanged";
            inst fn _ctor(valueChangedHandler: __il::Gc<crate::System::Action_1<crate::System::Threading::AsyncLocalValueChangedArgs_1<T>>>) = ".ctor";
            inst fn set_Value(value: T);
        }
    }
}
