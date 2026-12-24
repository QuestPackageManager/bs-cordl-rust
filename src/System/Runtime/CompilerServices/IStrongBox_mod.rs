use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+IStrongBox")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "IStrongBox", feature = "System+Runtime+CompilerServices+IStrongBox")]
    interface IStrongBox, contract = IStrongBox_Methods {
        methods {
            virtual(0) fn get_Value() -> __il::Gc<__il::Il2CppObject>;
            virtual(1) fn set_Value(value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
