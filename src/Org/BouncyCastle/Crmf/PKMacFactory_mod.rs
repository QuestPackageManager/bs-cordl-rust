use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crmf+PKMacFactory")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crmf", "PKMacFactory", feature = "Org+BouncyCastle+Crmf+PKMacFactory")]
    class PKMacFactory: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IMacFactory,
        }
        fields {
            pub parameters: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PbmParameter>,
            pub key: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            virtual(7) fn CreateCalculator() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IStreamCalculator>;
            ctor fn New(key: __il::Gc<__il::Il2CppArray<u8>>, parameters: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PbmParameter>);
            inst fn _ctor(key: __il::Gc<__il::Il2CppArray<u8>>, parameters: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PbmParameter>) = ".ctor";
            virtual(6) fn get_AlgorithmDetails() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
