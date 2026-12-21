use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AlwaysOwnedMockPlayerEntitlementResolver")]
cordl_type! {
    #[il2cpp("", "AlwaysOwnedMockPlayerEntitlementResolver", feature = "AlwaysOwnedMockPlayerEntitlementResolver")]
    class AlwaysOwnedMockPlayerEntitlementResolver: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IMockPlayerEntitlementResolver,
        }
        methods {
            inst fn GetLevelEntitlementStatusAsync(levelId: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementsStatus>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
