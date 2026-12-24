use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+ValueUtf8Converter")]
cordl_type! {
    #[il2cpp("System.Text", "ValueUtf8Converter", feature = "System+Text+ValueUtf8Converter")]
    struct ValueUtf8Converter {
        fields {
            pub _arrayToReturnToPool: __il::Gc<__il::Il2CppArray<u8>>,
            pub _bytes: crate::System::Span_1<u8>,
        }
        methods {
            inst fn ConvertAndTerminateString(value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> crate::System::Span_1<u8>;
            inst fn Dispose();
            inst fn _ctor(initialBuffer: crate::System::Span_1<u8>) = ".ctor";
        }
    }
}
