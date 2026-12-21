use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Lifetime+LifetimeServices")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Lifetime", "LifetimeServices", feature = "System+Runtime+Remoting+Lifetime+LifetimeServices")]
    class LifetimeServices: __il::Il2CppObject {
        methods {
            static fn TrackLifetime(identity: __il::Gc<crate::System::Runtime::Remoting::ServerIdentity>);
            static fn get_LeaseManagerPollTime() -> crate::System::TimeSpan;
            static fn get_LeaseTime() -> crate::System::TimeSpan;
            static fn get_RenewOnCallTime() -> crate::System::TimeSpan;
            static fn get_SponsorshipTimeout() -> crate::System::TimeSpan;
            static fn set_LeaseManagerPollTime(value: crate::System::TimeSpan);
            static fn set_LeaseTime(value: crate::System::TimeSpan);
            static fn set_RenewOnCallTime(value: crate::System::TimeSpan);
            static fn set_SponsorshipTimeout(value: crate::System::TimeSpan);
        }
    }
}
