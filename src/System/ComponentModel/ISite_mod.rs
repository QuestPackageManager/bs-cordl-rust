use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+ISite")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "ISite", feature = "System+ComponentModel+ISite")]
    interface ISite, contract = ISite_Methods {
        implements {
            crate::System::IServiceProvider,
        }
        methods {
            virtual(0) fn get_Container() -> __il::Gc<crate::System::ComponentModel::IContainer>;
            virtual(1) fn get_DesignMode() -> bool;
            virtual(2) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
