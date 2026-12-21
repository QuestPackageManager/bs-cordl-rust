use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Esf+SignaturePolicyId")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Esf", "SignaturePolicyId", feature = "Org+BouncyCastle+Asn1+Esf+SignaturePolicyId")]
    class SignaturePolicyId: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub sigPolicyIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub sigPolicyHash: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherHashAlgAndValue>,
            pub sigPolicyQualifiers: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::SignaturePolicyId>;
            inst fn GetSigPolicyQualifiers() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Esf::SigPolicyQualifierInfo>>>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DerObjectIdentifier_OtherHashAlgAndValue1(sigPolicyIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, sigPolicyHash: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherHashAlgAndValue>);
            ctor fn New_DerObjectIdentifier_OtherHashAlgAndValue_IEnumerable3(sigPolicyIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, sigPolicyHash: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherHashAlgAndValue>, sigPolicyQualifiers: __il::Gc<crate::System::Collections::IEnumerable>);
            ctor fn New_DerObjectIdentifier_OtherHashAlgAndValue_Il2CppArray2(sigPolicyIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, sigPolicyHash: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherHashAlgAndValue>, sigPolicyQualifiers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Esf::SigPolicyQualifierInfo>>>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier_OtherHashAlgAndValue1(sigPolicyIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, sigPolicyHash: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherHashAlgAndValue>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier_OtherHashAlgAndValue_IEnumerable3(sigPolicyIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, sigPolicyHash: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherHashAlgAndValue>, sigPolicyQualifiers: __il::Gc<crate::System::Collections::IEnumerable>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier_OtherHashAlgAndValue_Il2CppArray2(sigPolicyIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, sigPolicyHash: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherHashAlgAndValue>, sigPolicyQualifiers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Esf::SigPolicyQualifierInfo>>>) = ".ctor";
            inst fn get_SigPolicyHash() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::OtherHashAlgAndValue>;
            inst fn get_SigPolicyIdentifier() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
        }
    }
}
