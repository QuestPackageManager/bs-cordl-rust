use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Contexts+IDynamicProperty")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Contexts", "IDynamicProperty", feature = "System+Runtime+Remoting+Contexts+IDynamicProperty")]
    interface IDynamicProperty, contract = IDynamicProperty_Methods {
        methods {
            virtual(0) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
