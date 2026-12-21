use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Esf+CommitmentTypeQualifier")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Esf", "CommitmentTypeQualifier", feature = "Org+BouncyCastle+Asn1+Esf+CommitmentTypeQualifier")]
    class CommitmentTypeQualifier: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub commitmentTypeIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub qualifier: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::CommitmentTypeQualifier>;
            ctor fn New_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DerObjectIdentifier0(commitmentTypeIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>);
            ctor fn New_DerObjectIdentifier_Asn1Encodable1(commitmentTypeIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, qualifier: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier0(commitmentTypeIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier_Asn1Encodable1(commitmentTypeIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, qualifier: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = ".ctor";
            inst fn get_CommitmentTypeIdentifier() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            inst fn get_Qualifier() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
        }
    }
}
