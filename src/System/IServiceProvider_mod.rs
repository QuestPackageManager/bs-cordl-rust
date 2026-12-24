use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IServiceProvider")]
cordl_type! {
    #[il2cpp("System", "IServiceProvider", feature = "System+IServiceProvider")]
    interface IServiceProvider, contract = IServiceProvider_Methods {
        methods {
            virtual(0) fn GetService(serviceType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
