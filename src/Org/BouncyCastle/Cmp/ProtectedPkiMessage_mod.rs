use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cmp+ProtectedPkiMessage")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cmp", "ProtectedPkiMessage", feature = "Org+BouncyCastle+Cmp+ProtectedPkiMessage")]
    class ProtectedPkiMessage: __il::Il2CppObject {
        fields {
            pub pkiMessage: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiMessage>,
        }
        methods {
            inst fn GetCertificates() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>>>;
            ctor fn New_GeneralPkiMessage0(pkiMessage: __il::Gc<crate::Org::BouncyCastle::Cmp::GeneralPkiMessage>);
            ctor fn New_PkiMessage1(pkiMessage: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiMessage>);
            inst fn Process(streamCalculator: __il::Gc<crate::Org::BouncyCastle::Crypto::IStreamCalculator>) -> __il::Gc<__il::Il2CppObject>;
            inst fn ToAsn1Message() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiMessage>;
            inst fn Verify_IVerifierFactory0(verifierFactory: __il::Gc<crate::Org::BouncyCastle::Crypto::IVerifierFactory>) -> bool = "Verify";
            inst fn Verify_PKMacBuilder_Il2CppArray1(pkMacBuilder: __il::Gc<crate::Org::BouncyCastle::Crmf::PKMacBuilder>, password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) -> bool = "Verify";
            inst fn _ctor_GeneralPkiMessage0(pkiMessage: __il::Gc<crate::Org::BouncyCastle::Cmp::GeneralPkiMessage>) = ".ctor";
            inst fn _ctor_PkiMessage1(pkiMessage: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiMessage>) = ".ctor";
            inst fn get_Body() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiBody>;
            inst fn get_HasPasswordBasedMacProtected() -> bool;
            inst fn get_Header() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiHeader>;
        }
    }
}
