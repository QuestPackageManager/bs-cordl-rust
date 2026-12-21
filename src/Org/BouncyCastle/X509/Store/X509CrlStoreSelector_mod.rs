use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+X509+Store+X509CrlStoreSelector")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.X509.Store", "X509CrlStoreSelector", feature = "Org+BouncyCastle+X509+Store+X509CrlStoreSelector")]
    class X509CrlStoreSelector: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::X509::Store::IX509Selector,
            crate::System::ICloneable,
        }
        fields {
            pub certificateChecking: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>,
            pub dateAndTime: __il::Gc<crate::Org::BouncyCastle::Utilities::Date::DateTimeObject>,
            pub issuers: __il::Gc<crate::System::Collections::ICollection>,
            pub maxCrlNumber: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub minCrlNumber: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub attrCertChecking: __il::Gc<crate::Org::BouncyCastle::X509::IX509AttributeCertificate>,
            pub completeCrlEnabled: bool,
            pub deltaCrlIndicatorEnabled: bool,
            pub issuingDistributionPoint: __il::Gc<__il::Il2CppArray<u8>>,
            pub issuingDistributionPointEnabled: bool,
            pub maxBaseCrlNumber: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
        }
        methods {
            virtual(6) fn Clone() -> __il::Gc<__il::Il2CppObject>;
            virtual(7) fn Match(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            ctor fn New_0();
            ctor fn New_X509CrlStoreSelector1(o: __il::Gc<crate::Org::BouncyCastle::X509::Store::X509CrlStoreSelector>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_X509CrlStoreSelector1(o: __il::Gc<crate::Org::BouncyCastle::X509::Store::X509CrlStoreSelector>) = ".ctor";
            inst fn get_AttrCertChecking() -> __il::Gc<crate::Org::BouncyCastle::X509::IX509AttributeCertificate>;
            inst fn get_CertificateChecking() -> __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>;
            inst fn get_CompleteCrlEnabled() -> bool;
            inst fn get_DateAndTime() -> __il::Gc<crate::Org::BouncyCastle::Utilities::Date::DateTimeObject>;
            inst fn get_DeltaCrlIndicatorEnabled() -> bool;
            inst fn get_Issuers() -> __il::Gc<crate::System::Collections::ICollection>;
            inst fn get_IssuingDistributionPoint() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_IssuingDistributionPointEnabled() -> bool;
            inst fn get_MaxBaseCrlNumber() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_MaxCrlNumber() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_MinCrlNumber() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn set_AttrCertChecking(value: __il::Gc<crate::Org::BouncyCastle::X509::IX509AttributeCertificate>);
            inst fn set_CertificateChecking(value: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>);
            inst fn set_CompleteCrlEnabled(value: bool);
            inst fn set_DateAndTime(value: __il::Gc<crate::Org::BouncyCastle::Utilities::Date::DateTimeObject>);
            inst fn set_DeltaCrlIndicatorEnabled(value: bool);
            inst fn set_Issuers(value: __il::Gc<crate::System::Collections::ICollection>);
            inst fn set_IssuingDistributionPoint(value: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn set_IssuingDistributionPointEnabled(value: bool);
            inst fn set_MaxBaseCrlNumber(value: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            inst fn set_MaxCrlNumber(value: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            inst fn set_MinCrlNumber(value: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
        }
    }
}
