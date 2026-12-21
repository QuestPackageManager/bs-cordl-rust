use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ConnectionFailedException")]
cordl_type! {
    #[il2cpp("", "ConnectionFailedException", feature = "ConnectionFailedException")]
    class ConnectionFailedException: crate::System::Exception, fields_at = 0x8c {
        fields {
            pub reason: crate::GlobalNamespace::ConnectionFailedReason,
        }
        methods {
            ctor fn New_ConnectionFailedReason0(reason: crate::GlobalNamespace::ConnectionFailedReason);
            ctor fn New_Il2CppString1(reason: crate::GlobalNamespace::ConnectionFailedReason, message: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_ConnectionFailedReason0(reason: crate::GlobalNamespace::ConnectionFailedReason) = ".ctor";
            inst fn _ctor_Il2CppString1(reason: crate::GlobalNamespace::ConnectionFailedReason, message: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
