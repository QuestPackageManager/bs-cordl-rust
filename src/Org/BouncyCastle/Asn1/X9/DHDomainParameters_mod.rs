use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X9+DHDomainParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X9", "DHDomainParameters", feature = "Org+BouncyCastle+Asn1+X9+DHDomainParameters")]
    class DHDomainParameters: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub p: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub g: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub q: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub j: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub validationParms: __il::Gc<crate::Org::BouncyCastle::Asn1::X9::DHValidationParms>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, isExplicit: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::DHDomainParameters> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::DHDomainParameters> = "GetInstance";
            static fn GetNext(e: __il::Gc<crate::System::Collections::IEnumerator>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>;
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DerInteger_DerInteger_DerInteger_DerInteger_DHValidationParms0(p: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, g: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, q: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, j: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, validationParms: __il::Gc<crate::Org::BouncyCastle::Asn1::X9::DHValidationParms>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DerInteger_DerInteger_DerInteger_DerInteger_DHValidationParms0(p: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, g: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, q: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, j: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, validationParms: __il::Gc<crate::Org::BouncyCastle::Asn1::X9::DHValidationParms>) = ".ctor";
            inst fn get_G() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
            inst fn get_J() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
            inst fn get_P() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
            inst fn get_Q() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
            inst fn get_ValidationParms() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::DHValidationParms>;
        }
    }
}
