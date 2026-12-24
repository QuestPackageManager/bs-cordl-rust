use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+DecoderFallbackBuffer")]
cordl_type! {
    #[il2cpp("System.Text", "DecoderFallbackBuffer", feature = "System+Text+DecoderFallbackBuffer")]
    class DecoderFallbackBuffer: __il::Il2CppObject, contract = DecoderFallbackBuffer_Methods {
        fields {
            pub byteStart: __il::Gc<__il::Il2CppObject>,
            pub charEnd: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            abstract(4) fn Fallback(bytesUnknown: __il::Gc<__il::Il2CppArray<u8>>, index: i32) -> bool;
            abstract(5) fn GetNextChar() -> __il::Il2CppChar;
            virtual(8) fn InternalFallback_ByRefMut0(bytes: __il::Gc<__il::Il2CppArray<u8>>, pBytes: __il::Gc<__il::Il2CppObject>, chars: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> bool = "InternalFallback";
            virtual(9) fn InternalFallback_Il2CppArray_Il2CppObject1(bytes: __il::Gc<__il::Il2CppArray<u8>>, pBytes: __il::Gc<__il::Il2CppObject>) -> i32 = "InternalFallback";
            inst fn InternalInitialize(byteStart: __il::Gc<__il::Il2CppObject>, charEnd: __il::Gc<__il::Il2CppObject>);
            inst fn InternalReset();
            ctor fn New();
            virtual(7) fn Reset();
            inst fn ThrowLastBytesRecursive(bytesUnknown: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor() = ".ctor";
            abstract(6) fn get_Remaining() -> i32;
        }
    }
}
