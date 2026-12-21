use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X500+DirectoryString")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X500", "DirectoryString", feature = "Org+BouncyCastle+Asn1+X500+DirectoryString")]
    class DirectoryString: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        implements {
            crate::Org::BouncyCastle::Asn1::IAsn1Choice,
            crate::Org::BouncyCastle::Asn1::IAsn1String,
        }
        fields {
            pub str: __il::Gc<crate::Org::BouncyCastle::Asn1::DerStringBase>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool1(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, isExplicit: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString> = "GetInstance";
            static fn GetInstance_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString> = "GetInstance";
            inst fn GetString() -> __il::Gc<__il::Il2CppString>;
            ctor fn New_DerStringBase0(str: __il::Gc<crate::Org::BouncyCastle::Asn1::DerStringBase>);
            ctor fn New_Il2CppString1(str: __il::Gc<__il::Il2CppString>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_DerStringBase0(str: __il::Gc<crate::Org::BouncyCastle::Asn1::DerStringBase>) = ".ctor";
            inst fn _ctor_Il2CppString1(str: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
