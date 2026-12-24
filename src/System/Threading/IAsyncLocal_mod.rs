use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+IAsyncLocal")]
cordl_type! {
    #[il2cpp("System.Threading", "IAsyncLocal", feature = "System+Threading+IAsyncLocal")]
    interface IAsyncLocal, contract = IAsyncLocal_Methods {
        methods {
            virtual(0) fn OnValueChanged(previousValue: __il::Gc<__il::Il2CppObject>, currentValue: __il::Gc<__il::Il2CppObject>, contextChanged: bool);
        }
    }
}
