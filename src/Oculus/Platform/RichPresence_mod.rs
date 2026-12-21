use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+RichPresence")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "RichPresence", feature = "Oculus+Platform+RichPresence")]
    class RichPresence: __il::Il2CppObject {
        methods {
            static fn Clear() -> __il::Gc<crate::Oculus::Platform::Request>;
            static fn GetDestinations() -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::DestinationList>>>;
            static fn GetNextDestinationListPage(list: __il::Gc<crate::Oculus::Platform::Models::DestinationList>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::DestinationList>>>;
            static fn Set(richPresenceOptions: __il::Gc<crate::Oculus::Platform::RichPresenceOptions>) -> __il::Gc<crate::Oculus::Platform::Request>;
        }
    }
}
