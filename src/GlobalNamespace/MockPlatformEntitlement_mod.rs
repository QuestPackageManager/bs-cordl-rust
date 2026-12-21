use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MockPlatformEntitlement")]
cordl_type! {
    #[il2cpp("", "MockPlatformEntitlement", feature = "MockPlatformEntitlement")]
    class MockPlatformEntitlement: __il::Il2CppObject {
        fields {
            pub _id: __il::Gc<__il::Il2CppString>,
            pub _status: crate::GlobalNamespace::EntitlementStatus,
        }
        methods {
            inst fn GetIt();
            ctor fn New(id: __il::Gc<__il::Il2CppString>, status: crate::GlobalNamespace::EntitlementStatus);
            inst fn _ctor(id: __il::Gc<__il::Il2CppString>, status: crate::GlobalNamespace::EntitlementStatus) = ".ctor";
            inst fn get_id() -> __il::Gc<__il::Il2CppString>;
            inst fn get_status() -> crate::GlobalNamespace::EntitlementStatus;
        }
    }
}
