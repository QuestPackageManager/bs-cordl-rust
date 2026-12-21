use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Pkix+CertStatus")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Pkix", "CertStatus", feature = "Org+BouncyCastle+Pkix+CertStatus")]
    class CertStatus: __il::Il2CppObject {
        fields {
            pub status: i32,
            pub revocationDate: __il::Gc<crate::Org::BouncyCastle::Utilities::Date::DateTimeObject>,
        }
        consts {
            Undetermined: i32 = 12i32;
            Unrevoked: i32 = 11i32;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_RevocationDate() -> __il::Gc<crate::Org::BouncyCastle::Utilities::Date::DateTimeObject>;
            inst fn get_Status() -> i32;
            inst fn set_RevocationDate(value: __il::Gc<crate::Org::BouncyCastle::Utilities::Date::DateTimeObject>);
            inst fn set_Status(value: i32);
        }
    }
}
