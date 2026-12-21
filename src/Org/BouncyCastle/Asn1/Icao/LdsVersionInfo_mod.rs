use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Icao+LdsVersionInfo")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Icao", "LdsVersionInfo", feature = "Org+BouncyCastle+Asn1+Icao+LdsVersionInfo")]
    class LdsVersionInfo: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub ldsVersion: __il::Gc<crate::Org::BouncyCastle::Asn1::DerPrintableString>,
            pub unicodeVersion: __il::Gc<crate::Org::BouncyCastle::Asn1::DerPrintableString>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Icao::LdsVersionInfo>;
            virtual(6) fn GetLdsVersion() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn GetUnicodeVersion() -> __il::Gc<__il::Il2CppString>;
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_Il2CppString_Il2CppString0(ldsVersion: __il::Gc<__il::Il2CppString>, unicodeVersion: __il::Gc<__il::Il2CppString>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString0(ldsVersion: __il::Gc<__il::Il2CppString>, unicodeVersion: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
