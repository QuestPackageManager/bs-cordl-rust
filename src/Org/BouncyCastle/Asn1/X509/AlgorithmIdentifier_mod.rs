use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+AlgorithmIdentifier")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "AlgorithmIdentifier", feature = "Org+BouncyCastle+Asn1+X509+AlgorithmIdentifier")]
    class AlgorithmIdentifier: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub algorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub parameters: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier> = "GetInstance";
            ctor fn New_Asn1Sequence3(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DerObjectIdentifier0(algorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>);
            ctor fn New_DerObjectIdentifier_Asn1Encodable2(algorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, parameters: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            ctor fn New_Il2CppString1(algorithm: __il::Gc<__il::Il2CppString>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence3(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier0(algorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier_Asn1Encodable2(algorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, parameters: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = ".ctor";
            inst fn _ctor_Il2CppString1(algorithm: __il::Gc<__il::Il2CppString>) = ".ctor";
            virtual(6) fn get_Algorithm() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            virtual(7) fn get_ObjectID() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            virtual(8) fn get_Parameters() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>;
        }
    }
}
