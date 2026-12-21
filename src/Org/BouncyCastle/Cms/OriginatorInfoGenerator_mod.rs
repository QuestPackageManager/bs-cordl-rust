use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+OriginatorInfoGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "OriginatorInfoGenerator", feature = "Org+BouncyCastle+Cms+OriginatorInfoGenerator")]
    class OriginatorInfoGenerator: __il::Il2CppObject {
        fields {
            pub origCerts: __il::Gc<crate::System::Collections::IList>,
            pub origCrls: __il::Gc<crate::System::Collections::IList>,
        }
        methods {
            virtual(4) fn Generate() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OriginatorInfo>;
            ctor fn New_IX509Store1(origCerts: __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>);
            ctor fn New_IX509Store_IX509Store2(origCerts: __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>, origCrls: __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>);
            ctor fn New_X509Certificate0(origCert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>);
            inst fn _ctor_IX509Store1(origCerts: __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>) = ".ctor";
            inst fn _ctor_IX509Store_IX509Store2(origCerts: __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>, origCrls: __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>) = ".ctor";
            inst fn _ctor_X509Certificate0(origCert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>) = ".ctor";
        }
    }
}
