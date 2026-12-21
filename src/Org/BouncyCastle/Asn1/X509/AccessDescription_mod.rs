use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+AccessDescription")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "AccessDescription", feature = "Org+BouncyCastle+Asn1+X509+AccessDescription")]
    class AccessDescription: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub accessMethod: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub accessLocation: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AccessDescription>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DerObjectIdentifier_GeneralName1(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, location: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier_GeneralName1(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, location: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>) = ".ctor";
            inst fn get_AccessLocation() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>;
            inst fn get_AccessMethod() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
        }
    }
}
