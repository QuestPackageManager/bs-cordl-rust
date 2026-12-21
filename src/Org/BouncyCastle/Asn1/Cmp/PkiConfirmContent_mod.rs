use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cmp+PkiConfirmContent")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cmp", "PkiConfirmContent", feature = "Org+BouncyCastle+Asn1+Cmp+PkiConfirmContent")]
    class PkiConfirmContent: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiConfirmContent>;
            ctor fn New();
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor() = ".ctor";
        }
    }
}
