use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+BuildingBlocks+EntitlementCheck")]
cordl_type! {
    #[il2cpp("Oculus.Platform.BuildingBlocks", "EntitlementCheck", feature = "Oculus+Platform+BuildingBlocks+EntitlementCheck")]
    class EntitlementCheck: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub quitAppOnNotEntitled: bool,
            pub UserFailedEntitlementCheck: __il::Gc<crate::System::Action>,
            pub UserPassedEntitlementCheck: __il::Gc<crate::System::Action>,
        }
        methods {
            inst fn EntitlementCheckCallback(msg: __il::Gc<crate::Oculus::Platform::Message>);
            ctor fn New();
            inst fn PerformUserEntitlementCheck();
            inst fn PlatformInitializeCallback(msg: __il::Gc<crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::PlatformInitialize>>>);
            inst fn QuitAppOnFailure();
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn add_UserFailedEntitlementCheck(value: __il::Gc<crate::System::Action>);
            inst fn add_UserPassedEntitlementCheck(value: __il::Gc<crate::System::Action>);
            inst fn remove_UserFailedEntitlementCheck(value: __il::Gc<crate::System::Action>);
            inst fn remove_UserPassedEntitlementCheck(value: __il::Gc<crate::System::Action>);
        }
    }
}
