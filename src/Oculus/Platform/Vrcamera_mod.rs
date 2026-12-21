use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Vrcamera")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "Vrcamera", feature = "Oculus+Platform+Vrcamera")]
    class Vrcamera: __il::Il2CppObject {
        methods {
            static fn SetGetDataChannelMessageUpdateNotificationCallback(callback: __il::Gc<crate::Oculus::Platform::Message_1_Callback<__il::Gc<__il::Il2CppString>>>);
            static fn SetGetSurfaceUpdateNotificationCallback(callback: __il::Gc<crate::Oculus::Platform::Message_1_Callback<__il::Gc<__il::Il2CppString>>>);
        }
    }
}
