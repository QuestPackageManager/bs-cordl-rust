use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+Qualified+BiometricData")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509.Qualified", "BiometricData", feature = "Org+BouncyCastle+Asn1+X509+Qualified+BiometricData")]
    class BiometricData: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub typeOfBiometricData: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Qualified::TypeOfBiometricData>,
            pub hashAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub biometricDataHash: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
            pub sourceDataUri: __il::Gc<crate::Org::BouncyCastle::Asn1::DerIA5String>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Qualified::BiometricData>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_TypeOfBiometricData_AlgorithmIdentifier_Asn1OctetString2(typeOfBiometricData: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Qualified::TypeOfBiometricData>, hashAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, biometricDataHash: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>);
            ctor fn New_TypeOfBiometricData_AlgorithmIdentifier_Asn1OctetString_DerIA5String1(typeOfBiometricData: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Qualified::TypeOfBiometricData>, hashAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, biometricDataHash: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>, sourceDataUri: __il::Gc<crate::Org::BouncyCastle::Asn1::DerIA5String>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_TypeOfBiometricData_AlgorithmIdentifier_Asn1OctetString2(typeOfBiometricData: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Qualified::TypeOfBiometricData>, hashAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, biometricDataHash: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>) = ".ctor";
            inst fn _ctor_TypeOfBiometricData_AlgorithmIdentifier_Asn1OctetString_DerIA5String1(typeOfBiometricData: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Qualified::TypeOfBiometricData>, hashAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, biometricDataHash: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>, sourceDataUri: __il::Gc<crate::Org::BouncyCastle::Asn1::DerIA5String>) = ".ctor";
            inst fn get_BiometricDataHash() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>;
            inst fn get_HashAlgorithm() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            inst fn get_SourceDataUri() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerIA5String>;
            inst fn get_TypeOfBiometricData() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Qualified::TypeOfBiometricData>;
        }
    }
}
