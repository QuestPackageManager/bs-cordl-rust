use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+DriveInfoInternal")]
cordl_type! {
    #[il2cpp("System.IO", "DriveInfoInternal", feature = "System+IO+DriveInfoInternal")]
    class DriveInfoInternal: __il::Il2CppObject {
        methods {
            static fn GetLogicalDrives() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
        }
    }
}
