use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+X509+AttributeCertificateHolder")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.X509", "AttributeCertificateHolder", feature = "Org+BouncyCastle+X509+AttributeCertificateHolder")]
    class AttributeCertificateHolder: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::X509::Store::IX509Selector,
            crate::System::ICloneable,
        }
        fields {
            pub holder: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Holder>,
        }
        methods {
            inst fn Clone() -> __il::Gc<__il::Il2CppObject>;
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn GenerateGeneralNames(principal: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>;
            inst fn GetEntityNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>>>;
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetIssuer() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>>>;
            inst fn GetNames(names: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
            inst fn GetObjectDigest() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetPrincipals(names: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>>>;
            inst fn Match_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Match";
            inst fn Match_X509Certificate0(x509Cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>) -> bool = "Match";
            inst fn MatchesDN(subject: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>, targets: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>) -> bool;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_X509Certificate2(cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>);
            ctor fn New_X509Name3(principal: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>);
            ctor fn New_X509Name_BigInteger1(issuerName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>, serialNumber: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            ctor fn New_i32_Il2CppString_Il2CppString_Il2CppArray4(digestedObjectType: i32, digestAlgorithm: __il::Gc<__il::Il2CppString>, otherObjectTypeID: __il::Gc<__il::Il2CppString>, objectDigest: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_X509Certificate2(cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>) = ".ctor";
            inst fn _ctor_X509Name3(principal: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>) = ".ctor";
            inst fn _ctor_X509Name_BigInteger1(issuerName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>, serialNumber: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn _ctor_i32_Il2CppString_Il2CppString_Il2CppArray4(digestedObjectType: i32, digestAlgorithm: __il::Gc<__il::Il2CppString>, otherObjectTypeID: __il::Gc<__il::Il2CppString>, objectDigest: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn get_DigestAlgorithm() -> __il::Gc<__il::Il2CppString>;
            inst fn get_DigestedObjectType() -> i32;
            inst fn get_OtherObjectTypeID() -> __il::Gc<__il::Il2CppString>;
            inst fn get_SerialNumber() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
