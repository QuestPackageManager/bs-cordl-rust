use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Crmf+EncryptedValue")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Crmf", "EncryptedValue", feature = "Org+BouncyCastle+Asn1+Crmf+EncryptedValue")]
    class EncryptedValue: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub intendedAlg: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub symmAlg: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub encSymmKey: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>,
            pub keyAlg: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub valueHint: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
            pub encValue: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::EncryptedValue>;
            ctor fn New_AlgorithmIdentifier_AlgorithmIdentifier_DerBitString_AlgorithmIdentifier_Asn1OctetString_DerBitString1(intendedAlg: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, symmAlg: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, encSymmKey: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>, keyAlg: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, valueHint: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>, encValue: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>);
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_AlgorithmIdentifier_AlgorithmIdentifier_DerBitString_AlgorithmIdentifier_Asn1OctetString_DerBitString1(intendedAlg: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, symmAlg: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, encSymmKey: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>, keyAlg: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, valueHint: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>, encValue: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>) = ".ctor";
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            virtual(8) fn get_EncSymmKey() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>;
            virtual(11) fn get_EncValue() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>;
            virtual(6) fn get_IntendedAlg() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            virtual(9) fn get_KeyAlg() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            virtual(7) fn get_SymmAlg() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            virtual(10) fn get_ValueHint() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>;
        }
    }
}
