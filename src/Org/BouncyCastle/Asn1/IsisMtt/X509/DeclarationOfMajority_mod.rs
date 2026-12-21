use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+IsisMtt+X509+DeclarationOfMajority")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.IsisMtt.X509", "DeclarationOfMajority", feature = "Org+BouncyCastle+Asn1+IsisMtt+X509+DeclarationOfMajority")]
    class DeclarationOfMajority: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        implements {
            crate::Org::BouncyCastle::Asn1::IAsn1Choice,
        }
        fields {
            pub declaration: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>,
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Asn1+IsisMtt+X509+DeclarationOfMajority+Choice")]
            pub Choice = crate::Org::BouncyCastle::Asn1::IsisMtt::X509::DeclarationOfMajority_Choice;
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::IsisMtt::X509::DeclarationOfMajority>;
            ctor fn New_Asn1TaggedObject3(o: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>);
            ctor fn New_DerGeneralizedTime2(dateOfBirth: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>);
            ctor fn New__cordl_bool_Il2CppString1(fullAge: bool, country: __il::Gc<__il::Il2CppString>);
            ctor fn New_i32_0(notYoungerThan: i32);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1TaggedObject3(o: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>) = ".ctor";
            inst fn _ctor_DerGeneralizedTime2(dateOfBirth: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>) = ".ctor";
            inst fn _ctor__cordl_bool_Il2CppString1(fullAge: bool, country: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_i32_0(notYoungerThan: i32) = ".ctor";
            virtual(8) fn get_DateOfBirth() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>;
            virtual(7) fn get_FullAgeAtCountry() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>;
            virtual(6) fn get_NotYoungerThan() -> i32;
            inst fn get_Type() -> crate::Org::BouncyCastle::Asn1::IsisMtt::X509::DeclarationOfMajority_Choice;
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+IsisMtt+X509+DeclarationOfMajority+Choice")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.IsisMtt.X509", "DeclarationOfMajority/Choice")]
    enum DeclarationOfMajority_Choice: i32 {
        DateOfBirth = 2i32,
        FullAgeAtCountry = 1i32,
        NotYoungerThan = 0i32,
    }
}
