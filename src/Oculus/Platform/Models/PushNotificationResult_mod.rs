use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+PushNotificationResult")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "PushNotificationResult", feature = "Oculus+Platform+Models+PushNotificationResult")]
    class PushNotificationResult: __il::Il2CppObject {
        fields {
            pub Id: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
