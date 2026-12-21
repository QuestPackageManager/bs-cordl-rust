use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Esf+CommitmentTypeIndication")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Esf", "CommitmentTypeIndication", feature = "Org+BouncyCastle+Asn1+Esf+CommitmentTypeIndication")]
    class CommitmentTypeIndication: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub commitmentTypeId: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub commitmentTypeQualifier: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::CommitmentTypeIndication>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DerObjectIdentifier1(commitmentTypeId: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>);
            ctor fn New_DerObjectIdentifier_Asn1Sequence2(commitmentTypeId: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, commitmentTypeQualifier: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier1(commitmentTypeId: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier_Asn1Sequence2(commitmentTypeId: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, commitmentTypeQualifier: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn get_CommitmentTypeID() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            inst fn get_CommitmentTypeQualifier() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>;
        }
    }
}
