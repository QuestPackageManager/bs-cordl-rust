use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Smime+SmimeCapabilities")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Smime", "SmimeCapabilities", feature = "Org+BouncyCastle+Asn1+Smime+SmimeCapabilities")]
    class SmimeCapabilities: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub capabilities: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
        }
        methods {
            inst fn DoGetCapabilitiesForOid(capability: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, list: __il::Gc<crate::System::Collections::IList>);
            inst fn GetCapabilities(capability: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::System::Collections::ArrayList>;
            inst fn GetCapabilitiesForOid(capability: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::System::Collections::IList>;
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Smime::SmimeCapabilities>;
            ctor fn New(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
        }
    }
}
