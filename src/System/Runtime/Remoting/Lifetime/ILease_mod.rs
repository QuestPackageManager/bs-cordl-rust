use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Lifetime+ILease")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Lifetime", "ILease", feature = "System+Runtime+Remoting+Lifetime+ILease")]
    interface ILease, contract = ILease_Methods {
        methods {
            virtual(3) fn Renew(renewalTime: crate::System::TimeSpan) -> crate::System::TimeSpan;
            virtual(0) fn get_CurrentLeaseTime() -> crate::System::TimeSpan;
            virtual(1) fn get_CurrentState() -> crate::System::Runtime::Remoting::Lifetime::LeaseState;
            virtual(2) fn get_RenewOnCallTime() -> crate::System::TimeSpan;
        }
    }
}
