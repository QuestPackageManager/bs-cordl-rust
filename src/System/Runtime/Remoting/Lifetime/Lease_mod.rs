use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Lifetime+Lease")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Lifetime", "Lease", feature = "System+Runtime+Remoting+Lifetime+Lease")]
    class Lease: crate::System::MarshalByRefObject {
        implements {
            crate::System::Runtime::Remoting::Lifetime::ILease,
        }
        fields {
            pub _leaseExpireTime: crate::System::DateTime,
            pub _currentState: crate::System::Runtime::Remoting::Lifetime::LeaseState,
            pub _initialLeaseTime: crate::System::TimeSpan,
            pub _renewOnCallTime: crate::System::TimeSpan,
            pub _sponsorshipTimeout: crate::System::TimeSpan,
            pub _sponsors: __il::Gc<crate::System::Collections::ArrayList>,
            pub _renewingSponsors: __il::Gc<crate::System::Collections::Queue>,
            pub _renewalDelegate: __il::Gc<crate::System::Runtime::Remoting::Lifetime::Lease_RenewalDelegate>,
        }
        types {
            #[cfg(feature = "System+Runtime+Remoting+Lifetime+Lease+RenewalDelegate")]
            pub RenewalDelegate = crate::System::Runtime::Remoting::Lifetime::Lease_RenewalDelegate;
        }
        methods {
            inst fn Activate();
            inst fn CheckNextSponsor();
            ctor fn New();
            inst fn ProcessSponsorResponse(state: __il::Gc<__il::Il2CppObject>, timedOut: bool);
            inst fn Renew(renewalTime: crate::System::TimeSpan) -> crate::System::TimeSpan;
            inst fn Unregister(obj: __il::Gc<crate::System::Runtime::Remoting::Lifetime::ISponsor>);
            inst fn UpdateState();
            inst fn _ctor() = ".ctor";
            inst fn get_CurrentLeaseTime() -> crate::System::TimeSpan;
            inst fn get_CurrentState() -> crate::System::Runtime::Remoting::Lifetime::LeaseState;
            inst fn get_RenewOnCallTime() -> crate::System::TimeSpan;
        }
    }
}
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Lifetime+Lease+RenewalDelegate")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Lifetime", "Lease/RenewalDelegate", feature = "System+Runtime+Remoting+Lifetime+Lease+RenewalDelegate")]
    class Lease_RenewalDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(lease: __il::Gc<crate::System::Runtime::Remoting::Lifetime::ILease>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::System::TimeSpan;
            virtual(13) fn Invoke(lease: __il::Gc<crate::System::Runtime::Remoting::Lifetime::ILease>) -> crate::System::TimeSpan;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
