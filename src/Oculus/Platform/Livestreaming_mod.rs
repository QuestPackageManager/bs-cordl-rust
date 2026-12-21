use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Livestreaming")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "Livestreaming", feature = "Oculus+Platform+Livestreaming")]
    class Livestreaming: __il::Il2CppObject {
        methods {
            static fn SetStatusUpdateNotificationCallback(callback: __il::Gc<crate::Oculus::Platform::Message_1_Callback<__il::Gc<crate::Oculus::Platform::Models::LivestreamingStatus>>>);
        }
    }
}
