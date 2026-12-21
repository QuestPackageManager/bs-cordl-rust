use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+Qualified+TypeOfBiometricData")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509.Qualified", "TypeOfBiometricData", feature = "Org+BouncyCastle+Asn1+X509+Qualified+TypeOfBiometricData")]
    class TypeOfBiometricData: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        implements {
            crate::Org::BouncyCastle::Asn1::IAsn1Choice,
        }
        fields {
            pub obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>,
        }
        consts {
            HandwrittenSignature: i32 = 1i32;
            Picture: i32 = 0i32;
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Qualified::TypeOfBiometricData>;
            ctor fn New_DerObjectIdentifier1(biometricDataOid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>);
            ctor fn New_i32_0(predefinedBiometricType: i32);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_DerObjectIdentifier1(biometricDataOid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) = ".ctor";
            inst fn _ctor_i32_0(predefinedBiometricType: i32) = ".ctor";
            inst fn get_BiometricDataOid() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            inst fn get_IsPredefined() -> bool;
            inst fn get_PredefinedBiometricType() -> i32;
        }
    }
}
