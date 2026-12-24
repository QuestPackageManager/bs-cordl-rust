use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+BinHexEncoder")]
cordl_type! {
    #[il2cpp("System.Xml", "BinHexEncoder", feature = "System+Xml+BinHexEncoder")]
    class BinHexEncoder: __il::Il2CppObject {
        methods {
            static fn Encode_Il2CppArray2(inArray: __il::Gc<__il::Il2CppArray<u8>>, offsetIn: i32, count: i32, outArray: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) -> i32 = "Encode";
            static fn Encode_Il2CppArray_i32_i32_1(inArray: __il::Gc<__il::Il2CppArray<u8>>, offsetIn: i32, count: i32) -> __il::Gc<__il::Il2CppString> = "Encode";
            static fn Encode_XmlWriter0(buffer: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32, writer: __il::Gc<crate::System::Xml::XmlWriter>) = "Encode";
        }
    }
}
