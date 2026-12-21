use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+ServiceNameStore")]
cordl_type! {
    #[il2cpp("System.Net", "ServiceNameStore", feature = "System+Net+ServiceNameStore")]
    class ServiceNameStore: __il::Il2CppObject {
        fields {
            pub serviceNames: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub serviceNameCollection: __il::Gc<crate::System::Security::Authentication::ExtendedProtection::ServiceNameCollection>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
