use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+ExtendedKeyUsage")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "ExtendedKeyUsage", feature = "Org+BouncyCastle+Asn1+X509+ExtendedKeyUsage")]
    class ExtendedKeyUsage: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub usageTable: __il::Gc<crate::System::Collections::IDictionary>,
            pub seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
        }
        methods {
            static fn FromExtensions(extensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::ExtendedKeyUsage>;
            inst fn GetAllUsages() -> __il::Gc<crate::System::Collections::IList>;
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::ExtendedKeyUsage> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::ExtendedKeyUsage> = "GetInstance";
            inst fn GetUsages() -> __il::Gc<crate::System::Collections::ArrayList>;
            inst fn HasKeyPurposeId(keyPurposeId: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::KeyPurposeID>) -> bool;
            ctor fn New_ArrayList2(usages: __il::Gc<crate::System::Collections::ArrayList>);
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_IEnumerable3(usages: __il::Gc<crate::System::Collections::IEnumerable>);
            ctor fn New_Il2CppArray1(usages: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::KeyPurposeID>>>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_ArrayList2(usages: __il::Gc<crate::System::Collections::ArrayList>) = ".ctor";
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_IEnumerable3(usages: __il::Gc<crate::System::Collections::IEnumerable>) = ".ctor";
            inst fn _ctor_Il2CppArray1(usages: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::KeyPurposeID>>>) = ".ctor";
            inst fn get_Count() -> i32;
        }
    }
}
