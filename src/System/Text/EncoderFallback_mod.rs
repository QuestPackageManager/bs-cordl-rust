use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+EncoderFallback")]
cordl_type! {
    #[il2cpp("System.Text", "EncoderFallback", feature = "System+Text+EncoderFallback")]
    class EncoderFallback: __il::Il2CppObject, contract = EncoderFallback_Methods {
        methods {
            abstract(4) fn CreateFallbackBuffer() -> __il::Gc<crate::System::Text::EncoderFallbackBuffer>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn get_ExceptionFallback() -> __il::Gc<crate::System::Text::EncoderFallback>;
            abstract(5) fn get_MaxCharCount() -> i32;
            static fn get_ReplacementFallback() -> __il::Gc<crate::System::Text::EncoderFallback>;
        }
    }
}
