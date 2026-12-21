use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Lifetime+LeaseManager")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Lifetime", "LeaseManager", feature = "System+Runtime+Remoting+Lifetime+LeaseManager")]
    class LeaseManager: __il::Il2CppObject {
        fields {
            pub _objects: __il::Gc<crate::System::Collections::ArrayList>,
            pub _timer: __il::Gc<crate::System::Threading::Timer>,
        }
        methods {
            inst fn ManageLeases(state: __il::Gc<__il::Il2CppObject>);
            ctor fn New();
            inst fn SetPollTime(timeSpan: crate::System::TimeSpan);
            inst fn StartManager();
            inst fn StopManager();
            inst fn TrackLifetime(identity: __il::Gc<crate::System::Runtime::Remoting::ServerIdentity>);
            inst fn _ctor() = ".ctor";
        }
    }
}
