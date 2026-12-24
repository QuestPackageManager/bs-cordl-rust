use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+AlertLevel")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "AlertLevel", feature = "Org+BouncyCastle+Crypto+Tls+AlertLevel")]
    class AlertLevel: __il::Il2CppObject, contract = AlertLevel_Methods {
        consts {
            fatal: u8 = 2u8;
            warning: u8 = 1u8;
        }
        methods {
            static fn GetName(alertDescription: u8) -> __il::Gc<__il::Il2CppString>;
            static fn GetText(alertDescription: u8) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
