use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crmf+AuthenticatorControl")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crmf", "AuthenticatorControl", feature = "Org+BouncyCastle+Crmf+AuthenticatorControl")]
    class AuthenticatorControl: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crmf::IControl,
        }
        fields {
            pub token: __il::Gc<crate::Org::BouncyCastle::Asn1::DerUtf8String>,
        }
        methods {
            ctor fn New_DerUtf8String0(token: __il::Gc<crate::Org::BouncyCastle::Asn1::DerUtf8String>);
            ctor fn New_Il2CppString1(token: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_DerUtf8String0(token: __il::Gc<crate::Org::BouncyCastle::Asn1::DerUtf8String>) = ".ctor";
            inst fn _ctor_Il2CppString1(token: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Type() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            inst fn get_Value() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>;
        }
    }
}
