use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Smime+SmimeCapabilityVector")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Smime", "SmimeCapabilityVector", feature = "Org+BouncyCastle+Asn1+Smime+SmimeCapabilityVector")]
    class SmimeCapabilityVector: __il::Il2CppObject {
        fields {
            pub capabilities: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>,
        }
        methods {
            inst fn AddCapability_Asn1Encodable2(capability: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, parameters: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = "AddCapability";
            inst fn AddCapability_DerObjectIdentifier0(capability: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) = "AddCapability";
            inst fn AddCapability_i32_1(capability: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, value: i32) = "AddCapability";
            ctor fn New();
            inst fn ToAsn1EncodableVector() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>;
            inst fn _ctor() = ".ctor";
        }
    }
}
