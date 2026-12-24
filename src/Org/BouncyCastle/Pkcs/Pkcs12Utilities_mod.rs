use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Pkcs+Pkcs12Utilities")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Pkcs", "Pkcs12Utilities", feature = "Org+BouncyCastle+Pkcs+Pkcs12Utilities")]
    class Pkcs12Utilities: __il::Il2CppObject {
        methods {
            static fn ConvertToDefiniteLength_Il2CppArray0(berPkcs12File: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>> = "ConvertToDefiniteLength";
            static fn ConvertToDefiniteLength_Il2CppArray1(berPkcs12File: __il::Gc<__il::Il2CppArray<u8>>, passwd: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) -> __il::Gc<__il::Il2CppArray<u8>> = "ConvertToDefiniteLength";
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
