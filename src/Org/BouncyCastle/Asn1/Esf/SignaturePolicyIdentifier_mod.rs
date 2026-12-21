use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Esf+SignaturePolicyIdentifier")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Esf", "SignaturePolicyIdentifier", feature = "Org+BouncyCastle+Asn1+Esf+SignaturePolicyIdentifier")]
    class SignaturePolicyIdentifier: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        implements {
            crate::Org::BouncyCastle::Asn1::IAsn1Choice,
        }
        fields {
            pub sigPolicy: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::SignaturePolicyId>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::SignaturePolicyIdentifier>;
            ctor fn New_0();
            ctor fn New_SignaturePolicyId1(signaturePolicyId: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::SignaturePolicyId>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_SignaturePolicyId1(signaturePolicyId: __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::SignaturePolicyId>) = ".ctor";
            inst fn get_SignaturePolicyId() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::SignaturePolicyId>;
        }
    }
}
