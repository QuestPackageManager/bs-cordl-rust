use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+CryptoPro+Gost3410NamedParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.CryptoPro", "Gost3410NamedParameters", feature = "Org+BouncyCastle+Asn1+CryptoPro+Gost3410NamedParameters")]
    class Gost3410NamedParameters: __il::Il2CppObject {
        methods {
            static fn GetByName(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::CryptoPro::Gost3410ParamSetParameters>;
            static fn GetByOid(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::CryptoPro::Gost3410ParamSetParameters>;
            static fn GetOid(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn get_Names() -> __il::Gc<crate::System::Collections::IEnumerable>;
        }
    }
}
