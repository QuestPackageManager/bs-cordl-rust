use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Entitlements")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "Entitlements", feature = "Oculus+Platform+Entitlements")]
    class Entitlements: __il::Il2CppObject {
        methods {
            static fn IsUserEntitledToApplication() -> __il::Gc<crate::Oculus::Platform::Request>;
        }
    }
}
