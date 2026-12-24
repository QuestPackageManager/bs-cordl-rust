use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Lifetime+ISponsor")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Lifetime", "ISponsor", feature = "System+Runtime+Remoting+Lifetime+ISponsor")]
    interface ISponsor, contract = ISponsor_Methods {
        methods {
            virtual(0) fn Renewal(lease: __il::Gc<crate::System::Runtime::Remoting::Lifetime::ILease>) -> crate::System::TimeSpan;
        }
    }
}
