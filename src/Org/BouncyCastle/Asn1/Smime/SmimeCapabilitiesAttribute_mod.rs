use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Smime+SmimeCapabilitiesAttribute")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Smime", "SmimeCapabilitiesAttribute", feature = "Org+BouncyCastle+Asn1+Smime+SmimeCapabilitiesAttribute")]
    class SmimeCapabilitiesAttribute: crate::Org::BouncyCastle::Asn1::X509::AttributeX509 {
        methods {
            ctor fn New(capabilities: __il::Gc<crate::Org::BouncyCastle::Asn1::Smime::SmimeCapabilityVector>);
            inst fn _ctor(capabilities: __il::Gc<crate::Org::BouncyCastle::Asn1::Smime::SmimeCapabilityVector>) = ".ctor";
        }
    }
}
