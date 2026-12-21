use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Esf+OtherHash")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Esf", "OtherHash", feature = "Org+BouncyCastle+Asn1+Esf+OtherHash")]
    class OtherHash: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        implements {
            crate::Org::BouncyCastle::Asn1::IAsn1Choice,
        }
        fields {
            pub sha1Hash: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
            pub otherHash: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherHashAlgAndValue>,
        }
        methods {
            inst fn GetHashValue() -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherHash>;
            ctor fn New_Asn1OctetString1(sha1Hash: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>);
            ctor fn New_Il2CppArray0(sha1Hash: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_OtherHashAlgAndValue2(otherHash: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherHashAlgAndValue>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1OctetString1(sha1Hash: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>) = ".ctor";
            inst fn _ctor_Il2CppArray0(sha1Hash: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_OtherHashAlgAndValue2(otherHash: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherHashAlgAndValue>) = ".ctor";
            inst fn get_HashAlgorithm() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
        }
    }
}
