use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IMockPlayerEntitlementResolver")]
cordl_type! {
    #[il2cpp("", "IMockPlayerEntitlementResolver", feature = "IMockPlayerEntitlementResolver")]
    interface IMockPlayerEntitlementResolver, contract = IMockPlayerEntitlementResolver_Methods {
        methods {
            virtual(0) fn GetLevelEntitlementStatusAsync(levelId: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementsStatus>>;
        }
    }
}
