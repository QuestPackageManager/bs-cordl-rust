use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+Qualified+Iso4217CurrencyCode")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509.Qualified", "Iso4217CurrencyCode", feature = "Org+BouncyCastle+Asn1+X509+Qualified+Iso4217CurrencyCode")]
    class Iso4217CurrencyCode: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        implements {
            crate::Org::BouncyCastle::Asn1::IAsn1Choice,
        }
        fields {
            pub obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>,
        }
        consts {
            AlphabeticMaxSize: i32 = 3i32;
            NumericMaxSize: i32 = 999i32;
            NumericMinSize: i32 = 1i32;
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Qualified::Iso4217CurrencyCode>;
            ctor fn New_Il2CppString1(alphabetic: __il::Gc<__il::Il2CppString>);
            ctor fn New_i32_0(numeric: i32);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Il2CppString1(alphabetic: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_i32_0(numeric: i32) = ".ctor";
            inst fn get_Alphabetic() -> __il::Gc<__il::Il2CppString>;
            inst fn get_IsAlphabetic() -> bool;
            inst fn get_Numeric() -> i32;
        }
    }
}
