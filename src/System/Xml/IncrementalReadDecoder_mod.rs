use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+IncrementalReadDecoder")]
cordl_type! {
    #[il2cpp("System.Xml", "IncrementalReadDecoder", feature = "System+Xml+IncrementalReadDecoder")]
    class IncrementalReadDecoder: __il::Il2CppObject {
        methods {
            virtual(7) fn Decode_Il2CppArray0(chars: __il::Gc<__il::Il2CppArray<char>>, startPos: i32, len: i32) -> i32 = "Decode";
            virtual(8) fn Decode_Il2CppString1(str: __il::Gc<__il::Il2CppString>, startPos: i32, len: i32) -> i32 = "Decode";
            ctor fn New();
            virtual(9) fn Reset();
            virtual(6) fn SetNextOutputBuffer(array: __il::Gc<crate::System::Array>, offset: i32, len: i32);
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_DecodedCount() -> i32;
            virtual(5) fn get_IsFull() -> bool;
        }
    }
}
