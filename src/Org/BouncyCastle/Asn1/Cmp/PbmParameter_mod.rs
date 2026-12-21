use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cmp+PbmParameter")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cmp", "PbmParameter", feature = "Org+BouncyCastle+Asn1+Cmp+PbmParameter")]
    class PbmParameter: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub salt: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
            pub owf: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub iterationCount: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub mac: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PbmParameter>;
            ctor fn New_Asn1OctetString_AlgorithmIdentifier_DerInteger_AlgorithmIdentifier2(salt: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>, owf: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, iterationCount: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, mac: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>);
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_Il2CppArray_AlgorithmIdentifier_i32_AlgorithmIdentifier1(salt: __il::Gc<__il::Il2CppArray<u8>>, owf: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, iterationCount: i32, mac: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1OctetString_AlgorithmIdentifier_DerInteger_AlgorithmIdentifier2(salt: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>, owf: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, iterationCount: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, mac: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>) = ".ctor";
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_Il2CppArray_AlgorithmIdentifier_i32_AlgorithmIdentifier1(salt: __il::Gc<__il::Il2CppArray<u8>>, owf: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, iterationCount: i32, mac: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>) = ".ctor";
            virtual(8) fn get_IterationCount() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
            virtual(9) fn get_Mac() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            virtual(7) fn get_Owf() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            virtual(6) fn get_Salt() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>;
        }
    }
}
