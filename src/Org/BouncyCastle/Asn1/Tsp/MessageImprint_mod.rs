use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Tsp+MessageImprint")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Tsp", "MessageImprint", feature = "Org+BouncyCastle+Asn1+Tsp+MessageImprint")]
    class MessageImprint: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub hashAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub hashedMessage: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn GetHashedMessage() -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Tsp::MessageImprint>;
            ctor fn New_AlgorithmIdentifier_Il2CppArray1(hashAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, hashedMessage: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_AlgorithmIdentifier_Il2CppArray1(hashAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, hashedMessage: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn get_HashAlgorithm() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
        }
    }
}
