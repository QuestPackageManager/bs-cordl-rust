use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+IncrementalReadDecoder")]
cordl_type! {
    #[il2cpp("System.Xml", "IncrementalReadDecoder", feature = "System+Xml+IncrementalReadDecoder")]
    class IncrementalReadDecoder: __il::Il2CppObject, contract = IncrementalReadDecoder_Methods {
        methods {
            abstract(7) fn Decode_Il2CppArray0(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, startPos: i32, len: i32) -> i32 = "Decode";
            abstract(8) fn Decode_Il2CppString1(str: __il::Gc<__il::Il2CppString>, startPos: i32, len: i32) -> i32 = "Decode";
            ctor fn New();
            abstract(9) fn Reset();
            abstract(6) fn SetNextOutputBuffer(array: __il::Gc<crate::System::Array>, offset: i32, len: i32);
            inst fn _ctor() = ".ctor";
            abstract(4) fn get_DecodedCount() -> i32;
            abstract(5) fn get_IsFull() -> bool;
        }
    }
}
