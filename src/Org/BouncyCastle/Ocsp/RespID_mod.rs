use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Ocsp+RespID")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Ocsp", "RespID", feature = "Org+BouncyCastle+Ocsp+RespID")]
    class RespID: __il::Il2CppObject {
        fields {
            pub id: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::ResponderID>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_AsymmetricKeyParameter2(publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>);
            ctor fn New_ResponderID0(id: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::ResponderID>);
            ctor fn New_X509Name1(name: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>);
            inst fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::ResponderID>;
            inst fn _ctor_AsymmetricKeyParameter2(publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) = ".ctor";
            inst fn _ctor_ResponderID0(id: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::ResponderID>) = ".ctor";
            inst fn _ctor_X509Name1(name: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>) = ".ctor";
        }
    }
}
