use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Pkcs+AsymmetricKeyEntry")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Pkcs", "AsymmetricKeyEntry", feature = "Org+BouncyCastle+Pkcs+AsymmetricKeyEntry")]
    class AsymmetricKeyEntry: crate::Org::BouncyCastle::Pkcs::Pkcs12Entry {
        fields {
            pub key: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_AsymmetricKeyParameter0(key: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>);
            ctor fn New_Hashtable1(key: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, attributes: __il::Gc<crate::System::Collections::Hashtable>);
            ctor fn New_IDictionary2(key: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, attributes: __il::Gc<crate::System::Collections::IDictionary>);
            inst fn _ctor_AsymmetricKeyParameter0(key: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) = ".ctor";
            inst fn _ctor_Hashtable1(key: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, attributes: __il::Gc<crate::System::Collections::Hashtable>) = ".ctor";
            inst fn _ctor_IDictionary2(key: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, attributes: __il::Gc<crate::System::Collections::IDictionary>) = ".ctor";
            inst fn get_Key() -> __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>;
        }
    }
}
