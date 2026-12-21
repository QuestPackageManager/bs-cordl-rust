use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+NetSyncOptions")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "NetSyncOptions", feature = "Oculus+Platform+NetSyncOptions")]
    class NetSyncOptions: __il::Il2CppObject {
        fields {
            pub Handle: crate::System::IntPtr,
        }
        methods {
            virtual(1) fn Finalize();
            ctor fn New();
            inst fn SetVoipGroup(value: __il::Gc<__il::Il2CppString>);
            inst fn SetVoipStreamDefault(value: crate::Oculus::Platform::NetSyncVoipStreamMode);
            inst fn SetZoneId(value: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
            static fn op_Explicit(options: __il::Gc<crate::Oculus::Platform::NetSyncOptions>) -> crate::System::IntPtr;
        }
    }
}
