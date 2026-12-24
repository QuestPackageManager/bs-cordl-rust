use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+INestedSite")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "INestedSite", feature = "System+ComponentModel+INestedSite")]
    interface INestedSite, contract = INestedSite_Methods {
        implements {
            crate::System::ComponentModel::ISite,
            crate::System::IServiceProvider,
        }
        methods {
            virtual(0) fn get_FullName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
