use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+PolicyMappings")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "PolicyMappings", feature = "Org+BouncyCastle+Asn1+X509+PolicyMappings")]
    class PolicyMappings: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
        }
        methods {
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_Hashtable1(mappings: __il::Gc<crate::System::Collections::Hashtable>);
            ctor fn New_IDictionary2(mappings: __il::Gc<crate::System::Collections::IDictionary>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_Hashtable1(mappings: __il::Gc<crate::System::Collections::Hashtable>) = ".ctor";
            inst fn _ctor_IDictionary2(mappings: __il::Gc<crate::System::Collections::IDictionary>) = ".ctor";
        }
    }
}
