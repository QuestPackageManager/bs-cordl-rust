use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Crmf+PopoSigningKey")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Crmf", "PopoSigningKey", feature = "Org+BouncyCastle+Asn1+Crmf+PopoSigningKey")]
    class PopoSigningKey: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub poposkInput: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::PopoSigningKeyInput>,
            pub algorithmIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub signature: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool1(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, isExplicit: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::PopoSigningKey> = "GetInstance";
            static fn GetInstance_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::PopoSigningKey> = "GetInstance";
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_PopoSigningKeyInput_AlgorithmIdentifier_DerBitString1(poposkIn: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::PopoSigningKeyInput>, aid: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, signature: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_PopoSigningKeyInput_AlgorithmIdentifier_DerBitString1(poposkIn: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::PopoSigningKeyInput>, aid: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, signature: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>) = ".ctor";
            virtual(7) fn get_AlgorithmIdentifier() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            virtual(6) fn get_PoposkInput() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::PopoSigningKeyInput>;
            virtual(8) fn get_Signature() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>;
        }
    }
}
