use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Base64Encoder")]
cordl_type! {
    #[il2cpp("System.Xml", "Base64Encoder", feature = "System+Xml+Base64Encoder")]
    class Base64Encoder: __il::Il2CppObject, contract = Base64Encoder_Methods {
        fields {
            pub leftOverBytes: __il::Gc<__il::Il2CppArray<u8>>,
            pub leftOverBytesCount: i32,
            pub charsLine: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
        }
        methods {
            inst fn Encode(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32);
            inst fn Flush();
            ctor fn New();
            abstract(4) fn WriteChars(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32);
            inst fn _ctor() = ".ctor";
        }
    }
}
