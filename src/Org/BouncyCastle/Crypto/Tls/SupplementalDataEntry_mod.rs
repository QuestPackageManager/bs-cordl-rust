use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+SupplementalDataEntry")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "SupplementalDataEntry", feature = "Org+BouncyCastle+Crypto+Tls+SupplementalDataEntry")]
    class SupplementalDataEntry: __il::Il2CppObject {
        fields {
            pub mDataType: i32,
            pub mData: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            ctor fn New(dataType: i32, data: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor(dataType: i32, data: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            virtual(5) fn get_Data() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(4) fn get_DataType() -> i32;
        }
    }
}
