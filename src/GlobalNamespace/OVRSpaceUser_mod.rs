use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRSpaceUser")]
cordl_type! {
    #[il2cpp("", "OVRSpaceUser", feature = "OVRSpaceUser")]
    struct OVRSpaceUser {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _handle: u64,
        }
        methods {
            inst fn Dispose();
            static fn TryCreate_Il2CppString1(platformUserId: __il::Gc<__il::Il2CppString>, spaceUser: __il::ByRefMut<crate::GlobalNamespace::OVRSpaceUser>) -> bool = "TryCreate";
            static fn TryCreate_u64_0(platformUserId: u64, spaceUser: __il::ByRefMut<crate::GlobalNamespace::OVRSpaceUser>) -> bool = "TryCreate";
            inst fn _ctor(spaceUserId: u64) = ".ctor";
            inst fn get_Id() -> u64;
            inst fn get_Valid() -> bool;
        }
    }
}
