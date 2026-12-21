use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Misc+VerisignCzagExtension")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Misc", "VerisignCzagExtension", feature = "Org+BouncyCastle+Asn1+Misc+VerisignCzagExtension")]
    class VerisignCzagExtension: crate::Org::BouncyCastle::Asn1::DerIA5String {
        methods {
            ctor fn New(str: __il::Gc<crate::Org::BouncyCastle::Asn1::DerIA5String>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(str: __il::Gc<crate::Org::BouncyCastle::Asn1::DerIA5String>) = ".ctor";
        }
    }
}
