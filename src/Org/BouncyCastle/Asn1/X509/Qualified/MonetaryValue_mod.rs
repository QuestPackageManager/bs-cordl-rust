use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+Qualified+MonetaryValue")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509.Qualified", "MonetaryValue", feature = "Org+BouncyCastle+Asn1+X509+Qualified+MonetaryValue")]
    class MonetaryValue: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub currency: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Qualified::Iso4217CurrencyCode>,
            pub amount: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub exponent: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Qualified::MonetaryValue>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_Iso4217CurrencyCode_i32_i32_1(currency: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Qualified::Iso4217CurrencyCode>, amount: i32, exponent: i32);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_Iso4217CurrencyCode_i32_i32_1(currency: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Qualified::Iso4217CurrencyCode>, amount: i32, exponent: i32) = ".ctor";
            inst fn get_Amount() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_Currency() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Qualified::Iso4217CurrencyCode>;
            inst fn get_Exponent() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
