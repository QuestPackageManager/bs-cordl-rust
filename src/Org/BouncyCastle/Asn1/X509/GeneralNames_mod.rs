use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+GeneralNames")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "GeneralNames", feature = "Org+BouncyCastle+Asn1+X509+GeneralNames")]
    class GeneralNames: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub names: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>>>,
        }
        methods {
            static fn Copy(names: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>>>;
            static fn FromExtensions(extensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>, extOid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>;
            static fn GetInstance_Asn1TaggedObject__cordl_bool1(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames> = "GetInstance";
            static fn GetInstance_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames> = "GetInstance";
            inst fn GetNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>>>;
            ctor fn New_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_GeneralName0(name: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>);
            ctor fn New_Il2CppArray1(names: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>>>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_GeneralName0(name: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>) = ".ctor";
            inst fn _ctor_Il2CppArray1(names: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>>>) = ".ctor";
        }
    }
}
