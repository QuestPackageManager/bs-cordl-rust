use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+IExtenderProvider")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "IExtenderProvider", feature = "System+ComponentModel+IExtenderProvider")]
    interface IExtenderProvider, contract = IExtenderProvider_Methods {
        methods {
            virtual(0) fn CanExtend(extendee: __il::Gc<__il::Il2CppObject>) -> bool;
        }
    }
}
